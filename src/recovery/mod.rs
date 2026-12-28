//! Recovery: journal written before any change, windows put back after an abnormal end.

pub mod diary;
pub mod dressed;
pub mod isolation;
pub mod journal;
pub mod legacy;

use crate::platform::taskbar::{self, After};
use crate::platform::window::{self as win, Win};
use crate::spaces::Helper;
use diary::Diary;
use dressed::Dressed;
use journal::{Journal, journal_path, state_dir};

/// Returns each window to its original place and state, then to its virtual desktop.
///
/// The order matters: the first parts use only documented calls and succeed even if Explorer is stopped.
///
/// Gives the number of windows returned, and the records of the taskbar that must be tried again.
#[must_use]
pub fn recover(journal: &Journal, diary: &Diary) -> (usize, Vec<Dressed>) {
    let n = win::restore_all(&journal.entries);
    let left: Vec<Dressed> =
        journal.taskbar.iter().filter(|d| taskbar::undress(d) == After::Refused).cloned().collect();
    if !journal.taskbar.is_empty() {
        let back = journal.taskbar.len() - left.len();
        diary.note(&format!("taskbar: {back} window(s) out of {} have their own button again", journal.taskbar.len()));
    }
    if !journal.entries.is_empty() {
        diary.note(&format!("{n} window(s) returned out of {}", journal.entries.len()));
    }
    let moved_away = journal.entries.iter().any(|e| e.desktop != 0);
    if moved_away || !journal.desktops.is_empty() {
        let moved: Vec<(Win, u128)> =
            journal.entries.iter().filter(|e| e.desktop != 0 && e.win.exists()).map(|e| (e.win, e.desktop)).collect();
        if !moved.is_empty() && !Helper::send(&moved) {
            diary.note("virtual desktops: some windows could not be brought back");
        }
        // Created for a move that did not end, or by 0.2.0, which removed its desktops when it stopped.
        if !journal.desktops.is_empty() && !Helper::remove(&journal.desktops, moved.first().map_or(0, |m| m.1)) {
            diary.note("virtual desktops: a desktop created by TabSpace could not be removed");
        }
    }
    (n, left)
}

/// Returns the windows left behind by an abnormal end, of this version or of 0.1.0. Gives their number.
pub fn replay_all() -> usize {
    let n = replay(None);
    if legacy::adopt_journal() { n + replay(None) } else { n }
}

/// Replays the journal left by an abnormal end. Gives the number of returned windows.
///
/// `written_by` restricts to the journal of a given program: a late guardian must not undo the groups of a
/// TabSpace restarted in the meantime.
pub fn replay(written_by: Option<u32>) -> usize {
    let diary = Diary::new(state_dir());
    let Some(j) = Journal::load(&journal_path()) else { return 0 };
    if written_by.is_some() && j.owner.map(|o| o.0) != written_by {
        diary.note("journal of another run: left as it is");
        return 0;
    }
    diary.note("abnormal end detected, putting the windows back");
    let (n, taskbar) = recover(&j, &diary);
    // On failure the journal will be replayed at the next start, without danger.
    if let Err(e) = (Journal { taskbar, ..Journal::default() }).save(&journal_path()) {
        diary.note(&format!("recovery journal cannot be erased: {e}"));
    }
    n
}
