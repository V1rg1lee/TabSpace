//! Menus and notification area icon.

use super::*;
use crate::model::app_id::App as Known;
use crate::model::command::{GroupRef, Takes};
use crate::model::look::{Emblem, Picture, SIDES, SIZES, name_of};
use crate::model::settings::{CloseButton, Screen};
use crate::model::split::Axis;
use crate::model::tabs::Ends;
use crate::platform::startup::{self, Startup};
use choosing::Which;
use overview::shown_name;
use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_WARNING};
use windows_sys::Win32::UI::WindowsAndMessaging::{HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING};

/// Menu to open once the controller is free, because Windows runs its own loop there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Tray,
    Tab(u32, Win),
    /// The same, opened by the keyboard: beside the tab, not at the pointer.
    TabKeys(u32, Win),
    /// The same, in Mission Control.
    Mission(u32, Win),
    /// The "+" button.
    Plus(u32),
    /// Asks before closing many windows.
    Confirm,
    /// List of the tabs of a group.
    Tabs(u32),
}

/// Choice of the user in a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Choice {
    /// A command, on the tab or on the group whose menu it is.
    Run(Call),
    ForgetWaiting,
    Bar(BarSize),
    Side(Side),
    Hiding(Hiding),
    CloseButton(CloseButton),
    Regroup(Regroup),
    Hotkeys(bool),
    Previews(bool),
    Animations(bool),
    Screen(Screen),
    Ends(Ends),
    Follow(bool),
    ToSpaces(bool),
    Select(Win),
    /// The tab shows the title of its window again.
    OwnTitle,
    AppTint(Option<Tint>),
    CloseTabs(Which),
    CloseThem,
    Picture(Option<Picture>),
    /// Asks for an icon file.
    PictureFile,
    GroupHiding(Option<Hiding>),
    /// New group with this tab and windows to choose.
    NewWith,
    Include(String),
    /// Asks for a program to start in the group.
    OpenOther,
    /// Start with Windows.
    Startup(bool),
    /// Try the virtual desktops again after a failure.
    RetrySpaces,
    Exclude,
    /// Changes nothing.
    Nothing,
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
    Sub(String, Vec<Item>),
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
            Item::Sub(text, inner) => (MF_POPUP, build(inner, choices) as usize, text.as_str()),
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
            Menu::Tab(gid, w) | Menu::TabKeys(gid, w) | Menu::Mission(gid, w) => {
                self.index(gid).map_or_else(Vec::new, |g| self.tab_items(g, w))
            }
            Menu::Plus(gid) => self.index(gid).map_or_else(Vec::new, |g| self.plus_items(g)),
            Menu::Confirm => self.confirm_items(),
            Menu::Tabs(gid) => self.index(gid).map_or_else(Vec::new, |g| self.list_items(g)),
        }
    }

    /// Where a menu opens: at the pointer, or beside the button that lists the tabs, or beside a tab.
    pub(super) fn menu_place(&self, menu: Menu) -> (i32, i32) {
        let beside_bar = || {
            let (gid, w) = match menu {
                Menu::Tabs(gid) => (gid, None),
                Menu::TabKeys(gid, w) => (gid, Some(w)),
                _ => return None,
            };
            let gr = &self.groups[self.index(gid)?];
            let (bar, (strip, _), l) = (gr.bar.rect()?, gr.strip(), gr.layout());
            let tab = w.and_then(|w| gr.tabs.position(w)).and_then(|i| l.tab(i));
            let r = tab.or(l.more).or(l.tabs.first().map(|t| t.1)).unwrap_or(strip);
            Some(match gr.stance.side {
                Side::Top => (bar.l + r.l, bar.t + strip.b),
                Side::Bottom => (bar.l + r.l, bar.t + strip.t),
                Side::Left => (bar.l + strip.r, bar.t + r.t),
                Side::Right => (bar.l + strip.l, bar.t + r.t),
            })
        };
        beside_bar().unwrap_or_else(win::cursor)
    }

    fn tray_items(&self) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let s = &self.settings;
        // The column of the shortcuts says what really works.
        let with_keys = |id: Id, text: &str| {
            let keys = (s.hotkeys && s.shortcut(id).is_some()).then(|| s.keys(id));
            Item::Do(Choice::Run(id.into()), keys.map_or_else(|| text.to_owned(), |k| format!("{text}\t{k}")))
        };
        let mut items = vec![
            with_keys(Id::NewGroup, "New group…"),
            with_keys(Id::MissionControl, "Mission Control…"),
            with_keys(Id::Switcher, "Switcher…"),
            with_keys(Id::Navigator, "Spaces…"),
            with_keys(Id::ScreenSpaces, "Spaces of the screens…"),
            with_keys(Id::Workspaces, "Workspaces…"),
            with_keys(Id::Rules, "Automatic rules…"),
            with_keys(Id::Shortcuts, "Keyboard shortcuts…"),
            with_keys(Id::Inputs, "Corners, edges and gestures…"),
            with_keys(Id::Integration, "Switcher and Windows…"),
        ];
        if self.auto.rules.iter().any(|r| r.on) {
            let pause = Choice::Run(Id::PauseRules.into());
            items.push(Item::Option(pause, "Pause the automatic rules".into(), self.auto.paused));
        }
        if self.waiting.iter().any(|a| !a.missing().is_empty()) {
            items.push(act(Choice::ForgetWaiting, "Stop waiting for missing windows"));
        }
        if self.dissolved.is_some() {
            items.push(with_keys(Id::Reform, "Restore the last dissolved group"));
        }
        let theme =
            |t, text| Item::Option(with_word(Id::ThemeOf, name_of(&THEMES, &t)), String::from(text), s.theme == t);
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
            sub("Theme", themes),
            sub("Tab bars", self.bars_items()),
            sub("At startup, restore groups", regroups),
            sub(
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
            sub(
                "Mission Control",
                vec![
                    screen(Screen::Pointer, "On the screen of the pointer"),
                    screen(Screen::Active, "On the screen of the active window"),
                    Item::Line,
                    Item::Option(Choice::Animations(!s.animations), "Animations".into(), s.animations),
                ],
            ),
            sub("Excluded applications", excluded),
            Item::Option(Choice::Hotkeys(!s.hotkeys), "Use the keyboard shortcuts".into(), s.hotkeys),
            Item::Option(
                Choice::Ends(if s.ends == Ends::Wrap { Ends::Stop } else { Ends::Wrap }),
                "After the last tab, go to the first".into(),
                s.ends == Ends::Wrap,
            ),
            Item::Option(Choice::Previews(!s.previews), "Preview tabs under the pointer".into(), s.previews),
            match startup::state() {
                Startup::Blocked => Item::Off("Start with Windows: turned off in the settings of Windows"),
                now => {
                    Item::Option(Choice::Startup(now == Startup::Off), "Start with Windows".into(), now == Startup::On)
                }
            },
            Item::Line,
        ]);
        if self.local.is_some() {
            items.push(with_keys(Id::ShowAllWindows, "Show every window of the Spaces"));
        }
        items.push(with_keys(Id::Quit, "Restore everything and quit"));
        items
    }

    /// Settings of all the bars.
    fn bars_items(&self) -> Vec<Item> {
        let s = &self.settings;
        let side = |v, text: &str| Item::Option(Choice::Side(v), text.into(), s.side == v);
        let size = |v, text: &str| Item::Option(Choice::Bar(v), text.into(), s.bar == v);
        let cross = |v, text: &str| Item::Option(Choice::CloseButton(v), text.into(), s.close_button == v);
        let hides = s.hiding == Hiding::Always;
        vec![
            side(Side::Top, "On top"),
            side(Side::Bottom, "At the bottom"),
            side(Side::Left, "On the left"),
            side(Side::Right, "On the right"),
            Item::Line,
            size(BarSize::Normal, "Normal"),
            size(BarSize::Compact, "Compact"),
            size(BarSize::Icons, "Icons only"),
            Item::Line,
            Item::Option(Choice::Hiding(other(hides)), "Hide until the pointer comes".into(), hides),
            sub(
                "Close button",
                vec![
                    cross(CloseButton::Active, "On the active tab and under the pointer"),
                    cross(CloseButton::Hover, "Under the pointer only"),
                    cross(CloseButton::Never, "Never"),
                ],
            ),
        ]
    }

    /// Settings of one group, over those of all the bars.
    fn look_items(&self, g: usize) -> Vec<Item> {
        let look = &self.groups[g].look;
        let side = |v: Option<Side>, text: &str| {
            let word = v.map_or("default", |v| name_of(&SIDES, &v));
            Item::Option(with_word(Id::BarSide, word), text.into(), look.side == v)
        };
        let size = |v: Option<BarSize>, text: &str| {
            let word = v.map_or("default", |v| name_of(&SIZES, &v));
            Item::Option(with_word(Id::BarSize, word), text.into(), look.size == v)
        };
        let hide = |v, text: &str| Item::Option(Choice::GroupHiding(v), text.into(), look.hiding == v);
        let picture = |v: Option<Picture>, text: String| {
            let on = look.picture == v;
            Item::Option(Choice::Picture(v), text, on)
        };
        let mut pictures = vec![
            picture(None, "None".into()),
            picture(Some(Picture::Active), "The application in front".into()),
            picture(Some(Picture::TabSpace), "TabSpace".into()),
            Item::Line,
        ];
        let programs = self.programs_of(g);
        if !programs.is_empty() {
            pictures.extend(programs.into_iter().map(|p| {
                let name = shown_name(stem(&p));
                picture(Some(Picture::Application(p)), name)
            }));
            pictures.push(Item::Line);
        }
        pictures.extend(Emblem::ALL.map(|(name, e)| picture(Some(Picture::Emblem(e)), capital(name))));
        pictures.push(Item::Line);
        let file = matches!(look.picture, Some(Picture::File(_)));
        pictures.push(Item::Option(Choice::PictureFile, "Choose a file\u{2026}".into(), file));
        const SAME: &str = "Same as the other bars";
        vec![
            sub("Color", tints(look.tint, |t| with_word(Id::ColorGroup, tint_word(t)))),
            sub("Icon", pictures),
            sub(
                "Place of the bar",
                vec![
                    side(None, SAME),
                    Item::Line,
                    side(Some(Side::Top), "On top"),
                    side(Some(Side::Bottom), "At the bottom"),
                    side(Some(Side::Left), "On the left"),
                    side(Some(Side::Right), "On the right"),
                ],
            ),
            sub(
                "Size of the bar",
                vec![
                    size(None, SAME),
                    Item::Line,
                    size(Some(BarSize::Normal), "Normal"),
                    size(Some(BarSize::Compact), "Compact"),
                    size(Some(BarSize::Icons), "Icons only"),
                ],
            ),
            sub(
                "Hide the bar",
                vec![
                    hide(None, SAME),
                    Item::Line,
                    hide(Some(Hiding::Never), "Never"),
                    hide(Some(Hiding::Always), "Until the pointer comes"),
                ],
            ),
            Item::Option(
                Choice::Run(Id::TaskbarGroup.into()),
                "One button in the taskbar".into(),
                self.has_one_button(g),
            ),
        ]
    }

    fn plus_items(&self, g: usize) -> Vec<Item> {
        let mut items =
            vec![Item::Do(Choice::Run(Id::AddWindows.into()), "Add open windows\u{2026}".into()), Item::Line];
        items.push(Item::Say("Open a new window of".into()));
        items.extend(self.opening_items(g));
        items
    }

    /// Applications to start in a group: its own first.
    fn opening_items(&self, g: usize) -> Vec<Item> {
        let (here, others) = self.known_apps(g);
        let open = |a: Known| {
            let call = Call { id: Id::OpenInGroup, arg: a.id.key().map(Arg::Application) };
            Item::Do(Choice::Run(call), escaped(&a.id.label()))
        };
        let mut items: Vec<Item> = here.into_iter().map(open).collect();
        items.push(Item::Line);
        if !others.is_empty() {
            items.push(sub("Applications of the workspaces", others.into_iter().map(open).collect()));
        }
        items.push(Item::Do(Choice::OpenOther, "A program\u{2026}".into()));
        items
    }

    fn confirm_items(&self) -> Vec<Item> {
        let n = self.to_close.len();
        vec![
            Item::Say(format!("{n} windows will be asked to close. Each one may offer to save.")),
            Item::Line,
            Item::Do(Choice::CloseThem, format!("Close {n} windows")),
            Item::Do(Choice::Nothing, "Cancel".into()),
        ]
    }

    /// What can be done to a tab, or to all the chosen ones if it is one of them, then to its group.
    fn tab_items(&self, g: usize, w: Win) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let (gr, m) = (&self.groups[g], self.reg.get(w));
        let app = m.map_or("this application", |m| stem(&m.exe));
        let wins = self.chosen(w);
        let n = wins.len();
        let what = |one: &str, many: &str| if n == 1 { one.to_owned() } else { many.replace('#', &n.to_string()) };
        // Windows of two desktops cannot share a frame: only the groups shown here are on offer.
        let others = |id: Id| -> Vec<Item> {
            let to = |o: usize| {
                let gr = &self.groups[o];
                let to = GroupRef { key: gr.key, name: gr.name.clone() };
                Item::Do(Choice::Run(Call::with(id, Arg::Group(to))), escaped(&self.label(o)))
            };
            (0..self.groups.len()).filter(|&o| o != g && self.same_space(o, g)).map(to).collect()
        };
        let mut moves = others(Id::TabsToGroup);
        if !moves.is_empty() {
            moves.push(Item::Line);
        }
        if n > 1 && n < gr.tabs.len() {
            moves.push(run(Id::SplitTabs, "New group"));
        }
        moves.push(act(Choice::NewWith, "New group with other windows\u{2026}"));
        moves.push(sub("Space", self.space_items(g, Id::TabsToSpace, Id::TabsToNewSpace)));

        let mut items = Vec::new();
        if n == 1 {
            items.push(run(Id::RenameTab, "Name this tab\u{2026}"));
            if m.is_some_and(|m| !m.name.is_empty()) {
                items.push(act(Choice::OwnTitle, "Show the title of the window again"));
            }
        }
        let pinned = wins.iter().all(|&w| gr.tabs.is_pinned(w));
        items.push(run(
            Id::PinTab,
            &if pinned {
                what("Unpin this tab", "Unpin these # tabs")
            } else {
                what("Pin this tab", "Pin these # tabs")
            },
        ));
        let mut colors = tints(m.and_then(|m| m.tint), |t| with_word(Id::ColorTab, tint_word(t)));
        if n == 1 {
            let tint = m.and_then(|m| self.settings.app_tint(&m.exe));
            colors
                .extend([Item::Line, sub(&format!("All the tabs of {}", escaped(app)), tints(tint, Choice::AppTint))]);
        }
        let panes = self.pane_items(g, w, n);
        if !panes.is_empty() {
            items.push(sub("Split view", panes));
        }
        items.extend([
            sub("Color", colors),
            sub(&what("Move this tab to", "Move these # tabs to"), moves),
            run(Id::DetachTab, &what("Detach this window", "Detach these # windows")),
            run(
                if n == 1 { Id::CloseTab } else { Id::CloseChosen },
                &what("Close this window", "Close these # windows"),
            ),
        ]);
        if n == 1 {
            let many = [
                (Which::Others, "The other tabs".to_owned()),
                (
                    Which::After,
                    if gr.stance.side.vertical() { "The tabs below" } else { "The tabs to the right" }.into(),
                ),
                (
                    Which::Before,
                    if gr.stance.side.vertical() { "The tabs above" } else { "The tabs to the left" }.into(),
                ),
                (Which::Application, format!("All the tabs of {}", escaped(app))),
            ];
            let close = many.into_iter().filter_map(|(which, text)| {
                let n = self.meant(which, w).len();
                let choice =
                    if which == Which::Others { Choice::Run(Id::CloseOthers.into()) } else { Choice::CloseTabs(which) };
                (n > 0).then(|| Item::Do(choice, format!("{text} ({n})")))
            });
            let close: Vec<Item> = close.collect();
            if !close.is_empty() {
                items.push(sub("Close several windows", close));
            }
        }
        items.extend([
            Item::Line,
            run(
                Id::RenameGroup,
                if gr.name.is_empty() { "Name the group\u{2026}" } else { "Rename the group\u{2026}" },
            ),
            run(Id::AddWindows, "Add windows to the group\u{2026}"),
            sub("Open in the group", self.opening_items(g)),
            sub("Look of the group", self.look_items(g)),
            sub(
                "Sort the tabs",
                match Id::SortTabs.get().takes {
                    Takes::Word(all) => {
                        all.iter().map(|w| Item::Do(with_word(Id::SortTabs, w.0), w.1.to_owned())).collect()
                    }
                    _ => Vec::new(),
                },
            ),
            Item::Option(Choice::Run(Id::OnTop.into()), "Keep the group on top".into(), gr.look.on_top),
        ]);
        let mergeable = others(Id::MergeGroup);
        if !mergeable.is_empty() {
            items.push(sub("Merge the group into", mergeable));
        }
        items.extend([
            sub("Move the group to Space", self.space_items(g, Id::GroupToSpace, Id::GroupToNewSpace)),
            run(Id::Dissolve, "Dissolve the group"),
            Item::Line,
            act(Choice::Exclude, &format!("Never group {}", escaped(app))),
        ]);
        if let Some(why) = self.auto.why(w) {
            items.extend([Item::Line, Item::Say(escaped(why))]);
        }
        items
    }

    /// Tabs shown together: this one with others, the chosen ones, or changes of the present layout.
    fn pane_items(&self, g: usize, w: Win, n: usize) -> Vec<Item> {
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let gr = &self.groups[g];
        if gr.tabs.len() < 2 {
            return Vec::new();
        }
        if n > 1 {
            return vec![
                run(Id::SplitAcross, &format!("Show these {n} tabs side by side")),
                run(Id::SplitDown, &format!("Show these {n} tabs one above another")),
            ];
        }
        let called = |w: Win| {
            let name = |m: &registry::Member| if m.name.is_empty() { m.title.clone() } else { m.name.clone() };
            shortened(&self.reg.get(w).map_or_else(String::new, name))
        };
        let others = || {
            let all = gr.tabs.items().iter().enumerate().take(99).filter(|t| !gr.shows(*t.1));
            all.map(|(i, &o)| {
                Item::Do(Choice::Run(Call::with(Id::AddPane, Arg::Place(i as u8 + 1))), escaped(&called(o)))
            })
            .collect::<Vec<Item>>()
        };
        let Some(s) = &gr.split else {
            let mut items = vec![run(Id::SplitAcross, "Side by side"), run(Id::SplitDown, "One above the other")];
            if w == gr.tabs.active() {
                items.push(sub("Side by side with", others()));
            } else {
                items.insert(0, Item::Say(format!("With {}:", escaped(&called(gr.tabs.active())))));
            }
            return items;
        };
        let mut items = Vec::new();
        if gr.shows(w) {
            items.push(run(Id::RemovePane, "Hide this pane"));
        } else {
            let at = gr.tabs.position(w).map_or(1, |i| i.min(98) as u8 + 1);
            items.push(Item::Do(Choice::Run(Call::with(Id::AddPane, Arg::Place(at))), "Show this tab too".into()));
        }
        let more = others();
        if !more.is_empty() && gr.shows(w) {
            items.push(sub("Show another tab beside", more));
        }
        items.extend([
            Item::Line,
            run(Id::SwapPanes, "Swap the panes"),
            run(Id::EqualPanes, "Same size for all"),
            run(Id::RotatePanes, if s.axis() == Axis::Row { "One above the other" } else { "Side by side" }),
            Item::Option(Choice::Run(Id::ExpandPane.into()), "Expand the pane in use".into(), s.is_expanded()),
            Item::Line,
            run(Id::CloseSplit, "Show one tab at a time"),
        ]);
        items
    }

    fn space_items(&self, g: usize, known: Id, new: Id) -> Vec<Item> {
        if !self.spaces_ok {
            let retry = Item::Do(Choice::RetrySpaces, "Try again".into());
            return vec![Item::Off("Virtual desktops do not respond"), retry];
        }
        let mut items = Vec::new();
        for d in self.layout.iter().flat_map(Layout::desktops) {
            let name = self.layout.as_ref().and_then(|l| l.label(d.id)).unwrap_or_default();
            let to = Choice::Run(Call::with(known, Arg::Space { id: d.id, name: d.name.clone() }));
            items.push(Item::Option(to, escaped(&name), d.id == self.groups[g].space));
        }
        if !items.is_empty() {
            items.push(Item::Line);
        }
        items.push(Item::Do(Choice::Run(new.into()), "New Space".into()));
        items
    }

    fn list_items(&self, g: usize) -> Vec<Item> {
        let gr = &self.groups[g];
        let title = |w: Win| self.reg.get(w).map_or_else(String::new, |m| escaped(&shortened(m.called())));
        let item = |&w: &Win| Item::Option(Choice::Select(w), title(w), w == gr.tabs.active());
        let mut items: Vec<Item> = gr.tabs.items().iter().map(item).collect();
        if (1..items.len()).contains(&gr.tabs.pinned()) {
            items.insert(gr.tabs.pinned(), Item::Line);
        }
        items
    }

    /// What the user chose, or nothing. A choice may need one more question.
    pub(super) fn on_choice(&mut self, menu: Menu, choice: Option<Choice>) -> Option<Menu> {
        let next = self.chosen_in_menu(menu, choice);
        if self.overview.is_some() && next.is_none() {
            self.menu_closed_over_overview();
        }
        next
    }

    fn chosen_in_menu(&mut self, menu: Menu, choice: Option<Choice>) -> Option<Menu> {
        let tab = match menu {
            Menu::Tab(gid, w) | Menu::TabKeys(gid, w) | Menu::Mission(gid, w) => self.index(gid).map(|g| (g, gid, w)),
            Menu::Tabs(gid) | Menu::Plus(gid) => self.index(gid).map(|g| (g, gid, self.groups[g].tabs.active())),
            Menu::Tray | Menu::Confirm => None,
        };
        let ctx = tab.map(|(_, _, w)| self.context_of(w)).unwrap_or_default();
        let chosen = tab.map(|(_, _, w)| self.chosen(w)).unwrap_or_default();
        if choice.is_some() {
            self.unselect();
        }
        match (choice, tab) {
            (Some(Choice::Run(call)), _) => {
                // What the notification area offers is about the group in front, as with the keyboard.
                let ctx = if tab.is_some() { ctx } else { self.context() };
                let ran = self.run(&call, &ctx, Source::Menu);
                return self.after(ran);
            }
            (Some(Choice::Animations(on)), _) => self.set(|s| s.animations = on),
            (Some(Choice::Screen(w)), _) => self.set(|s| s.screen = w),
            (Some(Choice::Ends(e)), _) => self.set(|s| s.ends = e),
            (Some(Choice::Follow(on)), _) => self.set(|s| s.follow = on),
            (Some(Choice::ToSpaces(on)), _) => self.set(|s| s.to_spaces = on),
            (Some(Choice::Startup(on)), _) => self.start_with_windows(on),
            (Some(Choice::OpenOther), Some((_, gid, _))) => self.choose_program(gid),
            (Some(Choice::ForgetWaiting), _) => {
                self.waiting.clear();
                self.save_session();
            }
            (Some(Choice::Bar(b)), _) => self.set(|s| s.bar = b),
            (Some(Choice::Side(v)), _) => self.set(|s| s.side = v),
            (Some(Choice::Hiding(v)), _) => self.set(|s| s.hiding = v),
            (Some(Choice::CloseButton(v)), _) => self.set(|s| s.close_button = v),
            (Some(Choice::Regroup(r)), _) => self.set(|s| s.regroup = r),
            (Some(Choice::Hotkeys(on)), _) => self.set(|s| s.hotkeys = on),
            (Some(Choice::Include(e)), _) => self.set(|s| s.include(&e)),
            (Some(Choice::Previews(on)), _) => self.set(|s| s.previews = on),
            (Some(Choice::Select(w)), Some((g, ..))) => {
                if self.groups[g].tabs.position(w).is_some() {
                    self.select(g, w);
                }
            }
            (Some(Choice::OwnTitle), Some((_, _, w))) => self.name_tab(w, ""),
            (Some(Choice::AppTint(t)), Some((_, _, w))) => {
                if let Some(exe) = self.reg.get(w).map(|m| m.exe.clone()) {
                    self.set(|s| s.set_app_tint(&exe, t));
                }
            }
            (Some(Choice::Picture(p)), Some((g, ..))) => self.change_look(g, |l| l.picture = p),
            (Some(Choice::PictureFile), Some((g, ..))) => self.set_picture(g, "file"),
            (Some(Choice::GroupHiding(v)), Some((g, ..))) => self.change_look(g, |l| l.hiding = v),
            (Some(Choice::NewWith), Some(_)) => self.open_picker(None, &chosen),
            (Some(Choice::RetrySpaces), _) => self.spaces_ok = true,
            (Some(Choice::Exclude), Some((_, _, w))) => self.exclude(w),
            (Some(Choice::CloseTabs(which)), Some((_, _, w))) => {
                return self.close_all(self.meant(which, w));
            }
            (Some(Choice::CloseThem), _) => self.close_now(),
            (None | Some(Choice::Nothing), _) if self.overview.is_some() => self.to_close.clear(),
            // Menu closed without a choice: the keyboard goes back to the application.
            (None, Some((g, ..))) => {
                self.groups[g].tabs.active().activate();
            }
            (None | Some(Choice::Nothing), None) if menu == Menu::Confirm => {
                let kept = mem::take(&mut self.to_close);
                if let Some(g) = kept.first().and_then(|&w| self.group_of(w)) {
                    self.groups[g].tabs.active().activate();
                }
            }
            _ => {}
        }
        None
    }

    /// Changes a setting, saves it and applies it at once.
    pub(super) fn set(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.settings.clone();
        change(&mut self.settings);
        if self.settings == before {
            return;
        }
        self.save_settings();
        let keys = |s: &Settings| if s.hotkeys { s.every_shortcut() } else { Vec::new() };
        if keys(&self.settings) != keys(&before) {
            self.bind_keys();
        }
        if self.settings.alt_tab != before.alt_tab {
            self.mind_alt_tab();
        }
        if self.settings.taskbar != before.taskbar {
            self.mind_taskbar();
        }
        if self.settings.quiet() != before.quiet() {
            self.mind_front();
        }
        if self.settings.inputs != before.inputs || self.settings.bindings() != before.bindings() {
            self.watch_pointer();
        }
        self.theme = Theme::current(self.settings.theme);
        for g in 0..self.groups.len() {
            self.restance(g);
            self.render(g);
        }
    }

    /// Turned on or off by the user only.
    pub(super) fn start_with_windows(&mut self, on: bool) {
        match startup::set(on) {
            Ok(()) => self.diary.note(if on { "starts with Windows" } else { "no longer starts with Windows" }),
            Err(e) => {
                self.diary.note(&format!("start with Windows not changed: {e}"));
                self.notify("Windows refused to change what starts with it.");
            }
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

fn sub(text: &str, items: Vec<Item>) -> Item {
    Item::Sub(text.to_owned(), items)
}

/// What the option "hide" becomes once pressed.
const fn other(hides: bool) -> Hiding {
    if hides { Hiding::Never } else { Hiding::Always }
}

/// A command and the word it takes.
fn with_word(id: Id, word: &str) -> Choice {
    Choice::Run(Call::with(id, Arg::Word(word.to_owned())))
}

fn tint_word(t: Option<Tint>) -> &'static str {
    t.map_or("none", |t| name_of(&Tint::ALL, &t))
}

/// Every color, and none.
fn tints(now: Option<Tint>, choice: fn(Option<Tint>) -> Choice) -> Vec<Item> {
    let mut items = vec![Item::Option(choice(None), "None".into(), now.is_none()), Item::Line];
    items.extend(Tint::ALL.map(|(name, t)| Item::Option(choice(Some(t)), capital(name), now == Some(t))));
    items
}

fn capital(word: &str) -> String {
    let mut c = word.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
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
