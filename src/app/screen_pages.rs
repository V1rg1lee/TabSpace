//! Page of the Spaces of the screens: what they are, what would belong to them, and which screen the commands are for.

#![forbid(unsafe_code)]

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
        s.title = tr!("screen-spaces.title").into();
        s.detail = tr!("screen-spaces.detail").into();
        s.gap(6);
        s.toggle(set.on, tr!("screen-spaces.toggle"), tr!("screen-spaces.toggle.detail"), act(Change::On(!set.on)));
        s.note(tr!("screen-spaces.note"));
        s.head(tr!("screen-spaces.what.head"));
        let (groups, windows) = self.screens_preview();
        let (groups, windows) = (ui_trn!("count.groups", groups), ui_trn!("count.windows", windows.len()));
        s.note(&match (set.on, set.every_window) {
            (true, _) => tr!("screen-spaces.what.now", groups = groups, windows = windows),
            (false, true) => {
                tr!("screen-spaces.what.if-on", groups = groups, windows = windows)
            }
            (false, false) => tr!("screen-spaces.what.if-on-groups", groups = groups),
        });
        s.buttons(vec![
            Extra::toggle(!set.every_window, tr!("screen-spaces.what.chosen"), act(Change::EveryWindow(false))),
            Extra::toggle(set.every_window, tr!("screen-spaces.what.all"), act(Change::EveryWindow(true))),
        ]);
        s.row(
            "\u{e737}",
            tr!("screen-spaces.staying"),
            &if set.apart().is_empty() {
                tr!("common.none").to_owned()
            } else {
                ui_trn!("count.applications", set.apart().len())
            },
            Some(Act::Show(Page::Staying)),
            Vec::new(),
        );
        s.row(
            "\u{e740}",
            tr!("full-screens.title"),
            &if set.full().is_empty() {
                tr!("common.none").to_owned()
            } else {
                ui_trn!("count.applications", set.full().len())
            },
            Some(Act::Show(Page::FullScreens)),
            Vec::new(),
        );
        s.head(tr!("screen-spaces.screens.head"));
        s.note(tr!("screen-spaces.aim.note"));
        s.buttons(vec![
            Extra::toggle(
                set.aimed == Aimed::Pointer,
                tr!("screen-spaces.aim.pointer"),
                act(Change::Aimed(Aimed::Pointer)),
            ),
            Extra::toggle(
                set.aimed == Aimed::Active,
                tr!("screen-spaces.aim.active"),
                act(Change::Aimed(Aimed::Active)),
            ),
            Extra::toggle(set.aimed == Aimed::Main, tr!("screen-spaces.aim.main"), act(Change::Aimed(Aimed::Main))),
        ]);
        if let Some(linked) = self.screens_linked() {
            let text = tr!("screen-spaces.link.detail");
            s.toggle(linked, tr!("screen-spaces.link"), text, act(Change::Linked));
        }
        let text = tr!("screen-spaces.go-back.detail");
        s.toggle(set.go_back, tr!("screen-spaces.go-back"), text, act(Change::GoBack(!set.go_back)));
        s.foot(Look::Button, tr!("screen-spaces.open-shortcuts"), Act::Show(Page::Keys));
    }

    pub(super) fn staying_page(&self, s: &mut Sheet<'_>) {
        s.title = tr!("screen-spaces.staying").into();
        s.detail = tr!("screen-spaces.staying.detail").into();
        let set = &self.settings.screens;
        let all = open_programs(set.apart());
        s.gap(6);
        for exe in all {
            let on = set.leaves(&exe);
            let name = shown_name(stem(&exe));
            let detail = if on { tr!("screen-spaces.staying.on") } else { tr!("screen-spaces.staying.off") };
            s.toggle(on, &name, detail, Act::Screens(Change::Leave(exe, !on)));
        }
        s.note(tr!("common.open-first"));
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    pub(super) fn full_page(&self, s: &mut Sheet<'_>) {
        s.title = tr!("full-screens.title").into();
        s.detail = tr!("full-screens.detail").into();
        let set = &self.settings.screens;
        s.gap(6);
        for exe in open_programs(set.full()) {
            let on = set.gives_full(&exe);
            let guest = full::guest_of(&exe);
            let name = guest.map_or_else(|| shown_name(stem(&exe)), |g| g.name.to_owned());
            let detail = match guest {
                Some(g) => match g.release() {
                    Some(k) => ui_tr!("full-screens.machine.keys", keys = k),
                    None => tr!("full-screens.machine").to_owned(),
                },
                None if on => tr!("full-screens.on").to_owned(),
                None => tr!("full-screens.off").to_owned(),
            };
            s.toggle(on, &name, &detail, Act::Screens(Change::Full(exe, !on)));
        }
        s.note(tr!("full-screens.note"));
        s.foot(Look::Button, tr!("common.back"), Act::Back);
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
