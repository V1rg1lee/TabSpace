//! Menus and notification area icon.

use super::*;
use crate::model::settings::Screen;
use crate::model::tabs::Ends;
use pages::Page;
use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_WARNING};
use windows_sys::Win32::UI::WindowsAndMessaging::{HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING};

/// Menu to open once the controller is free, because Windows runs its own loop there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Tray,
    Tab(u32, Win),
    /// List of the tabs of a group.
    Tabs(u32),
}

/// Choice of the user in a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Choice {
    New,
    Spaces,
    MissionControl,
    Workspaces,
    Rules,
    PauseRules(bool),
    ForgetWaiting,
    Theme(ThemeChoice),
    Bar(BarSize),
    Regroup(Regroup),
    Hotkeys(bool),
    Previews(bool),
    Animations(bool),
    Screen(Screen),
    Ends(Ends),
    Follow(bool),
    ToSpaces(bool),
    /// Forms the last dissolved group again.
    Reform,
    Select(Win),
    Rename,
    /// New group with this tab and windows to choose.
    NewWith,
    MoveTo(u32),
    MergeInto(u32),
    Include(String),
    Quit,
    Detach,
    Add,
    ToSpace(space::Destination),
    /// Try the virtual desktops again after a failure.
    RetrySpaces,
    Dissolve,
    Exclude,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Item {
    Line,
    Do(Choice, String),
    /// Option of a setting, checked or not.
    Option(Choice, String, bool),
    Off(&'static str),
    /// Something to know, which cannot be chosen.
    Say(String),
    Sub(&'static str, Vec<Item>),
}

/// Fills a menu; `choices` receives the choices in the order of their identifiers (1, 2, 3…).
fn build(items: &[Item], choices: &mut Vec<Choice>) -> HMENU {
    // SAFETY: call without arguments.
    let m = unsafe { CreatePopupMenu() };
    for i in items {
        let (flags, id, text) = match i {
            Item::Line => (MF_SEPARATOR, 0, ""),
            Item::Say(text) => (MF_STRING | MF_GRAYED, 0, text.as_str()),
            Item::Off(text) => (MF_STRING | MF_GRAYED, 0, *text),
            Item::Sub(text, inner) => (MF_POPUP, build(inner, choices) as usize, *text),
            Item::Do(c, text) => {
                choices.push(c.clone());
                (MF_STRING, choices.len(), text.as_str())
            }
            Item::Option(c, text, on) => {
                choices.push(c.clone());
                (if *on { MF_CHECKED } else { MF_STRING }, choices.len(), text.as_str())
            }
        };
        // SAFETY: the text lives during the call; a submenu is destroyed with its parent.
        unsafe { AppendMenuW(m, flags, id, wide(text).as_ptr()) };
    }
    m
}

/// Opens a menu and waits for the choice. The controller must not be borrowed meanwhile.
pub(super) fn open(items: &[Item], (x, y): (i32, i32), control: Win) -> Option<Choice> {
    let mut choices = Vec::new();
    let m = build(items, &mut choices);
    control.activate();
    // SAFETY: menu created just above, destroyed here only once.
    let id = unsafe {
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, x, y, 0, control.hwnd(), ptr::null());
        DestroyMenu(m);
        r as usize
    };
    (id > 0).then(|| choices.swap_remove(id - 1))
}

impl App {
    pub(super) fn menu_items(&self, menu: Menu) -> Vec<Item> {
        match menu {
            Menu::Tray => self.tray_items(),
            Menu::Tab(gid, w) => self.index(gid).map_or_else(Vec::new, |g| self.tab_items(g, w)),
            Menu::Tabs(gid) => self.index(gid).map_or_else(Vec::new, |g| self.list_items(g)),
        }
    }

    /// Where a menu opens: at the pointer, or under the button that lists the tabs.
    pub(super) fn menu_place(&self, menu: Menu) -> (i32, i32) {
        let under_bar = || {
            let Menu::Tabs(gid) = menu else { return None };
            let gr = &self.groups[self.index(gid)?];
            let (bar, l) = (gr.bar.rect()?, gr.layout(self.settings.bar));
            Some((bar.l + l.more.or(l.tabs.first().copied())?.l, bar.t + gr.strip(self.settings.bar).0.h()))
        };
        under_bar().unwrap_or_else(win::cursor)
    }

    fn tray_items(&self) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let s = &self.settings;
        // The column of the shortcuts says what really works.
        let with_keys = |c, text: &str, a| {
            let keys = (s.hotkeys && s.shortcut(a).is_some()).then(|| s.keys(a));
            Item::Do(c, keys.map_or_else(|| text.to_owned(), |k| format!("{text}\t{k}")))
        };
        let mut items = vec![
            with_keys(Choice::New, "New group…", Action::NewGroup),
            with_keys(Choice::MissionControl, "Mission Control…", Action::MissionControl),
            with_keys(Choice::Spaces, "Spaces…", Action::Spaces),
            act(Choice::Workspaces, "Workspaces…"),
            act(Choice::Rules, "Automatic rules…"),
        ];
        if self.auto.rules.iter().any(|r| r.on) {
            let on = self.auto.paused;
            items.push(Item::Option(Choice::PauseRules(!on), "Pause the automatic rules".into(), on));
        }
        if self.waiting.iter().any(|a| !a.missing().is_empty()) {
            items.push(act(Choice::ForgetWaiting, "Stop waiting for missing windows"));
        }
        if self.dissolved.is_some() {
            items.push(act(Choice::Reform, "Restore the last dissolved group"));
        }
        let theme = |t, text| Item::Option(Choice::Theme(t), String::from(text), s.theme == t);
        let bar = |b, text| Item::Option(Choice::Bar(b), String::from(text), s.bar == b);
        let regroup = |r, text| Item::Option(Choice::Regroup(r), String::from(text), s.regroup == r);
        let screen = |w, text| Item::Option(Choice::Screen(w), String::from(text), s.screen == w);
        let excluded: Vec<Item> = if s.excluded().is_empty() {
            vec![Item::Off("None. Right-click a tab to add one.")]
        } else {
            let undo = |e: &String| Item::Do(Choice::Include(e.clone()), format!("Allow {e} again"));
            s.excluded().iter().map(undo).collect()
        };
        let themes = vec![
            theme(ThemeChoice::System, "Same as Windows"),
            theme(ThemeChoice::Light, "Light"),
            theme(ThemeChoice::Dark, "Dark"),
        ];
        let regroups = vec![
            regroup(Regroup::Applications, "With the same applications"),
            regroup(Regroup::SameWindows, "Only if the windows are still open"),
            regroup(Regroup::Never, "Never"),
        ];
        items.extend([
            Item::Line,
            Item::Sub("Theme", themes),
            Item::Sub("Bar height", vec![bar(BarSize::Normal, "Normal"), bar(BarSize::Compact, "Compact")]),
            Item::Sub("At startup, restore groups", regroups),
            Item::Sub(
                "Spaces",
                vec![
                    Item::Option(Choice::Follow(!s.follow), "Go with a group moved to another Space".into(), s.follow),
                    Item::Option(
                        Choice::ToSpaces(!s.to_spaces),
                        "At startup, send groups back to their Space".into(),
                        s.to_spaces,
                    ),
                ],
            ),
            Item::Sub(
                "Mission Control",
                vec![
                    screen(Screen::Pointer, "On the screen of the pointer"),
                    screen(Screen::Active, "On the screen of the active window"),
                    Item::Line,
                    Item::Option(Choice::Animations(!s.animations), "Animations".into(), s.animations),
                ],
            ),
            Item::Sub("Excluded applications", excluded),
            Item::Option(Choice::Hotkeys(!s.hotkeys), "Keyboard shortcuts".into(), s.hotkeys),
            Item::Option(
                Choice::Ends(if s.ends == Ends::Wrap { Ends::Stop } else { Ends::Wrap }),
                "After the last tab, go to the first".into(),
                s.ends == Ends::Wrap,
            ),
            Item::Option(Choice::Previews(!s.previews), "Preview tabs under the pointer".into(), s.previews),
            Item::Line,
            with_keys(Choice::Quit, "Restore everything and quit", Action::Quit),
        ]);
        items
    }

    fn tab_items(&self, g: usize, w: Win) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let app = self.reg.get(w).map_or("this application", |m| stem(&m.exe));
        // Windows of two desktops cannot share a frame: only the groups shown here are on offer.
        let others = |choice: fn(u32) -> Choice| -> Vec<Item> {
            let to = |o: usize| Item::Do(choice(self.groups[o].id), escaped(&self.label(o)));
            (0..self.groups.len()).filter(|&o| o != g && self.same_space(o, g)).map(to).collect()
        };
        let mut moves = others(Choice::MoveTo);
        if !moves.is_empty() {
            moves.push(Item::Line);
        }
        moves.push(act(Choice::NewWith, "New group\u{2026}"));
        let mut items = vec![
            act(Choice::Detach, "Detach this window"),
            Item::Sub("Move this tab to", moves),
            act(Choice::Close, "Close this window"),
            Item::Line,
            act(
                Choice::Rename,
                if self.groups[g].name.is_empty() { "Name the group\u{2026}" } else { "Rename the group\u{2026}" },
            ),
            act(Choice::Add, "Add windows to the group\u{2026}"),
        ];
        let mergeable = others(Choice::MergeInto);
        if !mergeable.is_empty() {
            items.push(Item::Sub("Merge the group into", mergeable));
        }
        items.extend([
            Item::Sub("Move the group to Space", self.space_items(g)),
            act(Choice::Dissolve, "Dissolve the group"),
            Item::Line,
            act(Choice::Exclude, &format!("Never group {app}")),
        ]);
        if let Some(why) = self.auto.why(w) {
            items.extend([Item::Line, Item::Say(escaped(why))]);
        }
        items
    }

    fn space_items(&self, g: usize) -> Vec<Item> {
        if !self.spaces_ok {
            let retry = Item::Do(Choice::RetrySpaces, "Try again".into());
            return vec![Item::Off("Virtual desktops do not respond"), retry];
        }
        let mut items = Vec::new();
        for d in self.layout.iter().flat_map(Layout::desktops) {
            let name = self.layout.as_ref().and_then(|l| l.label(d.id)).unwrap_or_default();
            let to = Choice::ToSpace(space::Destination::Known(d.id));
            items.push(Item::Option(to, escaped(&name), d.id == self.groups[g].space));
        }
        if !items.is_empty() {
            items.push(Item::Line);
        }
        items.push(Item::Do(Choice::ToSpace(space::Destination::New(String::new())), "New Space".into()));
        items
    }

    fn list_items(&self, g: usize) -> Vec<Item> {
        let gr = &self.groups[g];
        let title = |w: Win| self.reg.get(w).map_or_else(String::new, |m| escaped(&shortened(&m.title)));
        gr.tabs.items().iter().map(|&w| Item::Option(Choice::Select(w), title(w), w == gr.tabs.active())).collect()
    }

    pub(super) fn on_choice(&mut self, menu: Menu, choice: Option<Choice>) {
        let tab = match menu {
            Menu::Tab(gid, w) => self.index(gid).map(|g| (g, gid, w)),
            Menu::Tabs(gid) => self.index(gid).map(|g| (g, gid, self.groups[g].tabs.active())),
            Menu::Tray => None,
        };
        match (choice, tab) {
            (Some(Choice::New), _) => self.open_picker(None, &[]),
            (Some(Choice::Spaces), _) => self.open_navigator(),
            (Some(Choice::MissionControl), _) => self.open_overview(),
            (Some(Choice::Workspaces), _) => self.open_manager(Page::List),
            (Some(Choice::Rules), _) => self.open_manager(Page::Rules),
            (Some(Choice::PauseRules(on)), _) => self.pause_rules(on),
            (Some(Choice::Animations(on)), _) => self.set(|s| s.animations = on),
            (Some(Choice::Screen(w)), _) => self.set(|s| s.screen = w),
            (Some(Choice::Ends(e)), _) => self.set(|s| s.ends = e),
            (Some(Choice::Follow(on)), _) => self.set(|s| s.follow = on),
            (Some(Choice::ToSpaces(on)), _) => self.set(|s| s.to_spaces = on),
            (Some(Choice::Quit), _) => self.quit(),
            (Some(Choice::ForgetWaiting), _) => {
                self.waiting.clear();
                self.save_session();
            }
            (Some(Choice::Theme(t)), _) => self.set(|s| s.theme = t),
            (Some(Choice::Bar(b)), _) => self.set(|s| s.bar = b),
            (Some(Choice::Regroup(r)), _) => self.set(|s| s.regroup = r),
            (Some(Choice::Hotkeys(on)), _) => self.set(|s| s.hotkeys = on),
            (Some(Choice::Include(e)), _) => self.set(|s| s.include(&e)),
            (Some(Choice::Previews(on)), _) => self.set(|s| s.previews = on),
            (Some(Choice::Reform), _) => self.reform(),
            (Some(Choice::Select(w)), Some((g, ..))) => {
                if self.groups[g].tabs.position(w).is_some() {
                    self.select(g, w);
                }
            }
            (Some(Choice::Rename), Some((g, ..))) => self.rename(g),
            (Some(Choice::NewWith), Some((_, _, w))) => self.open_picker(None, &[w]),
            (Some(Choice::MoveTo(to)), Some((_, _, w))) => self.transfer(w, to, usize::MAX),
            (Some(Choice::MergeInto(to)), Some((_, gid, _))) => self.merge(gid, to, usize::MAX),
            (Some(Choice::Detach), Some((_, _, w))) => self.detach(w),
            (Some(Choice::Add), Some((_, gid, _))) => self.open_picker(Some(gid), &[]),
            (Some(Choice::ToSpace(to)), Some((g, ..))) => self.send_to_space(g, to),
            (Some(Choice::RetrySpaces), _) => self.spaces_ok = true,
            (Some(Choice::Dissolve), Some((g, ..))) => self.dissolve(g, Why::Dissolved),
            (Some(Choice::Exclude), Some((_, _, w))) => self.exclude(w),
            (Some(Choice::Close), Some((_, _, w))) => {
                self.reg.close(w, Asked::Menu);
            }
            // Menu closed without a choice: the keyboard goes back to the application.
            (None, Some((g, ..))) => {
                self.groups[g].tabs.active().activate();
            }
            _ => {}
        }
    }

    /// Changes a setting, saves it and applies it at once.
    pub(super) fn set(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.settings.clone();
        change(&mut self.settings);
        if self.settings == before {
            return;
        }
        self.save_settings();
        let keys = |s: &Settings| Action::ALL.map(|a| s.shortcut(a.0).filter(|_| s.hotkeys));
        if keys(&self.settings) != keys(&before) {
            self.bind_keys();
        }
        self.theme = Theme::current(self.settings.theme);
        for g in 0..self.groups.len() {
            if self.settings.bar != before.bar {
                let dpi = self.groups[g].monitor().dpi;
                // The top of the bar does not move: the windows gain or give back the
                // difference.
                self.groups[g].frame.t += self.bar_height(dpi) - scale(before.bar.height(), dpi);
                self.align(g);
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
            self.render(g);
        }
    }

    fn icon_data(&self) -> NOTIFYICONDATAW {
        let mut d = NOTIFYICONDATAW {
            cbSize: mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.control.hwnd(),
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            hIcon: icon::logo(),
            ..Default::default()
        };
        let here = self.layout.as_ref().filter(|l| l.desktops().len() > 1).and_then(|l| l.label(l.current()));
        fill(&mut d.szTip, &here.map_or_else(|| "TabSpace".to_owned(), |h| format!("TabSpace: {h}")));
        d
    }

    pub(super) fn tray(&self, action: u32) {
        let d = self.icon_data();
        // SAFETY: complete structure, zero-terminated text.
        unsafe { Shell_NotifyIconW(action, &d) };
    }

    /// Tells the user about a problem they must know.
    pub(super) fn notify(&self, text: &str) {
        let mut d = self.icon_data();
        d.uFlags |= NIF_INFO;
        d.dwInfoFlags = NIIF_WARNING;
        fill(&mut d.szInfoTitle, "TabSpace");
        fill(&mut d.szInfo, text);
        // SAFETY: complete structure, zero-terminated texts.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
    }
}

/// In a menu, `&` underlines the next letter, and a tab starts the column of the shortcuts.
fn escaped(text: &str) -> String {
    text.replace('&', "&&").replace('\t', " ")
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= 70 { text.to_owned() } else { text.chars().take(69).chain(['\u{2026}']).collect() }
}

/// Copies a text into a fixed buffer, cut if needed and always zero-terminated.
fn fill(to: &mut [u16], text: &str) {
    let room = to.len() - 1;
    for (t, c) in to.iter_mut().zip(text.encode_utf16().take(room)) {
        *t = c;
    }
}
