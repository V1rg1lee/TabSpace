//! Page of the Spaces of the screens: what they are, what would belong to them, and which screen the commands are for.

use super::*;
use crate::model::settings::Aimed;
use manager::{Extra, Look, Sheet};
use overview::shown_name;
use pages::{Act, Page};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    On(bool),
    /// The windows outside any group belong to the Spaces without being asked.
    EveryWindow(bool),
    Aimed(Aimed),
    GoBack(bool),
    Linked,
    /// The windows of this executable stay whatever the Space, or not.
    Leave(String, bool),
    /// The full screen of this executable has a Space of its own, or not.
    Full(String, bool),
}

impl App {
    pub(super) fn screens_page(&self, s: &mut Sheet<'_>) {
        let set = &self.settings.screens;
        let act = |c| Act::Screens(c);
        s.title = "Spaces of the screens".into();
        s.detail = "Each screen goes from one Space to another alone.".into();
        s.gap(6);
        s.toggle(set.on, "Each screen has its own Spaces", "When off, nothing changes from Windows.", {
            act(Change::On(!set.on))
        });
        s.note(
            "Made by TabSpace: Windows knows nothing of them, and its virtual desktops still change on every screen at once. The windows of the other Spaces wait outside the screens. Alt+Tab and the taskbar still show them, and choosing one goes to its Space.",
        );
        s.head("What belongs to them");
        let (groups, windows) = self.screens_preview();
        let n = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
        s.note(&match (set.on, set.every_window) {
            (true, _) => format!("Now: {} and {}.", n(groups, "group"), n(windows.len(), "window")),
            (false, true) => {
                format!("Turned on now: {} and {}.", n(groups, "group"), n(windows.len(), "window"))
            }
            (false, false) => format!("Turned on now: {}, and no other window.", n(groups, "group")),
        });
        s.buttons(vec![
            Extra::toggle(!set.every_window, "Groups, and what I put there", act(Change::EveryWindow(false))),
            Extra::toggle(set.every_window, "Every window", act(Change::EveryWindow(true))),
        ]);
        s.row(
            "\u{e737}",
            "Applications that stay",
            &if set.apart().is_empty() { "None".to_owned() } else { n(set.apart().len(), "application") },
            Some(Act::Show(Page::Staying)),
            Vec::new(),
        );
        s.row(
            "\u{e740}",
            "Full screens with their own Space",
            &if set.full().is_empty() { "None".to_owned() } else { n(set.full().len(), "application") },
            Some(Act::Show(Page::FullScreens)),
            Vec::new(),
        );
        s.head("Screens");
        s.note("The commands are for the screen of:");
        s.buttons(vec![
            Extra::toggle(set.aimed == Aimed::Pointer, "The pointer", act(Change::Aimed(Aimed::Pointer))),
            Extra::toggle(set.aimed == Aimed::Active, "The window in use", act(Change::Aimed(Aimed::Active))),
            Extra::toggle(set.aimed == Aimed::Main, "Always the main one", act(Change::Aimed(Aimed::Main))),
        ]);
        if let Some(linked) = self.screens_linked() {
            let text = "All of them go to the Space of the same place.";
            s.toggle(linked, "The screens change together", text, act(Change::Linked));
        }
        let text = "Off, TabSpace offers it. Meanwhile, they are on the main screen.";
        s.toggle(set.go_back, "A screen that returns takes its Spaces back", text, act(Change::GoBack(!set.go_back)));
        s.foot(Look::Button, "Keyboard shortcuts\u{2026}", Act::Show(Page::Keys));
    }

    pub(super) fn staying_page(&self, s: &mut Sheet<'_>) {
        s.title = "Applications that stay".into();
        s.detail = "Their windows are visible whatever the Space. In a group, they follow their group.".into();
        let set = &self.settings.screens;
        let all = open_programs(set.apart());
        s.gap(6);
        for exe in all {
            let on = set.leaves(&exe);
            let name = shown_name(stem(&exe));
            let detail = if on { "Stays" } else { "Changes with the Spaces it belongs to" };
            s.toggle(on, &name, detail, Act::Screens(Change::Leave(exe, !on)));
        }
        s.note("Open an application first if it is not in the list.");
        s.foot(Look::Button, "Back", Act::Back);
    }

    pub(super) fn full_page(&self, s: &mut Sheet<'_>) {
        s.title = "Full screens with their own Space".into();
        s.detail =
            "In full screen for one second, the application gets a Space beside the others. It ends with it.".into();
        let set = &self.settings.screens;
        s.gap(6);
        for exe in open_programs(set.full()) {
            let on = set.gives_full(&exe);
            let guest = full::guest_of(&exe);
            let name = guest.map_or_else(|| shown_name(stem(&exe)), |g| g.name.to_owned());
            let detail = match guest {
                Some(g) => match g.release {
                    Some(k) => format!("Another computer. If it holds the keyboard: {k}"),
                    None => "Another computer. It may hold the keyboard".to_owned(),
                },
                None if on => "Has its own Space in full screen".to_owned(),
                None => "Stays where it is in full screen".to_owned(),
            };
            s.toggle(on, &name, &detail, Act::Screens(Change::Full(exe, !on)));
        }
        s.note("Open an application first if it is not in the list. Games that take the screen for themselves alone are left alone.");
        s.foot(Look::Button, "Back", Act::Back);
    }

    pub(super) fn change_screens(&mut self, change: Change) {
        let ran = match change {
            Change::On(on) => {
                let id = if on { Id::EnableScreenSpaces } else { Id::DisableScreenSpaces };
                self.run_local(id, None, None)
            }
            Change::EveryWindow(all) => {
                self.set(|s| s.screens.every_window = all);
                self.screens_follow();
                Ok(run::Outcome::Done)
            }
            Change::Aimed(a) => {
                self.set(|s| s.screens.aimed = a);
                Ok(run::Outcome::Done)
            }
            Change::GoBack(on) => {
                self.set(|s| s.screens.go_back = on);
                Ok(run::Outcome::Done)
            }
            Change::Linked => self.run_local(Id::LinkScreens, None, None),
            Change::Leave(exe, on) => {
                self.set(|s| s.screens.leave(&exe, on));
                self.screens_follow();
                Ok(run::Outcome::Done)
            }
            Change::Full(exe, on) => {
                self.set(|s| s.screens.give_full(&exe, on));
                self.full_changed();
                Ok(run::Outcome::Done)
            }
        };
        if let Err(why) = ran {
            self.say(&why);
        }
        self.refresh_manager();
    }
}

/// Executables of the windows that are open, after those of `listed`, sorted.
fn open_programs(listed: &[String]) -> Vec<String> {
    let mut all = listed.to_vec();
    for w in win::applications().into_iter().filter(|w| isolation::may_touch(*w)) {
        let Some(path) = win::process_path(w.owner_ids().0) else { continue };
        let Some(name) = Path::new(&path).file_name().map(|n| n.to_string_lossy().to_lowercase()) else { continue };
        if !all.contains(&name) {
            all.push(name);
        }
    }
    all.sort();
    all
}
