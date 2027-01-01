//! Menus and notification area icon.

use super::*;
use crate::model::app_id::App as Known;
use crate::model::command::{GroupRef, Takes};
use crate::model::look::{Emblem, Picture, SIDES, SIZES, name_of};
use crate::model::settings::{CloseButton, Screen};
use crate::model::split::{Axis, Edge};
use crate::model::tabs::Ends;
use crate::model::text;
use crate::platform::startup;
use choosing::Which;
use overview::shown_name;
use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_WARNING};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, TPM_LAYOUTRTL, TPM_RIGHTALIGN,
};

/// Menu to open once the controller is free, because Windows runs its own loop there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Tray,
    Swatch(Win, u32),
    Tab(u32, Win),
    /// The same, opened by the keyboard: beside the tab, not at the pointer.
    TabKeys(u32, Win),
    /// The same, in Mission Control.
    Mission(u32, Win),
    /// Stack of a group, by their numbers.
    Stack(u32, u32),
    /// The "+" button.
    Plus(u32),
    /// Asks before closing many windows.
    Confirm,
    /// List of the tabs of a group.
    Tabs(u32),
    /// Main actions of a group, from its button.
    Group(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TintTarget {
    Tabs,
    Stack,
    Group,
    Application,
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
    Tint(TintTarget, Option<Tint>),
    PickTint(TintTarget, Option<Tint>),
    CloseTabs(Which),
    /// Puts the tabs into this stack of their group.
    ToStack(u32),
    CloseThem,
    Picture(Option<Picture>, Option<Win>),
    /// Asks for an icon file.
    PictureFile,
    GroupHiding(Option<Hiding>),
    GroupTheme(Option<BarTheme>),
    GridPanes,
    PaneShare(u32),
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

pub(super) struct Popup {
    at: (i32, i32),
    flags: u32,
}

impl Popup {
    fn new(at: (i32, i32), direction: text::Direction, side: Option<Side>) -> Self {
        let flags = match (direction, side) {
            (text::Direction::Ltr, _) => 0,
            // A left-hand strip opens into the group, even in an RTL interface.
            (text::Direction::Rtl, Some(Side::Left)) => TPM_LAYOUTRTL,
            (text::Direction::Rtl, _) => TPM_LAYOUTRTL | TPM_RIGHTALIGN,
        };
        Self { at, flags }
    }
}

fn menu_label(label: &str, direction: text::Direction) -> std::borrow::Cow<'_, str> {
    if direction == text::Direction::Rtl
        && let Some((title, keys)) = label.split_once('\t')
    {
        return format!("{title}\t{}", bidi::technical_in(direction, keys)).into();
    }
    label.into()
}

#[test]
fn popup_direction_keeps_physical_sides_and_shortcuts() {
    use text::Direction::*;
    let popup = |dir, side| Popup::new((-170, 23), dir, side).flags;
    assert_eq!(popup(Ltr, None), 0);
    assert_eq!(popup(Rtl, Some(Side::Left)), TPM_LAYOUTRTL);
    assert_eq!(popup(Rtl, Some(Side::Right)), TPM_LAYOUTRTL | TPM_RIGHTALIGN);
    assert_eq!(menu_label("فتح\tCtrl+1", Rtl), "فتح\t\u{200f}\u{202a}Ctrl+1\u{202c}\u{200f}");
    assert_eq!(menu_label("Open\tCtrl+1", Ltr), "Open\tCtrl+1");
    assert_eq!(menu_label("فتح", Rtl), "فتح");
}

pub(super) fn image(item: &Item, size: i32) -> Option<icon::Icon> {
    match item {
        Item::Option(Choice::Picture(Some(Picture::TabSpace), _), ..) => icon::Icon::logo(size),
        Item::Option(Choice::Picture(_, Some(w)), ..) => icon::Icon::of(*w),
        _ => None,
    }
}
pub(super) fn glyph(item: &Item) -> Option<&'static str> {
    Some(match item {
        Item::Sub(_, items) if matches!(items.first(), Some(Item::Option(Choice::Picture(..), ..))) => "\u{e91b}",
        Item::Option(Choice::Picture(Some(Picture::Emblem(e)), _), ..) => e.glyph(),
        Item::Option(Choice::PictureFile, ..) => "\u{e8e5}",
        Item::Do(Choice::Run(call), _) => match call.id {
            Id::Preferences => "\u{e713}",
            Id::Palette => "\u{e721}",
            Id::MissionControl => "\u{e80a}",
            Id::Switcher => "\u{e7c4}",
            Id::Navigator => "\u{e8b2}",
            Id::ShowAllWindows => "\u{e7f4}",
            Id::Workspaces => "\u{e8b7}",
            Id::Reform => "\u{e7a7}",
            Id::Quit => "\u{e7e8}",
            Id::MaximizeGroup => "\u{e922}",
            Id::RenameTab | Id::RenameGroup => "\u{e70f}",
            Id::SplitAcross | Id::SplitDown | Id::RotatePanes => "\u{e89f}",
            Id::SwapPanes => "\u{e8ab}",
            Id::DetachTab => "\u{e8a7}",
            Id::StackTabs => "\u{e8f4}",
            Id::RenameStack => "\u{e70f}",
            Id::CloseStack => "\u{e8bb}",
            Id::Unstack => "\u{e711}",
            Id::PinTab => "\u{e718}",
            Id::NewGroup | Id::AddWindows => "\u{e710}",
            Id::CloseTab | Id::CloseChosen => "\u{e8bb}",
            Id::Dissolve | Id::DissolveAll => "\u{e711}",
            Id::SortTabs => "\u{e8fd}",
            _ => return None,
        },
        Item::Sub(_, items) if matches!(items.first(), Some(Item::Option(Choice::Tint(..), ..))) => "\u{e790}",
        Item::Option(Choice::Run(call), ..) if call.id == Id::PauseRules => "\u{e769}",
        Item::Do(Choice::ForgetWaiting, _) => "\u{e71a}",
        Item::Do(Choice::CloseThem, _) => "\u{e8bb}",
        Item::Do(Choice::Nothing, _) => "\u{e72b}",
        Item::Do(Choice::GridPanes, _) => "\u{e80a}",
        Item::Sub(_, items) if matches!(items.first(), Some(Item::Option(Choice::GroupTheme(..), ..))) => "\u{e790}",
        Item::Option(Choice::PickTint(..), _, false) => "\u{e790}",
        Item::Option(Choice::Tint(_, Some(_)), _, false) => "",
        _ => return None,
    })
}
#[test]
fn confirmation_icons_distinguish_close_from_cancel_without_matching_labels() {
    let close = glyph(&Item::Do(Choice::CloseThem, String::new()));
    let cancel = glyph(&Item::Do(Choice::Nothing, String::new()));
    assert!(close.is_some() && cancel.is_some());
    assert_ne!(close, cancel);
    assert_eq!(glyph(&Item::Say(String::new())), None);
}

