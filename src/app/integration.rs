//! What TabSpace takes over from Windows, only when asked: Alt+Tab. Its page in the manager, and the way to undo all of it.

use super::*;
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
        s.title = "Switcher and Windows".into();
        s.detail = "How to go from one group to another, and what TabSpace takes over from Windows.".into();
        s.head("Switcher");
        let keys = self.keys_text(&Use::Command(Id::Switcher.into()));
        let edit = key_pages::edit(Use::Command(Id::Switcher.into()));
        let text = "Groups and windows, the last used first. Works whatever is chosen below.";
        s.row("\u{e765}", "Shortcut of the switcher", text, Some(edit), Vec::new()).keys = keys;
        let act = |c| Act::Integration(c);
        s.toggle(set.switch_images, "Live previews", "Off, only the icons are shown.", {
            act(Change::Images(!set.switch_images))
        });
        s.note("Show the groups and windows of:");
        s.buttons(vec![
            Extra::toggle(!set.switch_all, "This Space", act(Change::Everywhere(false))),
            Extra::toggle(set.switch_all, "Every Space", act(Change::Everywhere(true))),
        ]);
        s.head("Alt+Tab");
        let text = "Alt+Tab opens the switcher of TabSpace";
        s.toggle(set.alt_tab, text, "Off, Alt+Tab is the one of Windows.", act(Change::AltTab(!set.alt_tab)));
        if set.alt_tab {
            if self.alt_tab.is_none() {
                s.report(false, "Windows refused: Alt+Tab is still its own.");
            }
            s.note(
                "Windows keeps it over a game, a film, another computer, or a program with more rights than TabSpace.",
            );
        }
        s.foot(Look::Button, "Give everything back to Windows", act(Change::Nothing));
        s.foot(Look::Button, "Applications left alone\u{2026}", Act::Show(Page::Alone));
    }

    pub(super) fn change_integration(&mut self, change: Change) {
        match change {
            Change::Everywhere(all) => self.set(|s| s.switch_all = all),
            Change::Images(on) => self.set(|s| s.switch_images = on),
            Change::AltTab(on) => self.set(|s| s.alt_tab = on),
            Change::Nothing => self.set(|s| s.alt_tab = false),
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
