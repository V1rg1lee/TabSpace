//! What TabSpace takes over from Windows, only when asked: Alt+Tab. Its page in the manager, and the way to undo all of it.

#![forbid(unsafe_code)]

use super::*;
use crate::platform::taskbar::{self, After};
use crate::recovery::dressed::{self, Dressed, Values};
use manager::{Extra, Look, Sheet};
use pages::{Act, Page};
use switcher::Hold;

/// Change to what TabSpace takes over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    /// The switcher shows every Space.
    Everywhere(bool),
    Images(bool),
    AltTab(bool),
    Taskbar(bool),
    /// Windows gets everything back. The groups stay as they are.
    Nothing,
}

/// Windows that may be in front when Alt+Tab opens the switcher: all of them, only those of the test in a test.
fn may_open_over(w: Win) -> bool {
    isolation::may_touch(w)
}

impl App {
    pub(super) fn integration_page(&self, s: &mut Sheet<'_>) {
        let set = &self.settings;
        s.title = tr!("integration.title").into();
        s.detail = tr!("integration.detail").into();
        s.head(tr!("integration.switcher.head"));
        let keys = self.keys_text(&Use::Command(Id::Switcher.into()));
        let edit = key_pages::edit(Use::Command(Id::Switcher.into()));
        let text = tr!("integration.switcher.note");
        s.row("\u{e765}", tr!("integration.switcher.shortcut"), text, Some(edit), Vec::new()).keys = keys;
        let act = |c| Act::Integration(c);
        s.toggle(
            set.switch_images,
            tr!("integration.switcher.previews"),
            tr!("integration.switcher.previews-detail"),
            act(Change::Images(!set.switch_images)),
        );
        s.note(tr!("integration.switcher.show"));
        s.buttons(vec![
            Extra::toggle(!set.switch_all, tr!("integration.switcher.this-space"), act(Change::Everywhere(false))),
            Extra::toggle(set.switch_all, tr!("integration.switcher.every-space"), act(Change::Everywhere(true))),
        ]);
        s.head(tr!("integration.alt-tab.head"));
        let text = tr!("integration.alt-tab.toggle");
        s.toggle(set.alt_tab, text, tr!("integration.alt-tab.off"), act(Change::AltTab(!set.alt_tab)));
        if set.alt_tab {
            if self.alt_tab.is_none() {
                s.report(false, tr!("integration.alt-tab.refused"));
            }
            s.note(tr!("integration.alt-tab.note"));
        }
        s.head(tr!("integration.taskbar.head"));
        let text = tr!("integration.taskbar.toggle");
        s.toggle(set.taskbar, text, tr!("integration.taskbar.off"), act(Change::Taskbar(!set.taskbar)));
        if set.taskbar || self.groups.iter().any(|g| g.look.taskbar == Some(true)) {
            s.note(tr!("integration.taskbar.note"));
        }
        if !self.undressable.is_empty() {
            s.report(false, tr!("integration.taskbar.refused"));
        }
        s.row(
            "\u{e7f4}",
            tr!("integration.screens.head"),
            if set.screens.on { tr!("integration.screens.on") } else { tr!("common.off") },
            Some(Act::Show(Page::Screens)),
            Vec::new(),
        );
        s.foot(Look::Button, tr!("integration.give-back"), act(Change::Nothing));
        s.foot(Look::Button, tr!("integration.open-quiet"), Act::Show(Page::Alone));
    }

    pub(super) fn change_integration(&mut self, change: Change) {
        match change {
            Change::Everywhere(all) => self.set(|s| s.switch_all = all),
            Change::Images(on) => self.set(|s| s.switch_images = on),
            Change::AltTab(on) => self.set(|s| s.alt_tab = on),
            Change::Taskbar(on) => {
                self.undressable.clear();
                self.set(|s| s.taskbar = on);
            }
            Change::Nothing => {
                self.set(|s| (s.alt_tab, s.taskbar, s.screens.on) = (false, false, false));
                self.mind_screens();
                for g in 0..self.groups.len() {
                    if self.groups[g].look.taskbar == Some(true) {
                        self.change_look(g, |l| l.taskbar = None);
                    }
                }
            }
        }
        self.refresh_manager();
    }