/// Keep native menu layout, keyboard navigation and check marks. Windows borrows the bitmaps.
struct MenuArt {
    surface: Option<menu_surface::Surface>,
    canvas: Option<Canvas>,
    bitmaps: Vec<gfx::MenuBitmap>,
    theme: Theme,
}

impl MenuArt {
    fn attach(&mut self, menu: HMENU, position: usize, item: &Item) {
        use windows_sys::Win32::Graphics::Gdi::{COLOR_MENUTEXT, GetSysColor};
        use windows_sys::Win32::UI::WindowsAndMessaging::{MENUITEMINFOW, MIIM_BITMAP, SetMenuItemInfoW};
        let Some(c) = self.canvas.as_mut() else { return };
        let image = image(item, c.w);
        let bitmap = if let Some(image) = image {
            c.menu_icon(&image)
        } else {
            let Some(glyph) = glyph(item) else {
                return;
            };
            let r = Rect { l: 0, t: 0, r: c.w, b: c.h };
            c.fill(r, 0, 0, 0);
            let color = if let Item::Option(Choice::Tint(_, Some(t)), ..) = item {
                let d = c.w / 6;
                c.fill(Rect { l: d, t: d, r: c.w - d, b: c.h - d }, c.w / 2 - d, c.h / 2 - d, 0xffffff);
                t.rgb(self.theme.is_dark())
            } else {
                c.text(glyph, r, Face::Symbol, Align::Center, 0xffffff);
                // SAFETY: valid system color index.
                gfx::bgr(unsafe { GetSysColor(COLOR_MENUTEXT) })
            };
            c.menu_bitmap(color)
        };
        let Some(bitmap) = bitmap else { return };
        let info = MENUITEMINFOW {
            cbSize: mem::size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_BITMAP,
            hbmpItem: bitmap.0,
            ..Default::default()
        };
        self.bitmaps.push(bitmap);
        // SAFETY: this item was just appended and the bitmap lives until after DestroyMenu.
        unsafe { SetMenuItemInfoW(menu, position as u32, 1, &info) };
    }
}

/// Fills a menu; `choices` receives the choices in the order of their identifiers (1, 2, 3…).
fn build(items: &[Item], choices: &mut Vec<Choice>, direction: text::Direction, art: &mut MenuArt) -> HMENU {
    // SAFETY: call without arguments.
    let m = unsafe { CreatePopupMenu() };
    if let Some(s) = &art.surface {
        s.background(m);
    }
    let height = art.surface.as_ref().map_or(0, |s| s.row_height(items));
    for (position, i) in items.iter().enumerate() {
        let (flags, id, text) = match i {
            Item::Line => (if art.surface.is_some() { MF_GRAYED } else { MF_SEPARATOR }, 0, ""),
            Item::Say(text) => (MF_STRING | MF_GRAYED, 0, text.as_str()),
            Item::Off(text) => (MF_STRING | MF_GRAYED, 0, *text),
            Item::Sub(text, inner) => (MF_POPUP, build(inner, choices, direction, art) as usize, text.as_str()),
            Item::Do(c, text) => {
                choices.push(c.clone());
                (MF_STRING, choices.len(), text.as_str())
            }
            Item::Option(c, text, on) => {
                choices.push(c.clone());
                (if *on { MF_CHECKED } else { MF_STRING }, choices.len(), text.as_str())
            }
        };
        let label = menu_label(text, direction);
        // SAFETY: the text lives during the call; a submenu is destroyed with its parent.
        unsafe { AppendMenuW(m, flags, id, wide(&label).as_ptr()) };
        if let Some(s) = &mut art.surface {
            s.attach(m, position, i, &label, height);
        } else {
            art.attach(m, position, i);
        }
    }
    m
}

