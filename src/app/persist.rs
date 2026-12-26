//! Remembered groups and settings: reading, writing, return of awaited windows.

use super::*;
use crate::platform::window::Identity;
use std::io::{self, ErrorKind};

fn session_path() -> PathBuf {
    state_dir().join("groups.txt")
}
fn settings_path() -> PathBuf {
    state_dir().join("settings.txt")
}

/// Replaces a file in one step: a power cut leaves the old content or the new one.
fn replace(path: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(state_dir())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

pub(super) fn load_settings(diary: &Diary) -> Settings {
    match fs::read_to_string(settings_path()) {
        Ok(t) => Settings::parse(&t),
        Err(e) => {
            if e.kind() != ErrorKind::NotFound {
                diary.note(&format!("unreadable settings, using defaults: {e}"));
            }
            Settings::default()
        }
    }
}

fn slot(w: Win) -> Option<Slot> {
    let Identity { pid, born, .. } = Identity::of(w)?;
    Some(Slot { handle: w.0, pid, born, class: w.class(), exe: win::process_path(pid)? })
}

impl App {
    pub(super) fn save_settings(&self) {
        if let Err(e) = replace(&settings_path(), &self.settings.to_text()) {
            self.diary.note(&format!("settings cannot be saved: {e}"));
            self.notify("The settings could not be saved.");
        }
    }

    fn saved(&self, g: &Group) -> SavedGroup {
        let mut slots: Vec<Slot> = g.tabs.items().iter().filter_map(|&w| self.reg.get(w)).map(Member::slot).collect();
        if let Some(a) = self.waiting.iter().find(|a| a.gid == Some(g.id)) {
            slots.extend(a.missing());
        }
        // A maximized group will come back to its previous size.
        SavedGroup { active: g.tabs.active_index(), frame: g.maximized.map_or(g.frame, |m| m.before), slots }
    }

    /// Remembers the groups one last time, active tab included.
    pub(super) fn save_session_for_good(&mut self) {
        self.written.clear();
        self.save_session();
    }

    /// Remembers the groups if their members or their place changed. A change of active tab alone writes
    /// nothing: it is too frequent.
    pub(super) fn save_session(&mut self) {
        // During the end of the session, applications leave one by one: forget nothing.
        if self.ending {
            return;
        }
        let mut all: Vec<SavedGroup> = self.groups.iter().map(|g| self.saved(g)).collect();
        all.extend(self.waiting.iter().filter(|a| a.gid.is_none()).map(|a| a.saved().clone()));
        let same = all.len() == self.written.len()
            && all.iter().zip(&self.written).all(|(a, b)| a.frame == b.frame && a.slots == b.slots);
        if same {
            return;
        }
        let done = if all.is_empty() {
            fs::remove_file(session_path()).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
        } else {
            replace(&session_path(), &session::to_text(&all))
        };
        match done {
            Ok(()) => self.written = all,
            Err(e) => self.diary.note(&format!("groups cannot be remembered: {e}")),
        }
    }

    /// At startup: restores the groups with at least two open windows, waits for the others.
    pub(super) fn recall(&mut self) {
        let text = match fs::read_to_string(session_path()) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return,
            Err(e) => {
                // Set aside: the next write would erase the groups of the user.
                let kept = fs::rename(session_path(), session_path().with_extension("unreadable")).is_ok();
                return self.diary.note(&format!("unreadable remembered groups (copy kept: {kept}): {e}"));
            }
        };
        let saved = session::parse(&text);
        let open: Vec<Slot> = win::applications().into_iter().filter_map(slot).collect();
        self.waiting = session::plan(saved, &open, self.settings.regroup);
        for i in 0..self.waiting.len() {
            self.gather(i);
        }
        self.waiting.retain(|a| !a.missing().is_empty() || a.gid.is_none());
        self.diary.note(&format!("{} group(s) restored, {} waiting", self.groups.len(), self.waiting.len()));
        self.save_session();
    }

    /// Restores an awaited group if two of its windows are there.
    fn gather(&mut self, i: usize) {
        let a = &self.waiting[i];
        let wins: Vec<Win> = a.members().into_iter().map(Win).filter(|w| w.is_application()).collect();
        if a.gid.is_none() && wins.len() > 1 {
            let (active, frame) = (a.active().map(Win), a.frame());
            let frame = bring_into(frame, Monitor::at_rect(frame).work);
            self.waiting[i].gid = self.form(&wins, active, Some(frame));
        }
    }

    /// A window hidden by its application (notification area) will take its place back when it returns.
    pub(super) fn expect_back(&mut self, g: usize, w: Win) {
        if self.settings.regroup == Regroup::Never {
            return;
        }
        let gr = &self.groups[g];
        let present: Vec<isize> = gr.tabs.items().iter().filter(|&&o| o != w).map(|o| o.0).collect();
        let held = Awaited::hold(self.saved(gr), &present, Some(gr.id));
        let gid = gr.id;
        self.waiting.retain(|a| a.gid != Some(gid));
        self.waiting.push(held);
    }

    /// A window outside any group comes to the front: was it awaited?
    pub(super) fn welcome(&mut self, w: Win) {
        if self.waiting.is_empty() || !w.is_application() {
            return;
        }
        let Some(s) = slot(w).filter(|s| !self.settings.excludes(&s.exe)) else { return };
        let rule = self.settings.regroup;
        let found = self.waiting.iter_mut().enumerate().find_map(|(i, a)| a.offer(&s, rule).map(|at| (i, at)));
        let Some((i, at)) = found else { return };
        self.diary.note(&format!("awaited window is back: window {} {}", w.0, stem(&s.exe)));
        if let Some(g) = self.waiting[i].gid.and_then(|id| self.index(id)) {
            self.join(g, w);
            self.groups[g].tabs.reorder(w, at);
            self.render(g);
        } else {
            self.gather(i);
        }
        self.waiting.retain(|a| !a.missing().is_empty() || a.gid.is_none());
        self.save_session();
    }
}