    /// Takes Alt+Tab, or gives it back, as the settings say.
    pub(super) fn mind_alt_tab(&mut self) {
        if !self.settings.alt_tab {
            if self.alt_tab.take().is_some() {
                self.diary.note("Alt+Tab given back to Windows");
            }
            return;
        }
        if self.alt_tab.is_none() {
            self.alt_tab = AltTab::watch(self.control, ALT_TAB, may_open_over);
            let how = if self.alt_tab.is_some() { "taken" } else { "refused by Windows" };
            self.diary.note(&format!("Alt+Tab {how}"));
        }
    }

    /// True if this group must have a single button in the taskbar.
    pub(super) fn has_one_button(&self, g: usize) -> bool {
        self.groups[g].look.taskbar.unwrap_or(self.settings.taskbar)
    }

    /// Makes the windows say to the taskbar what the groups and the settings want. Called after each change of a group:
    /// compares, and asks Windows only for what is different.
    pub(super) fn mind_taskbar(&mut self) {
        if self.ending {
            return;
        }
        let mut wanted: Vec<(Win, Values)> = Vec::new();
        for g in (0..self.groups.len()).filter(|&g| self.has_one_button(g)) {
            let gr = &self.groups[g];
            let values = dressed::dress(gr.key, &self.label(g), self.taskbar_icon(g).as_deref(), isolation::is_test());
            wanted.extend(gr.tabs.items().iter().map(|&w| (w, values.clone())));
        }
        if wanted.is_empty() && self.journal.taskbar.is_empty() {
            return;
        }
        let before = self.journal.taskbar.clone();
        self.journal.taskbar.retain(|d| wanted.iter().any(|w| w.0 == d.win) || taskbar::undress(d) == After::Refused);
        let mut todo: Vec<Win> = Vec::new();
        for (w, values) in wanted {
            if let Some(d) = self.journal.taskbar.iter_mut().find(|d| d.win == w) {
                if d.wrote != values {
                    d.wrote = values;
                    todo.push(w);
                }
                continue;
            }
            let Some(id) = Identity::of(w).filter(|id| !self.undressable.contains(id)) else { continue };
            if let Some(now) = taskbar::read(w) {
                self.journal.taskbar.push(Dressed { win: w, pid: id.pid, born: id.born, before: now, wrote: values });
                todo.push(w);
            } else {
                self.undressable.push(id);
            }
        }
        if self.journal.taskbar == before {
            return;
        }
        if let Err(e) = self.journal.save(&journal_path()) {
            // Without the journal, nothing would guarantee the return of the buttons.
            self.diary.note(&format!("taskbar left alone, the journal cannot be written: {e}"));
            self.journal.taskbar.retain_mut(|d| {
                let old = before.iter().find(|b| b.win == d.win);
                old.is_some_and(|b| {
                    d.clone_from(b);
                    true
                })
            });
            return;
        }
        let mut refused = Vec::new();
        for d in self.journal.taskbar.iter().filter(|d| todo.contains(&d.win)) {
            if !taskbar::dress(d) {
                refused.push(d.clone());
            }
        }
        if refused.is_empty() {
            return;
        }
        for d in refused {
            self.undressable.extend(Identity::of(d.win));
            if taskbar::undress(&d) != After::Refused {
                self.journal.taskbar.retain(|o| o.win != d.win);
            }
        }
        self.diary.note("taskbar: a window refused, and keeps its own button");
        self.save_journal();
    }

    /// What the taskbar was told, for the tests.
    pub(super) fn dump_taskbar(&self, out: &mut String) {
        for d in &self.journal.taskbar {
            let _ = writeln!(out, "taskbar {} pid={}", d.win.0, d.pid);
        }
    }

    /// The switcher closed: the keys still held mean nothing any more.
    pub(super) fn alt_tab_closed(&self) {
        if self.alt_tab.is_some() {
            alt_tab::closed();
        }
    }

    pub(super) fn on_alt_tab(&mut self, t: Tell) {
        match t {
            Tell::Open { back } => {
                // Left open by its shortcut: from now on, Alt decides.
                self.switcher = None;
                self.open_switcher(Hold::Alt, back);
            }
            t if self.switcher.as_ref().is_some_and(|s| s.hold == Hold::Alt) => self.switcher_told(t),
            _ => {}
        }
    }
}