/// Opens a menu and waits for the choice. The controller must not be borrowed meanwhile.
pub(super) fn open(
    items: &[Item],
    Popup { at: (x, y), flags }: Popup,
    control: Win,
    theme: Theme,
    menu: Menu,
    animations: bool,
) -> Option<Choice> {
    let mut choices = Vec::new();
    let monitor = Monitor::at_point(x, y);
    let dpi = monitor.dpi;
    let size = scale(16, dpi);
    // Every popup uses the shared surface. The color dialog bypasses open().
    let surface = menu_surface::Surface::new(theme, dpi, (menu == Menu::Tray).then_some(monitor.work.h()));
    let mut art = MenuArt { surface, canvas: Canvas::try_new(size, size, dpi * 13 / 10), bitmaps: Vec::new(), theme };
    let m = build(items, &mut choices, text::Direction::current(), &mut art);
    control.activate();
    use windows_sys::Win32::UI::WindowsAndMessaging::{TPM_NOANIMATION, TPM_VERNEGANIMATION, TPM_VERPOSANIMATION};
    let effect = if art.surface.is_none() {
        TPM_NONOTIFY
    } else if animations && overview::windows_animates() {
        if menu == Menu::Tray && y > monitor.work.t + monitor.work.h() / 2 {
            TPM_VERNEGANIMATION
        } else {
            TPM_VERPOSANIMATION
        }
    } else {
        TPM_NOANIMATION
    };
    menu_surface::install(art.surface.take());
    // SAFETY: menu created just above, destroyed here only once.
    let id = unsafe {
        let r = TrackPopupMenu(m, TPM_RETURNCMD | effect | flags, x, y, 0, control.hwnd(), ptr::null());
        DestroyMenu(m);
        r as usize
    };
    menu_surface::install(None);
    drop(art);
    match (id > 0).then(|| choices.swap_remove(id - 1))? {
        Choice::PickTint(target, now) => {
            let initial = now.map_or(theme.accent, |t| t.rgb(theme.is_dark()));
            pick_color(control, initial).map(|t| Choice::Tint(target, Some(t)))
        }
        choice => Some(choice),
    }
}

impl App {
    pub(super) fn menu_items(&self, menu: Menu) -> Vec<Item> {
        match menu {
            Menu::Tray => tray_items(
                &self.settings,
                TrayContext {
                    rules_paused: self.auto.rules.iter().any(|r| r.on).then_some(self.auto.paused),
                    waiting: self.waiting.iter().any(|a| !a.missing().is_empty()),
                    dissolved: !self.dissolved.is_empty(),
                    groups: !self.groups.is_empty(),
                    local_spaces: self.local.is_some(),
                },
            ),
            Menu::Swatch(..) => Vec::new(),
            Menu::Tab(gid, w) | Menu::TabKeys(gid, w) | Menu::Mission(gid, w) => {
                self.index(gid).map_or_else(Vec::new, |g| self.tab_items(g, w))
            }
            Menu::Stack(gid, id) => self.index(gid).map_or_else(Vec::new, |g| self.stack_items(g, id)),
            Menu::Plus(gid) => self.index(gid).map_or_else(Vec::new, |g| self.plus_items(g)),
            Menu::Confirm => self.confirm_items(),
            Menu::Group(gid) => self.index(gid).map_or_else(Vec::new, |g| self.group_items(g)),
            Menu::Tabs(gid) => self.index(gid).map_or_else(Vec::new, |g| self.list_items(g)),
        }
    }

    /// Where a menu opens: at the pointer, or beside the button that lists the tabs, or beside a tab.
    pub(super) fn menu_place(&self, menu: Menu) -> Popup {
        let direction = text::Direction::current();
        let beside_bar = || {
            let (gid, w) = match menu {
                Menu::Tabs(gid) | Menu::Group(gid) => (gid, None),
                Menu::TabKeys(gid, w) => (gid, Some(w)),
                _ => return None,
            };
            let gr = &self.groups[self.index(gid)?];
            let (bar, (strip, _), l) = (gr.bar.rect()?, gr.strip(), gr.layout());
            let tab = w.and_then(|w| gr.tabs.position(w)).and_then(|i| l.tab(i));
            let button = l.menu.filter(|_| matches!(menu, Menu::Group(_)));
            let r = tab.or(button).or(l.more).or(l.tabs.first().map(|t| t.1)).unwrap_or(strip);
            let at = match gr.stance.side {
                Side::Top => (bar.l + direction.start(r), bar.t + strip.b),
                Side::Bottom => (bar.l + direction.start(r), bar.t + strip.t),
                Side::Left => (bar.l + strip.r, bar.t + r.t),
                Side::Right => (bar.l + strip.l, bar.t + r.t),
            };
            Some(Popup::new(at, direction, Some(gr.stance.side)))
        };
        beside_bar().unwrap_or_else(|| Popup::new(win::cursor(), direction, None))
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
            let source = match &v {
                Some(Picture::Active) => Some(self.groups[g].tabs.active()),
                Some(Picture::Application(p)) => self.tab_of(g, p),
                _ => None,
            };
            Item::Option(Choice::Picture(v, source), text, on)
        };
        let mut pictures = vec![
            picture(None, tr!("look.icon.none").into()),
            picture(Some(Picture::Active), tr!("look.icon.active").into()),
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
        pictures.push(Item::Option(Choice::PictureFile, tr!("look.icon.file").into(), file));
        let same = tr!("look.same");
        let theme = |name: &str, p| Item::Option(Choice::GroupTheme(p), escaped(name), look.palette == p);
        let mut themes = vec![theme(same, None), Item::Line];
        themes.extend(self.settings.themes().map(|(name, p)| theme(name, Some(p))));
        if let Some(p) = look.palette
            && !self.settings.themes().any(|(_, v)| v == p)
        {
            themes.push(theme(tr!("themes.custom"), Some(p)));
        }
        vec![
            sub(tr!("themes.title"), themes),
            sub(tr!("look.color"), tints(look.tint, TintTarget::Group)),
            sub(tr!("look.icon"), pictures),
            sub(
                tr!("look.side"),
                vec![
                    side(None, same),
                    Item::Line,
                    side(Some(Side::Top), tr!("look.side.top")),
                    side(Some(Side::Bottom), tr!("look.side.bottom")),
                    side(Some(Side::Left), tr!("look.side.left")),
                    side(Some(Side::Right), tr!("look.side.right")),
                ],
            ),
            sub(
                tr!("look.size"),
                vec![
                    size(None, same),
                    Item::Line,
                    size(Some(BarSize::Normal), tr!("look.size.normal")),
                    size(Some(BarSize::Compact), tr!("look.size.compact")),
                    size(Some(BarSize::Icons), tr!("look.size.icons")),
                ],
            ),
            sub(
                tr!("look.hide"),
                vec![
                    hide(None, same),
                    Item::Line,
                    hide(Some(Hiding::Never), tr!("look.hide.never")),
                    hide(Some(Hiding::Always), tr!("look.hide.always")),
                ],
            ),
            Item::Option(
                Choice::Run(Id::TaskbarGroup.into()),
                tr!("menu.one-taskbar-button").into(),
                self.has_one_button(g),
            ),
        ]
    }

