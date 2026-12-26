//! Menus and notification area icon.

use super::*;
use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_WARNING, NIM_MODIFY};
use windows_sys::Win32::UI::WindowsAndMessaging::{HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING};

/// Menu to open once the controller is free, because Windows runs its own loop there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Tray,
    Tab(u32, Win),
}

/// Choice of the user in a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Choice {
    New,
    ForgetWaiting,
    Theme(ThemeChoice),
    Bar(BarSize),
    Regroup(Regroup),
    Hotkeys(bool),
    Include(String),
    Quit,
    Detach,
    Add,
    ToNewSpace,
    Dissolve,
    Exclude,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Item {
    Line,
    Do(Choice, String),
    /// Option of a setting, checked or not.
    Option(Choice, &'static str, bool),
    Off(&'static str),
    Sub(&'static str, Vec<Item>),
}

/// Fills a menu; `choices` receives the choices in the order of their identifiers (1, 2, 3…).
fn build(items: &[Item], choices: &mut Vec<Choice>) -> HMENU {
    // SAFETY: call without arguments.
    let m = unsafe { CreatePopupMenu() };
    for i in items {
        let (flags, id, text) = match i {
            Item::Line => (MF_SEPARATOR, 0, ""),
            Item::Off(text) => (MF_STRING | MF_GRAYED, 0, *text),
            Item::Sub(text, inner) => (MF_POPUP, build(inner, choices) as usize, *text),
            Item::Do(c, text) => {
                choices.push(c.clone());
                (MF_STRING, choices.len(), text.as_str())
            }
            Item::Option(c, text, on) => {
                choices.push(c.clone());
                (if *on { MF_CHECKED } else { MF_STRING }, choices.len(), *text)
            }
        };
        // SAFETY: the text lives during the call; a submenu is destroyed with its parent.
        unsafe { AppendMenuW(m, flags, id, wide(text).as_ptr()) };
    }
    m
}

/// Opens a menu and waits for the choice. The controller must not be borrowed meanwhile.
pub(super) fn open(items: &[Item], control: Win) -> Option<Choice> {
    let mut choices = Vec::new();
    let m = build(items, &mut choices);
    let (x, y) = win::cursor();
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
            Menu::Tab(_, w) => self.tab_items(w),
        }
    }

    fn tray_items(&self) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let s = &self.settings;
        let mut items = vec![act(Choice::New, "New group…\tCtrl+Alt+G")];
        if self.waiting.iter().any(|a| !a.missing().is_empty()) {
            items.push(act(Choice::ForgetWaiting, "Stop waiting for missing windows"));
        }
        let theme = |t, text| Item::Option(Choice::Theme(t), text, s.theme == t);
        let bar = |b, text| Item::Option(Choice::Bar(b), text, s.bar == b);
        let regroup = |r, text| Item::Option(Choice::Regroup(r), text, s.regroup == r);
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
            Item::Sub("Excluded applications", excluded),
            Item::Option(Choice::Hotkeys(!s.hotkeys), "Keyboard shortcuts", s.hotkeys),
            Item::Line,
            act(Choice::Quit, "Restore everything and quit\tCtrl+Alt+Shift+Q"),
        ]);
        items
    }

    fn tab_items(&self, w: Win) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let app = self.reg.get(w).map_or("this application", |m| stem(&m.exe));
        let space = "Send the group to a new desktop";
        vec![
            act(Choice::Detach, "Detach this window"),
            act(Choice::Add, "Add windows…"),
            if self.spaces_ok { act(Choice::ToNewSpace, space) } else { Item::Off(space) },
            act(Choice::Dissolve, "Dissolve the group"),
            Item::Line,
            act(Choice::Exclude, &format!("Never group {app}")),
            act(Choice::Close, "Close this window"),
        ]
    }

    pub(super) fn on_choice(&mut self, menu: Menu, choice: Option<Choice>) {
        let tab = if let Menu::Tab(gid, w) = menu { self.index(gid).map(|g| (g, gid, w)) } else { None };
        match (choice, tab) {
            (Some(Choice::New), _) => self.open_picker(None),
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
            (Some(Choice::Detach), Some((_, _, w))) => self.detach(w),
            (Some(Choice::Add), Some((_, gid, _))) => self.open_picker(Some(gid)),
            (Some(Choice::ToNewSpace), Some((g, ..))) => self.send_to_new_space(g),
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
        if self.settings.hotkeys != before.hotkeys {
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
            // SAFETY: system icon, never freed.
            hIcon: unsafe { LoadIconW(ptr::null_mut(), IDI_APPLICATION) },
            ..Default::default()
        };
        fill(&mut d.szTip, "TabSpace");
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

/// Copies a text into a fixed buffer, cut if needed and always zero-terminated.
fn fill(to: &mut [u16], text: &str) {
    let room = to.len() - 1;
    for (t, c) in to.iter_mut().zip(text.encode_utf16().take(room)) {
        *t = c;
    }
}