    /// Short on purpose: what a newcomer looks for first. The menu of a tab has everything.
    fn group_items(&self, g: usize) -> Vec<Item> {
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let gr = &self.groups[g];
        let n = self.chosen(gr.tabs.active()).len();
        let mut items = vec![
            run(Id::AddWindows, tr!("menu.group.add-windows")),
            run(Id::DetachTab, &ui_trn!("menu.tab.detach", n)),
            Item::Line,
            run(Id::RenameGroup, if gr.name.is_empty() { tr!("menu.group.name") } else { tr!("menu.group.rename") }),
            Item::Do(with_word(Id::SortTabs, "application"), tr!("menu.group.sort-application").into()),
            run(Id::MaximizeGroup, Id::MaximizeGroup.get().title()),
            Item::Line,
            run(Id::Dissolve, tr!("menu.group.dissolve")),
        ];
        if self.groups.len() > 1 {
            items.push(run(Id::DissolveAll, Id::DissolveAll.get().title()));
        }
        items.extend([Item::Line, Item::Say(tr!("menu.group.more").into())]);
        items
    }

    fn plus_items(&self, g: usize) -> Vec<Item> {
        let mut items =
            vec![Item::Do(Choice::Run(Id::AddWindows.into()), tr!("menu.add-open-windows").into()), Item::Line];
        items.push(Item::Say(tr!("menu.open-new-window-of").into()));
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
            items.push(sub(tr!("menu.workspace-applications"), others.into_iter().map(open).collect()));
        }
        items.push(Item::Do(Choice::OpenOther, tr!("menu.a-program").into()));
        items
    }

    fn confirm_items(&self) -> Vec<Item> {
        let n = self.to_close.len();
        vec![
            Item::Say(ui_trn!("close.question", n)),
            Item::Line,
            Item::Do(Choice::CloseThem, ui_trn!("close.many", n)),
            Item::Do(Choice::Nothing, tr!("common.cancel").into()),
        ]
    }

    /// What can be done to a tab, or to all the chosen ones if it is one of them, then to its group.
    fn tab_items(&self, g: usize, w: Win) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let (gr, m) = (&self.groups[g], self.reg.get(w));
        let app = m.map_or(tr!("menu.this-application"), |m| stem(&m.exe));
        let wins = self.chosen(w);
        let n = wins.len();
        let others = |id: Id| self.other_groups(g, id);
        let mut moves = others(Id::TabsToGroup);
        if !moves.is_empty() {
            moves.push(Item::Line);
        }
        if n > 1 && n < gr.tabs.len() {
            moves.push(run(Id::SplitTabs, tr!("menu.move.new-group")));
        }
        moves.push(act(Choice::NewWith, tr!("menu.move.new-group-with")));
        moves.push(sub(tr!("menu.move.space"), self.space_items(g, Id::TabsToSpace, Id::TabsToNewSpace)));

        let mut items = Vec::new();
        if n == 1 {
            items.push(run(Id::RenameTab, tr!("menu.tab.name")));
            if m.is_some_and(|m| !m.name.is_empty()) {
                items.push(act(Choice::OwnTitle, tr!("menu.tab.own-title")));
            }
        }
        let pinned = wins.iter().all(|&w| gr.tabs.is_pinned(w));
        items.push(run(Id::PinTab, &if pinned { ui_trn!("menu.tab.unpin", n) } else { ui_trn!("menu.tab.pin", n) }));
        let mut colors = tints(m.and_then(|m| m.tint), TintTarget::Tabs);
        if n == 1 {
            let tint = m.and_then(|m| self.settings.app_tint(&m.exe));
            colors.extend([
                Item::Line,
                sub(&ui_tr!("menu.tabs-of", application = escaped(app)), tints(tint, TintTarget::Application)),
            ]);
        }
        let panes = self.pane_items(g, w, n);
        if !panes.is_empty() {
            items.push(sub(tr!("menu.split"), panes));
        }
        if !pinned {
            items.push(sub(tr!("menu.stack"), self.stacking_items(g, w, &wins)));
        }
        items.extend([
            sub(tr!("look.color"), colors),
            sub(&ui_trn!("menu.tab.move-to", n), moves),
            run(Id::DetachTab, &ui_trn!("menu.tab.detach", n)),
            run(if n == 1 { Id::CloseTab } else { Id::CloseChosen }, &ui_trn!("menu.tab.close", n)),
        ]);
        if n == 1 {
            let upright = gr.stance.side.vertical();
            let (left, right) = gr.stance.side.visual_pair(text::Direction::current(), Which::Before, Which::After);
            let many = [
                (Which::Others, tr!("menu.close.others").to_owned()),
                (right, if upright { tr!("menu.close.below") } else { tr!("menu.close.right") }.into()),
                (left, if upright { tr!("menu.close.above") } else { tr!("menu.close.left") }.into()),
                (Which::Application, ui_tr!("menu.tabs-of", application = escaped(app))),
            ];
            let close = many.into_iter().filter_map(|(which, text)| {
                let n = self.meant(which, w).len();
                let choice =
                    if which == Which::Others { Choice::Run(Id::CloseOthers.into()) } else { Choice::CloseTabs(which) };
                (n > 0).then(|| Item::Do(choice, format!("{text} ({})", bidi::technical(&n.to_string()))))
            });
            let close: Vec<Item> = close.collect();
            if !close.is_empty() {
                items.push(sub(tr!("menu.close-several"), close));
            }
        }
        items.extend([
            Item::Line,
            run(Id::MaximizeGroup, Id::MaximizeGroup.get().title()),
            run(Id::RenameGroup, if gr.name.is_empty() { tr!("menu.group.name") } else { tr!("menu.group.rename") }),
            run(Id::AddWindows, tr!("menu.group.add-windows")),
            sub(tr!("menu.group.open-in"), self.opening_items(g)),
            sub(tr!("menu.group.look"), self.look_items(g)),
            sub(
                tr!("menu.group.sort"),
                match Id::SortTabs.get().takes {
                    Takes::Word(all) => {
                        all.iter().map(|w| Item::Do(with_word(Id::SortTabs, w.0), text::text(w.1).to_owned())).collect()
                    }
                    _ => Vec::new(),
                },
            ),
            Item::Option(Choice::Run(Id::OnTop.into()), tr!("menu.group.on-top").into(), gr.look.on_top),
        ]);
        let mergeable = others(Id::MergeGroup);
        if !mergeable.is_empty() {
            items.push(sub(tr!("menu.group.merge"), mergeable));
        }
        items.extend([
            sub(tr!("menu.group.to-space"), self.space_items(g, Id::GroupToSpace, Id::GroupToNewSpace)),
            run(Id::Dissolve, tr!("menu.group.dissolve")),
            Item::Line,
            act(Choice::Exclude, &ui_tr!("menu.never-group", application = escaped(app))),
        ]);
        if let Some(why) = self.auto.why(w) {
            items.extend([Item::Line, Item::Say(escaped(why))]);
        }
        items
    }

    /// A command for each group where tabs of this one can go. Windows of two desktops cannot share a frame: only the groups
    /// shown here are on offer.
    fn other_groups(&self, g: usize, id: Id) -> Vec<Item> {
        let to = |o: usize| {
            let gr = &self.groups[o];
            let to = GroupRef { key: gr.key, name: gr.name.clone() };
            Item::Do(Choice::Run(Call::with(id, Arg::Group(to))), escaped(&self.label(o)))
        };
        (0..self.groups.len()).filter(|&o| o != g && self.same_space(o, g)).map(to).collect()
    }

    /// The stacks where these tabs can go, from the menu of one of them.
    fn stacking_items(&self, g: usize, w: Win, wins: &[Win]) -> Vec<Item> {
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let tabs = &self.groups[g].tabs;
        let mut items = vec![run(Id::StackTabs, &ui_trn!("menu.stack.new", wins.len()))];
        let all_in = |id: u32| wins.iter().all(|w| tabs.stack_of(*w).is_some_and(|s| s.id == id));
        let mut to: Vec<Item> = tabs
            .stacks()
            .iter()
            .filter(|s| !all_in(s.id))
            .map(|s| {
                Item::Do(Choice::ToStack(s.id), ui_tr!("menu.stack.into", stack = escaped(&self.stack_label(g, s))))
            })
            .collect();
        if wins.iter().any(|w| tabs.stack_of(*w).is_some()) {
            to.push(run(Id::LeaveStack, &ui_trn!("menu.stack.leave", wins.len())));
        }
        if !to.is_empty() {
            items.push(Item::Line);
            items.append(&mut to);
        }
        if !tabs.stacks().is_empty() {
            items.extend([
                Item::Line,
                run(Id::FoldStacks, Id::FoldStacks.get().title()),
                run(Id::UnfoldStacks, Id::UnfoldStacks.get().title()),
            ]);
        }
        if let Some(s) = tabs.stack_of(w) {
            let name = escaped(&self.stack_label(g, s));
            items.extend([Item::Line, sub(&ui_tr!("menu.stack.this", stack = name), self.stack_items(g, s.id))]);
        }
        items
    }

    /// What can be done to a whole stack.
    fn stack_items(&self, g: usize, id: u32) -> Vec<Item> {
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let tabs = &self.groups[g].tabs;
        let Some(s) = tabs.stack(id) else { return Vec::new() };
        let members = tabs.members(id);
        let mut moves = self.other_groups(g, Id::StackToGroup);
        if self.can_split_stack(g, members[0]) {
            if !moves.is_empty() {
                moves.push(Item::Line);
            }
            moves.push(run(Id::StackToNewGroup, tr!("menu.move.new-group")));
        }
        let mut items = vec![
            run(Id::FoldStack, if s.folded { tr!("menu.stack.unfold") } else { tr!("menu.stack.fold") }),
            run(Id::RenameStack, if s.name.is_empty() { tr!("menu.stack.name") } else { tr!("menu.stack.rename") }),
            sub(tr!("look.color"), tints(s.tint, TintTarget::Stack)),
            run(Id::SelectStack, tr!("menu.stack.select")),
        ];
        if !moves.is_empty() {
            items.push(sub(tr!("menu.stack.move"), moves));
        }
        items.extend([
            Item::Line,
            run(Id::Unstack, tr!("menu.stack.undo")),
            run(Id::CloseStack, &ui_trn!("menu.stack.close", members.len())),
        ]);
        items
    }

    /// Tabs shown together: this one with others, the chosen ones, or changes of the present layout.
    fn pane_items(&self, g: usize, w: Win, n: usize) -> Vec<Item> {
        let run = |id: Id, text: &str| Item::Do(Choice::Run(id.into()), text.to_owned());
        let gr = &self.groups[g];
        if gr.tabs.len() < 2 {
            return Vec::new();
        }
        let grid = || Item::Do(Choice::GridPanes, tr!("menu.split.grid").into());
        if n > 1 {
            let mut list = vec![
                run(Id::SplitAcross, &ui_trn!("menu.split.these-across", n)),
                run(Id::SplitDown, &ui_trn!("menu.split.these-down", n)),
            ];
            if n == 4 {
                list.push(grid());
            }
            return list;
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
        let sides = |id: Id| {
            let one =
                |e: Edge| Item::Do(with_word(id, e.word()), text::text(&format!("choice.side.{}", e.word())).into());
            Edge::ALL.map(one).to_vec()
        };
        let Some(s) = &gr.split else {
            let mut items =
                vec![run(Id::SplitAcross, tr!("menu.split.across")), run(Id::SplitDown, tr!("menu.split.down"))];
            if gr.tabs.len() >= 4 {
                items.push(grid());
            }
            if w == gr.tabs.active() {
                items.push(sub(tr!("menu.split.across-with"), others()));
            } else {
                items.insert(0, Item::Say(ui_tr!("menu.split.with", tab = escaped(&called(gr.tabs.active())))));
            }
            return items;
        };
        let mut items = Vec::new();
        if gr.shows(w) {
            items.push(run(Id::RemovePane, tr!("menu.split.hide-pane")));
        } else {
            let at = gr.tabs.position(w).map_or(1, |i| i.min(98) as u8 + 1);
            items.push(Item::Do(
                Choice::Run(Call::with(Id::AddPane, Arg::Place(at))),
                tr!("menu.split.show-too").into(),
            ));
        }
        if gr.tabs.len() >= 4 && !s.is_grid() {
            items.push(grid());
        }
        if s.len() == 2 {
            let current = s.parts().next().map(|p| p.1);
            items.push(sub(
                tr!("menu.split.ratios"),
                [(3000, "30 / 70"), (5000, "50 / 50"), (7000, "70 / 30")]
                    .map(|(p, label)| {
                        Item::Option(Choice::PaneShare(p), bidi::technical(label).into_owned(), current == Some(p))
                    })
                    .to_vec(),
            ));
        }
        let more = others();
        if !more.is_empty() && gr.shows(w) {
            items.push(sub(tr!("menu.split.show-beside"), more));
        }
        if self.candidate(g).is_some() {
            items.push(sub(tr!("menu.split.divide"), sides(Id::SplitPane)));
        }
        items.extend([
            Item::Line,
            run(Id::SwapPanes, tr!("menu.split.swap")),
            sub(tr!("menu.split.move"), sides(Id::MovePane)),
            run(Id::EqualPanes, tr!("menu.split.equal")),
            run(Id::RotatePanes, if s.axis() == Axis::Row { tr!("menu.split.down") } else { tr!("menu.split.across") }),
            Item::Option(Choice::Run(Id::ExpandPane.into()), tr!("menu.split.expand").into(), s.is_expanded()),
            Item::Line,
            run(Id::CloseSplit, tr!("menu.split.close")),
        ]);
        items
    }

    fn space_items(&self, g: usize, known: Id, new: Id) -> Vec<Item> {
        if !self.spaces_ok {
            let retry = Item::Do(Choice::RetrySpaces, tr!("common.try-again").into());
            return vec![Item::Off(tr!("menu.no-answer")), retry];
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
        items.push(Item::Do(Choice::Run(new.into()), tr!("menu.move.new-space").into()));
        items
    }

    fn list_items(&self, g: usize) -> Vec<Item> {
        let gr = &self.groups[g];
        let title = |w: Win| self.reg.get(w).map_or_else(String::new, |m| escaped(&shortened(m.called())));
        let mut items: Vec<Item> = Vec::new();
        let mut last = None;
        for (i, &w) in gr.tabs.items().iter().enumerate() {
            let stack = gr.tabs.stack_of(w);
            let id = stack.map(|s| s.id);
            if i > 0 && (i == gr.tabs.pinned() || id != last) {
                items.push(Item::Line);
            }
            if id != last {
                items.extend(stack.map(|s| Item::Say(escaped(&self.stack_label(g, s)))));
            }
            items.push(Item::Option(Choice::Select(w), title(w), w == gr.tabs.active()));
            last = id;
        }
        items
    }

    /// What the user chose, or nothing. A choice may need one more question.
    pub(super) fn on_choice(&mut self, menu: Menu, choice: Option<Choice>) -> Option<Menu> {
        if matches!(menu, Menu::Swatch(..)) {
            if let Some(request) = self.manager.as_mut().and_then(|m| m.color_request.take())
                && let Some(Choice::Tint(TintTarget::Application, t)) = choice
            {
                match request {
                    manager::ColorRequest::App(app) => self.set(|s| s.set_app_tint(&app, t)),
                    manager::ColorRequest::Preview(index) => {
                        if let Some(m) = &mut self.manager {
                            m.demo.tints[index] = t;
                        }
                        self.refresh_manager();
                    }
                    manager::ColorRequest::Theme(index) => {
                        if let Some(manager) = &mut self.manager
                            && let pages::Page::ThemeEditor(draft) = &mut manager.page
                            && let Some(Tint::Custom(rgb)) = t
                            && let Some(field) = draft.palette.0.get_mut(index)
                        {
                            *field = rgb;
                            self.refresh_manager();
                        }
                    }
                }
            }
            return None;
        }
        let next = self.chosen_in_menu(menu, choice);
        if self.overview.is_some() && next.is_none() {
            self.menu_closed_over_overview();
        }
        next
    }

    fn chosen_in_menu(&mut self, menu: Menu, choice: Option<Choice>) -> Option<Menu> {
        let tab = match menu {
            Menu::Tab(gid, w) | Menu::TabKeys(gid, w) | Menu::Mission(gid, w) => self.index(gid).map(|g| (g, gid, w)),
            Menu::Stack(gid, id) => self.index(gid).and_then(|g| {
                let w = self.groups[g].tabs.members(id).first();
                w.map(|&w| (g, gid, w))
            }),
            Menu::Tabs(gid) | Menu::Plus(gid) | Menu::Group(gid) => {
                self.index(gid).map(|g| (g, gid, self.groups[g].tabs.active()))
            }
            Menu::Tray | Menu::Confirm | Menu::Swatch(..) => None,
        };
        let ctx = tab.map(|(_, _, w)| self.context_of(w)).unwrap_or_default();
        let chosen = tab.map(|(_, _, w)| self.chosen(w)).unwrap_or_default();
        if choice.is_some() {
            self.unselect();
        }
        if let Some(c) = &choice
            && self.apply_setting(c.clone())
        {
            return None;
        }
        match (choice, tab) {
            (Some(Choice::Run(call)), _) => {
                // What the notification area offers is about the group in front, as with the keyboard.
                let ctx = if tab.is_some() { ctx } else { self.context() };
                let ran = self.run(&call, &ctx, Source::Menu);
                self.name_new_stack(call.id, &ctx, &ran);
                return self.after(ran);
            }
            (Some(Choice::GridPanes), Some((g, ..))) => {
                if let Err(why) = self.grid_panes(g, &chosen) {
                    self.notify(&why);
                }
            }
            (Some(Choice::PaneShare(p)), Some((g, ..))) => {
                if let Err(why) = self.preset_panes(g, p) {
                    self.notify(&why);
                }
            }
            (Some(Choice::OpenOther), Some((_, gid, _))) => self.choose_program(gid),
            (Some(Choice::ForgetWaiting), _) => {
                self.waiting.clear();
                self.save_session();
            }
            (Some(Choice::Select(w)), Some((g, ..))) => {
                if self.groups[g].tabs.position(w).is_some() {
                    self.select(g, w);
                }
            }
            (Some(Choice::OwnTitle), Some((_, _, w))) => self.name_tab(w, ""),
            (Some(Choice::Tint(TintTarget::Tabs, t)), Some(_)) => self.tint_tabs(&chosen, t),
            (Some(Choice::Tint(TintTarget::Stack, t)), Some((g, _, w))) => {
                if let Some(id) = self.groups[g].tabs.stack_of(w).map(|s| s.id) {
                    self.tint_stack(g, id, t);
                }
            }
            (Some(Choice::ToStack(id)), Some((g, ..))) => self.change_stacks(g, |tabs| _ = tabs.put_in(&chosen, id)),
            (Some(Choice::Tint(TintTarget::Group, t)), Some((g, ..))) => self.change_look(g, |l| l.tint = t),
            (Some(Choice::Tint(TintTarget::Application, t)), Some((_, _, w))) => {
                if let Some(exe) = self.reg.get(w).map(|m| m.exe.clone()) {
                    self.set(|s| s.set_app_tint(&exe, t));
                }
            }
            (Some(Choice::Picture(p, _)), Some((g, ..))) => self.change_look(g, |l| l.picture = p),
            (Some(Choice::PictureFile), Some((g, ..))) => self.set_picture(g, "file"),
            (Some(Choice::GroupTheme(p)), Some((g, ..))) => self.change_look(g, |l| l.palette = p),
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

    /// Shared by the tray and the settings window.
    pub(super) fn apply_setting(&mut self, choice: Choice) -> bool {
        match choice {
            Choice::Animations(on) => self.set(|s| s.animations = on),
            Choice::Screen(w) => self.set(|s| s.screen = w),
            Choice::Ends(e) => self.set(|s| s.ends = e),
            Choice::Follow(on) => self.set(|s| s.follow = on),
            Choice::ToSpaces(on) => self.set(|s| s.to_spaces = on),
            Choice::Startup(on) => {
                self.start_with_windows(on);
                self.refresh_manager();
            }
            Choice::Bar(b) => self.set(|s| s.bar = b),
            Choice::Side(v) => self.set(|s| s.side = v),
            Choice::Hiding(v) => self.set(|s| s.hiding = v),
            Choice::CloseButton(v) => self.set(|s| s.close_button = v),
            Choice::Regroup(r) => self.set(|s| s.regroup = r),
            Choice::Hotkeys(on) => self.set(|s| s.hotkeys = on),
            Choice::Include(e) => self.set(|s| s.include(&e)),
            Choice::Previews(on) => self.set(|s| s.previews = on),

            _ => return false,
        }
        true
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
        if self.settings.own_sizes != before.own_sizes {
            self.sizes_changed();
        }
        if (self.settings.one_shadow, self.settings.own_sizes) != (before.one_shadow, before.own_sizes) {
            self.shadows_changed();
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
        if self.settings.language != before.language {
            self.change_language();
        }
        self.theme = Theme::current(self.settings.theme);
        for g in 0..self.groups.len() {
            self.restance(g);
            self.render(g);
        }
        self.refresh_manager();
    }

    /// Turned on or off by the user only.
    pub(super) fn start_with_windows(&mut self, on: bool) {
        match startup::set(on) {
            Ok(()) => self.diary.note(if on { "starts with Windows" } else { "no longer starts with Windows" }),
            Err(e) => {
                self.diary.note(&format!("start with Windows not changed: {e}"));
                self.notify(tr!("menu.startup-refused"));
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
        fill(&mut d.szTip, &here.map_or_else(|| "TabSpace".to_owned(), |h| ui_tr!("menu.tray-tip", hint = h)));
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

/// Only commands that are useful without opening settings belong in the tray.
#[derive(Default)]
struct TrayContext {
    rules_paused: Option<bool>,
    waiting: bool,
    dissolved: bool,
    groups: bool,
    local_spaces: bool,
}

fn tray_items(s: &Settings, context: TrayContext) -> Vec<Item> {
    // The column of the shortcuts says what really works.
    let with_keys = |id: Id, text: &str| {
        let keys = (s.hotkeys && s.shortcut(id).is_some()).then(|| s.keys(id));
        Item::Do(Choice::Run(id.into()), keys.map_or_else(|| text.to_owned(), |k| format!("{text}\t{k}")))
    };
    let mut items = vec![
        with_keys(Id::Preferences, tr!("category.settings")),
        Item::Line,
        with_keys(Id::Palette, Id::Palette.get().title()),
        with_keys(Id::NewGroup, tr!("menu.new-group")),
        with_keys(Id::MissionControl, tr!("menu.mission-control")),
        with_keys(Id::Switcher, tr!("menu.switcher")),
        with_keys(Id::Navigator, tr!("menu.spaces")),
        with_keys(Id::Workspaces, tr!("menu.workspaces")),
        Item::Line,
    ];
    let before = items.len();
    if context.groups {
        items.push(with_keys(Id::DissolveAll, Id::DissolveAll.get().title()));
    }
    if context.dissolved {
        items.push(with_keys(Id::Reform, tr!("menu.restore-dissolved")));
    }
    if let Some(paused) = context.rules_paused {
        items.push(Item::Option(Choice::Run(Id::PauseRules.into()), tr!("menu.pause-rules").into(), paused));
    }
    if context.local_spaces {
        items.push(with_keys(Id::ShowAllWindows, tr!("menu.show-every-window")));
    }
    if context.waiting {
        items.push(Item::Do(Choice::ForgetWaiting, tr!("menu.stop-waiting").into()));
    }
    if items.len() > before {
        items.push(Item::Line);
    }
    items.push(with_keys(Id::Quit, tr!("menu.quit")));
    items
}

#[test]
fn tray_keeps_eight_commands_and_only_relevant_actions() {
    let settings = Settings::default();
    for mask in 0u8..64 {
        let context = TrayContext {
            dissolved: mask & 1 != 0,
            groups: mask & 32 != 0,
            rules_paused: (mask & 2 != 0).then_some(mask & 16 != 0),
            local_spaces: mask & 4 != 0,
            waiting: mask & 8 != 0,
        };
        let items = tray_items(&settings, context);
        let mut expected = [
            Id::Preferences,
            Id::Palette,
            Id::NewGroup,
            Id::MissionControl,
            Id::Switcher,
            Id::Navigator,
            Id::Workspaces,
        ]
        .map(|id| Choice::Run(id.into()))
        .to_vec();
        for (bit, choice) in [
            (32, Choice::Run(Id::DissolveAll.into())),
            (1, Choice::Run(Id::Reform.into())),
            (2, Choice::Run(Id::PauseRules.into())),
            (4, Choice::Run(Id::ShowAllWindows.into())),
            (8, Choice::ForgetWaiting),
        ] {
            if mask & bit != 0 {
                expected.push(choice);
            }
        }
        expected.push(Choice::Run(Id::Quit.into()));
        let actual: Vec<_> = items
            .iter()
            .filter_map(|item| match item {
                Item::Line => None,
                Item::Do(c, _) => Some(c.clone()),
                Item::Option(c, _, on) => {
                    assert_eq!(*on, mask & 16 != 0);
                    assert_eq!(*c, Choice::Run(Id::PauseRules.into()));
                    Some(c.clone())
                }
                _ => panic!("unexpected tray item"),
            })
            .collect();
        assert_eq!(actual, expected);
        assert!(items.split(|item| *item == Item::Line).all(|section| !section.is_empty()));
    }
}

/// A command and the word it takes.
fn with_word(id: Id, word: &str) -> Choice {
    Choice::Run(Call::with(id, Arg::Word(word.to_owned())))
}

fn tints(now: Option<Tint>, target: TintTarget) -> Vec<Item> {
    let choice = |t| Choice::Tint(target, t);
    let mut items = vec![Item::Option(choice(None), tr!("look.color.none").into(), now.is_none()), Item::Line];
    let Takes::Word(colors) = Id::ColorTab.get().takes else { unreachable!() };
    for &(word, key) in colors.iter().skip(1) {
        let t = Tint::parse(word).expect("color command preset");
        items.push(Item::Option(choice(Some(t)), text::text(key).into(), now == Some(t)));
    }
    let mut label = format!("{}…", tr!("look.color"));
    let custom = now.filter(|t| matches!(t, Tint::Custom(_)));
    if let Some(t) = custom {
        label.push_str(&format!("\t{}", t.word()));
    }
    items.push(Item::Line);
    items.push(Item::Option(Choice::PickTint(target, now), label, custom.is_some()));
    items
}

pub(super) fn pick_color(control: Win, initial: u32) -> Option<Tint> {
    use windows_sys::Win32::UI::Controls::Dialogs::{CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW};
    thread_local! {
        static CUSTOM: std::cell::Cell<[u32;16]> = const { std::cell::Cell::new([0xffffff;16]) };
    }
    let mut colors = CUSTOM.get();
    let mut dialog = CHOOSECOLORW {
        lStructSize: mem::size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: control.hwnd(),
        rgbResult: gfx::bgr(initial),
        lpCustColors: colors.as_mut_ptr(),
        Flags: CC_FULLOPEN | CC_RGBINIT,
        ..Default::default()
    };
    // SAFETY: the owner and all sixteen custom colors live throughout this modal call.
    let ok = unsafe { ChooseColorW(&mut dialog) };
    CUSTOM.set(colors);
    (ok != 0).then(|| Tint::Custom(gfx::bgr(dialog.rgbResult)))
}

fn capital(word: &str) -> String {
    let mut c = word.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// In a menu, `&` underlines the next letter, and a tab starts the column of the shortcuts.
fn escaped(text: &str) -> String {
    bidi::name(text).replace('&', "&&").replace('\t', " ")
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= 70 { text.to_owned() } else { text.chars().take(69).chain(['\u{2026}']).collect() }
}

/// Copies a text into a fixed buffer, cut if needed and always zero-terminated.
fn fill(to: &mut [u16], text: &str) {
    bidi::copy_label(to, text, text::Direction::current());
}
