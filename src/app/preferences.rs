//! Settings pages and search share the same destinations.

#![forbid(unsafe_code)]

use super::*;
use crate::model::{
    search,
    settings::{CloseButton, Screen, exe_name},
    tabs::Ends,
};
use crate::platform::startup::{self, Startup};
use manager::{Extra, Look, Sheet};
use pages::{Act, Page};
use widgets::{Sample, Widget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Search,
    General,
    Appearance,
    Themes,
    Colors,
    Grouping,
    Exclusions,
    Advanced,
    About,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    Option(Choice),
    Theme(ThemeChoice),
    Column(i32),
    Pick(String),
    Clear(String),
    Exclude(String),
    Recent(bool),
    Forget,
    GroupClose(bool),
    NewSize(bool),
    NewOrder(bool),
    OneShadow(bool),
    FolderDrops(bool),
    OwnSizes(bool),
    DissolveAll,
    Tour,
    NativeSnap(bool),
    DemoColor,
    ResetDemo,
    Palette(Option<BarTheme>),
    ResetAppearance,
}
fn option(choice: Choice) -> Act {
    Act::Preference(Change::Option(choice))
}

struct Destination {
    page: Page,
    icon: &'static str,
    label: &'static str,
    terms: Vec<&'static str>,
}

fn destinations() -> Vec<Destination> {
    use Page::Preferences as P;
    use Section::*;
    let link = |page, icon, label, terms| Destination { page, icon, label, terms };
    vec![
        link(P(Search), "\u{e721}", tr!("preferences.search"), vec![]),
        link(
            P(General),
            "\u{e713}",
            tr!("preferences.general"),
            vec![
                tr!("menu.theme"),
                tr!("menu.theme.light"),
                tr!("menu.theme.dark"),
                tr!("menu.theme.system"),
                tr!("menu.startup"),
                tr!("menu.animations"),
                tr!("language.title"),
                tr!("menu.use-shortcuts"),
                Id::Tour.get().title(),
            ],
        ),
        link(
            P(Appearance),
            "\u{e8a9}",
            tr!("category.appearance"),
            vec![
                tr!("menu.bars"),
                tr!("look.side"),
                tr!("look.size"),
                tr!("look.size.icons"),
                tr!("look.size.compact"),
                tr!("look.side.left"),
                tr!("look.side.right"),
                tr!("look.cross"),
                tr!("look.hide-until-pointer"),
                tr!("menu.previews"),
                tr!("preferences.width"),
                tr!("zones.title"),
            ],
        ),
        link(P(Themes), "\u{e771}", tr!("themes.title"), PRESETS.iter().map(|p| p.0).collect()),
        link(
            P(Colors),
            "\u{e790}",
            tr!("preferences.colors"),
            vec![tr!("command.tabs.color.title"), tr!("look.color")],
        ),
        link(
            P(Grouping),
            "\u{e8fd}",
            tr!("category.groups"),
            vec![
                tr!("groups.initial-size"),
                tr!("groups.original"),
                tr!("groups.maximized"),
                tr!("groups.side-by-side"),
                tr!("groups.one-shadow"),
                tr!("groups.own-sizes"),
                Id::DissolveAll.get().title(),
                tr!("menu.regroup"),
                tr!("menu.wrap"),
                tr!("menu.follow-group"),
                tr!("menu.back-to-spaces"),
                tr!("menu.mission-control-options"),
            ],
        ),
        link(Page::Rules, "\u{e945}", tr!("rules.title"), vec![]),
        link(Page::Screens, "\u{e7f4}", tr!("category.spaces"), vec![tr!("screen-spaces.title")]),
        link(Page::List, "\u{e8b7}", tr!("workspaces.title"), vec![tr!("workspaces.save-dots")]),
        link(Page::Keys, "\u{e765}", tr!("shortcuts.title"), vec![]),
        link(Page::Inputs, "\u{e962}", tr!("inputs.title"), vec![tr!("inputs.gestures.toggle"), tr!("quiet.title")]),
        link(
            Page::Integration,
            "\u{e7c4}",
            tr!("integration.title"),
            vec![tr!("integration.taskbar.head"), tr!("integration.alt-tab.head")],
        ),
        link(P(Exclusions), "\u{e711}", tr!("menu.excluded"), vec![]),
        link(
            P(Advanced),
            "\u{e90f}",
            tr!("preferences.advanced"),
            vec![tr!("command.application.forget-recent.title"), tr!("preferences.recent")],
        ),
        link(P(About), "\u{e946}", tr!("preferences.about"), vec![]),
    ]
}

impl Section {
    pub fn is_root(page: &Page) -> bool {
        matches!(
            page,
            Page::Preferences(_)
                | Page::Rules
                | Page::Screens
                | Page::List
                | Page::Keys
                | Page::Inputs
                | Page::Integration
        )
    }
    fn parent(page: &Page) -> Page {
        match page {
            Page::Language => Page::GENERAL,
            Page::Resources => Page::Preferences(Self::About),
            Page::Layouts | Page::EditLayout(_) | Page::DeleteLayout(_) => Page::Preferences(Self::Appearance),
            Page::ThemeEditor(_) | Page::RemoveTheme(_) => Page::Preferences(Self::Themes),
            Page::ConfirmExclusion(_) => Page::Preferences(Self::Exclusions),
            Page::Rule(_) | Page::Apps(_) | Page::When(_) | Page::Tried => Page::Rules,
            Page::Staying | Page::FullScreens => Page::Screens,
            Page::Start(_) | Page::Draw(_) | Page::Alone | Page::Quiet(_) | Page::Targets(_, Some(_)) => Page::Inputs,
            Page::Key(_) | Page::KeysReset | Page::Targets(_, None) => Page::Keys,
            p if Self::is_root(p) => p.clone(),
            _ => Page::List,
        }
    }
}

impl Sheet<'_> {
    pub fn navigation(&mut self, page: &Page, width: i32, height: i32) {
        let links = destinations();
        let active = Section::parent(page);
        let step = ((height - self.s(76)) / links.len() as i32).min(self.s(43));
        for (n, d) in links.into_iter().enumerate() {
            let y = self.s(64) + n as i32 * step;
            let r = Rect::new(self.s(8), y, width - self.s(8), y + step - self.s(3));
            let look = Look::Widget(Widget::Nav(active == d.page));
            let i = self.push(r, look, d.label, Some(Act::Show(d.page)));
            i.symbol = d.icon;
            i.foot = true;
        }
    }
}

fn search_page(query: &str, s: &mut Sheet<'_>) {
    s.field(query, tr!("preferences.search"));
    let mut links: Vec<_> = destinations().into_iter().skip(1).collect();
    // Keep former tray shortcuts searchable by their localized menu names.
    if !query.trim().is_empty() {
        links.push(Destination { page: Page::Language, icon: "\u{e774}", label: tr!("menu.language"), terms: vec![] });
        links.push(Destination {
            page: Page::Resources,
            icon: "\u{e9d9}",
            label: tr!("resources.title"),
            terms: vec![tr!("resources.memory"), tr!("resources.now")],
        });
    }
    let entries: Vec<_> = links
        .iter()
        .map(|d| {
            let alias = match d.page {
                Page::Screens => tr!("menu.screen-spaces"),
                Page::Rules => tr!("menu.rules"),
                Page::Keys => tr!("menu.shortcuts"),
                Page::Inputs => tr!("menu.inputs"),
                Page::Integration => tr!("menu.integration"),
                Page::Language => tr!("language.title"),
                _ => "",
            };
            let terms = d.terms.join(" ");
            if alias.is_empty() {
                search::Entry::new(d.label, &terms)
            } else {
                // A menu label can include punctuation that keyword matching strips.
                search::Entry::new(alias, &format!("{} {terms}", d.label))
            }
        })
        .collect();
    let matches = if query.trim().is_empty() { (0..links.len()).collect() } else { search::find(query, &entries) };
    if matches.is_empty() {
        s.note(tr!("common.nothing-found"));
    }
    for k in matches {
        let d = &links[k];
        let detail = d.terms.iter().take(2).copied().collect::<Vec<_>>().join(" · ");
        s.row(d.icon, d.label, &detail, Some(Act::Show(d.page.clone())), vec![]);
    }
}

impl App {
    pub(super) fn preferences_page(&self, section: Section, m: &Manager, s: &mut Sheet<'_>) {
        let set = &self.settings;
        let page = Page::Preferences(section);
        s.title = destinations().into_iter().find(|d| d.page == page).expect("settings section").label.into();
        s.detail = tr!("category.settings").into();
        match section {
            Section::Search => search_page(&m.query, s),
            Section::General => {
                s.head(tr!("menu.theme"));
                let theme = |v, t| (t, Sample::Theme(v), set.theme == v, Act::Preference(Change::Theme(v)));
                s.cards(vec![
                    theme(ThemeChoice::System, tr!("menu.theme.system")),
                    theme(ThemeChoice::Light, tr!("menu.theme.light")),
                    theme(ThemeChoice::Dark, tr!("menu.theme.dark")),
                ]);
                s.gap(8);
                let tour = Id::Tour.get();
                s.row("\u{e7be}", tour.title(), tour.about(), Some(Act::Preference(Change::Tour)), vec![]);
                let language = self
                    .languages
                    .iter()
                    .find(|l| l.code == set.language)
                    .map_or(set.language.as_str(), |l| l.name.as_str());
                s.row("\u{e774}", tr!("language.title"), language, Some(Act::Show(Page::Language)), vec![]);
                match startup::state() {
                    Startup::Blocked => s.note(tr!("menu.startup-blocked")),
                    v => s.switch(tr!("menu.startup"), v == Startup::On, option(Choice::Startup(v == Startup::Off))),
                }
                s.switch(tr!("menu.use-shortcuts"), set.hotkeys, option(Choice::Hotkeys(!set.hotkeys)));
                s.switch(tr!("menu.animations"), set.animations, option(Choice::Animations(!set.animations)));
                s.head(tr!("integration.title"));
                s.switch(
                    tr!("integration.taskbar.toggle"),
                    set.taskbar,
                    Act::Integration(integration::Change::Taskbar(!set.taskbar)),
                );
                s.row(
                    "\u{e7c4}",
                    tr!("integration.title"),
                    tr!("integration.alt-tab.head"),
                    Some(Act::Show(Page::Integration)),
                    vec![],
                );
            }
            Section::Appearance => appearance(set, s),
            Section::Themes => {
                s.detail = tr!("themes.help").into();
                gallery(set, s);
                self.theme_buttons(s);
            }
            Section::Grouping => {
                s.head(tr!("groups.initial-size"));
                let size =
                    |on, label| (label, Sample::Plain, set.maximize_new == on, Act::Preference(Change::NewSize(on)));
                s.cards(vec![size(false, tr!("groups.original")), size(true, tr!("groups.maximized"))]);
                s.switch(tr!("groups.side-by-side"), set.sort_new, Act::Preference(Change::NewOrder(!set.sort_new)));
                let own = Act::Preference(Change::OwnSizes(!set.own_sizes));
                s.switch(tr!("groups.own-sizes"), set.own_sizes, own);
                s.note(tr!("groups.own-sizes.about"));
                let one = Act::Preference(Change::OneShadow(!set.one_shadow));
                s.switch(tr!("groups.one-shadow"), set.one_shadow, one);
                s.note(tr!("groups.one-shadow.about"));
                let drops = Act::Preference(Change::FolderDrops(!set.file_drops));
                s.switch(tr!("groups.folder-drops"), set.file_drops, drops);
                s.note(tr!("groups.folder-drops.about"));
                s.head(tr!("menu.regroup"));
                let regroup = |r, label| (label, Sample::Plain, set.regroup == r, option(Choice::Regroup(r)));
                s.cards(vec![
                    regroup(Regroup::Applications, tr!("menu.regroup.applications")),
                    regroup(Regroup::SameWindows, tr!("menu.regroup.same-windows")),
                    regroup(Regroup::Never, tr!("menu.regroup.never")),
                ]);
                if !self.groups.is_empty() || !self.waiting.is_empty() {
                    let c = Id::DissolveAll.get();
                    s.row("\u{e711}", c.title(), c.about(), Some(Act::Preference(Change::DissolveAll)), vec![]);
                }
                s.switch(
                    tr!("menu.wrap"),
                    set.ends == Ends::Wrap,
                    option(Choice::Ends(if set.ends == Ends::Wrap { Ends::Stop } else { Ends::Wrap })),
                );
                s.head(tr!("menu.spaces-options"));
                s.switch(tr!("menu.follow-group"), set.follow, option(Choice::Follow(!set.follow)));
                s.switch(tr!("menu.back-to-spaces"), set.to_spaces, option(Choice::ToSpaces(!set.to_spaces)));
                s.head(tr!("menu.mission-control-options"));
                let screen = |v, label| (label, Sample::Plain, set.screen == v, option(Choice::Screen(v)));
                s.cards(vec![
                    screen(Screen::Pointer, tr!("menu.screen.pointer")),
                    screen(Screen::Active, tr!("menu.screen.active")),
                ]);
                s.row("\u{e945}", tr!("rules.title"), "", Some(Act::Show(Page::Rules)), vec![]);
            }
            Section::Colors | Section::Exclusions => {
                let colors = section == Section::Colors;
                s.note(if colors { tr!("preferences.colors.help") } else { tr!("preferences.exclude.help") });
                if colors {
                    s.preview(set);
                }
                let mut apps = std::collections::BTreeSet::new();
                if colors {
                    apps.extend(set.colored_apps().map(String::from));
                } else {
                    if set.excluded().is_empty() {
                        s.note(tr!("menu.excluded-none"));
                    }
                    apps.extend(set.excluded().iter().cloned());
                }
                for w in win::applications().into_iter().filter(|w| isolation::may_touch(*w)) {
                    if let Some(path) = win::process_path(w.owner_ids().0) {
                        let name = exe_name(&path);
                        if !name.is_empty() {
                            apps.insert(name);
                        }
                    }
                }
                if apps.is_empty() {
                    s.note(tr!("common.open-first"));
                }
                for app in apps {
                    let label = bidi::technical(&app).into_owned();
                    if colors {
                        let tint = set.app_tint(&app);
                        s.swatch(&label, tint, Act::Preference(Change::Pick(app.clone())));
                        if tint.is_some() {
                            s.buttons(vec![Extra::button(tr!("look.color.none"), Act::Preference(Change::Clear(app)))]);
                        }
                    } else {
                        let on = set.excludes(&app);
                        let hint =
                            if on { ui_tr!("menu.allow-again", application = app.as_str()) } else { String::new() };
                        s.switch_with_hint(
                            &label,
                            hint,
                            on,
                            if on { option(Choice::Include(app)) } else { Act::Show(Page::ConfirmExclusion(app)) },
                        );
                    }
                }
            }
            Section::Advanced => {
                s.switch(tr!("preferences.recent"), set.recent, Act::Preference(Change::Recent(!set.recent)));
                s.row(
                    "\u{e74d}",
                    tr!("command.application.forget-recent.title"),
                    tr!("command.application.forget-recent.about"),
                    Some(Act::Preference(Change::Forget)),
                    vec![],
                );
                s.row("\u{e962}", tr!("quiet.title"), tr!("quiet.detail"), Some(Act::Show(Page::Alone)), vec![]);
                s.row(
                    "\u{e7c4}",
                    tr!("integration.title"),
                    tr!("integration.detail"),
                    Some(Act::Show(Page::Integration)),
                    vec![],
                );
            }
            Section::About => {
                s.head("TabSpace");
                s.note(env!("CARGO_PKG_VERSION"));
                s.note(env!("CARGO_PKG_LICENSE"));
                s.note(&bidi::technical(env!("CARGO_PKG_REPOSITORY")));
                s.row(
                    "\u{e774}",
                    tr!("language.title"),
                    tr!("language.detail"),
                    Some(Act::Show(Page::Language)),
                    vec![],
                );
                s.row(
                    "\u{e9d9}",
                    tr!("resources.title"),
                    tr!("resources.detail"),
                    Some(Act::Show(Page::Resources)),
                    vec![],
                );
            }
        }
        s.foot(Look::Button, tr!("common.close"), Act::Close);
    }

    pub(super) fn preference(&mut self, change: Change) {
        match change {
            Change::Option(c) => {
                self.apply_setting(c);
            }
            Change::Theme(t) => self.set(|s| s.theme = t),
            Change::Column(width) => self.set(|s| s.column = width.clamp(120, 400)),
            Change::Pick(app) => {
                if let Some(m) = &mut self.manager {
                    m.color_request = Some(manager::ColorRequest::App(app));
                }
            }
            Change::Clear(app) => self.set(|s| s.set_app_tint(&app, None)),
            Change::Exclude(app) => {
                self.exclude_application(&app);
                return self.turn_to(Page::Preferences(Section::Exclusions));
            }
            Change::Recent(on) => self.set(|s| s.recent = on),
            Change::Forget => self.forget_recent(),
            Change::NewSize(on) => self.set(|s| s.maximize_new = on),
            Change::NewOrder(on) => self.set(|s| s.sort_new = on),
            Change::OneShadow(on) => self.set(|s| s.one_shadow = on),
            Change::FolderDrops(on) => self.set(|s| s.file_drops = on),
            Change::OwnSizes(on) => self.set(|s| s.own_sizes = on),
            Change::DissolveAll => self.dissolve_all(),
            // The tour closes this window: nothing of it is used afterwards.
            Change::Tour => return self.start_tour(),
            Change::GroupClose(on) => self.set(|s| s.group_close = on),
            Change::Palette(p) => self.set(|s| s.palette = p),
            Change::DemoColor => {
                if let Some(m) = &mut self.manager {
                    m.color_request = Some(manager::ColorRequest::Preview(m.demo.active));
                }
            }
            Change::ResetDemo => {
                if let Some(m) = &mut self.manager {
                    m.demo.tints = [None; 3];
                }
            }
            Change::NativeSnap(on) => self.set(|s| s.native_snap = on),
            Change::ResetAppearance => self.set(|s| {
                let d = Settings::default();
                s.group_close = d.group_close;
                s.native_snap = d.native_snap;
                (s.side, s.bar, s.column, s.hiding, s.close_button, s.previews) =
                    (d.side, d.bar, d.column, d.hiding, d.close_button, d.previews);
            }),
        }
        self.refresh_manager();
    }
}

fn gallery(set: &Settings, s: &mut Sheet<'_>) {
    s.preview(set);
    let card = |label, p| (label, Sample::Palette(p), set.palette == p, Act::Preference(Change::Palette(p)));
    let mut list = vec![card(tr!("themes.default"), None)];
    list.extend(set.themes().map(|(name, p)| card(name, Some(p))));
    s.cards(list);
}

fn appearance(set: &Settings, s: &mut Sheet<'_>) {
    s.preview(set);
    s.swatch(tr!("preferences.demo-color"), s.demo.tints[s.demo.active], Act::Preference(Change::DemoColor));
    if s.demo.tints.iter().any(Option::is_some) {
        s.buttons(vec![Extra::button(tr!("preferences.demo-reset"), Act::Preference(Change::ResetDemo))]);
    }
    s.head(tr!("look.side"));
    let side = |v, label| (label, Sample::Side(v), set.side == v, option(Choice::Side(v)));
    s.cards(vec![
        side(Side::Top, tr!("look.side.top")),
        side(Side::Bottom, tr!("look.side.bottom")),
        side(Side::Left, tr!("look.side.left")),
        side(Side::Right, tr!("look.side.right")),
    ]);
    s.head(tr!("look.size"));
    let size = |v, label| (label, Sample::Size(v), set.bar == v, option(Choice::Bar(v)));
    s.cards(vec![
        size(BarSize::Normal, tr!("look.size.normal")),
        size(BarSize::Compact, tr!("look.size.compact")),
        size(BarSize::Icons, tr!("look.size.icons")),
    ]);
    if set.side.vertical() {
        let change = |by| Act::Preference(Change::Column(set.column + by));
        s.row(
            "",
            tr!("preferences.width"),
            &bidi::technical(&set.column.to_string()),
            None,
            vec![Extra::button("−", change(-10)), Extra::button("+", change(10))],
        );
    }
    s.head(tr!("look.cross"));
    let cross = |v, label| (label, Sample::Plain, set.close_button == v, option(Choice::CloseButton(v)));
    s.cards(vec![
        cross(CloseButton::Active, tr!("look.cross.active")),
        cross(CloseButton::Hover, tr!("look.cross.hover")),
        cross(CloseButton::Never, tr!("look.cross.never")),
    ]);
    let hidden = set.hiding == Hiding::Always;
    s.switch(
        tr!("look.hide-until-pointer"),
        hidden,
        option(Choice::Hiding(if hidden { Hiding::Never } else { Hiding::Always })),
    );
    s.switch(tr!("menu.previews"), set.previews, option(Choice::Previews(!set.previews)));
    s.head(tr!("category.groups"));
    s.switch(tr!("look.cross"), set.group_close, Act::Preference(Change::GroupClose(!set.group_close)));
    s.head(tr!("look.snap-picker"));
    let picker =
        |native, label| (label, Sample::Plain, set.native_snap == native, Act::Preference(Change::NativeSnap(native)));
    s.cards(vec![picker(true, "Windows 11"), picker(false, "TabSpace")]);
    s.note(tr!("look.snap-picker.help"));
    s.row("\u{e8a9}", tr!("zones.title"), "TabSpace", Some(Act::Show(Page::Layouts)), vec![]);
    s.foot(Look::Button, tr!("preferences.reset"), Act::Preference(Change::ResetAppearance));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gallery_has_one_selected_card_and_one_action_per_theme() {
        for p in [None, Some(PRESETS[3].1)] {
            let set = Settings::parse(&p.map_or_else(String::new, |p| format!("bar-theme = {}", p.word())));
            let mut s = Sheet::new(560, 96, &|_| 75);
            gallery(&set, &mut s);
            let cards: Vec<_> = s.items.iter().filter(|i| matches!(i.look, Look::Widget(Widget::Card(..)))).collect();
            assert_eq!(cards.len(), PRESETS.len() + 1);
            let selected: Vec<_> =
                cards.iter().filter(|i| matches!(i.look, Look::Widget(Widget::Card(_, true)))).collect();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].act, Some(Act::Preference(Change::Palette(p))));
        }
    }

    #[test]
    fn navigation_keeps_one_selected_destination_and_does_not_scroll() {
        for dpi in [96, 120, 144, 192] {
            let px = |v| scale(v, dpi);
            let measure = |s: &str| px(s.len() as i32 * 8);
            for (width, height) in [(56, 480), (226, 704)] {
                for d in destinations() {
                    assert!(Section::is_root(&d.page));
                    let mut sheet = Sheet::new(px(620), dpi, &measure);
                    sheet.navigation(&d.page, px(width), px(height));
                    assert_eq!(sheet.items.iter().filter(|i| i.look == Look::Widget(Widget::Nav(true))).count(), 1);
                    let mut bottom = 0;
                    for i in sheet.items {
                        assert!(i.foot && i.r.t >= bottom && i.r.b <= px(height));
                        assert!(i.r.h() > 0 && i.r.l >= 0 && i.r.r <= px(width));
                        bottom = i.r.b;
                    }
                }
            }
        }
        assert_eq!(Section::parent(&Page::Language), Page::Preferences(Section::General));
        assert_eq!(Section::parent(&Page::Resources), Page::Preferences(Section::About));
        assert_eq!(Section::parent(&Page::ConfirmExclusion("a.exe".into())), Page::Preferences(Section::Exclusions));
    }

    #[test]
    fn direct_settings_pages_highlight_their_sidebar_destination() {
        for page in [
            Page::GENERAL,
            Page::Screens,
            Page::List,
            Page::Rules,
            Page::Keys,
            Page::Inputs,
            Page::Integration,
            Page::Language,
        ] {
            let mut sheet = Sheet::new(738, 96, &|_| 60);
            sheet.navigation(&page, 226, 704);
            let active = sheet.items.iter().find(|i| i.look == Look::Widget(Widget::Nav(true))).unwrap();
            let root = if page == Page::Language { Page::GENERAL } else { page };
            assert_eq!(active.act, Some(Act::Show(root)));
        }
    }

    #[test]
    fn search_finds_settings_by_their_menu_labels() {
        for (query, wanted) in [
            ("", Page::Preferences(Section::General)),
            (tr!("look.cross"), Page::Preferences(Section::Appearance)),
            (tr!("integration.taskbar.head"), Page::Integration),
            (tr!("menu.language"), Page::Language),
            (tr!("resources.title"), Page::Resources),
            (tr!("resources.memory"), Page::Resources),
            (tr!("menu.rules"), Page::Rules),
            (tr!("menu.screen-spaces"), Page::Screens),
            (tr!("menu.inputs"), Page::Inputs),
            (tr!("inputs.gestures.toggle"), Page::Inputs),
            (tr!("menu.shortcuts"), Page::Keys),
            (tr!("menu.integration"), Page::Integration),
        ] {
            let mut s = Sheet::new(700, 96, &|_| 60);
            search_page(query, &mut s);
            assert!(s.items.iter().any(|i| i.act == Some(Act::Show(wanted.clone()))), "missing result for {query}");
        }
    }

    #[test]
    fn appearance_uses_tray_actions_and_reflows_at_high_dpi() {
        for dpi in [96, 144, 192] {
            let px = |v| scale(v, dpi);
            for width in [340, 620, 738] {
                let measure = |t: &str| px(t.chars().count() as i32 * 9);
                let mut s = Sheet::new(px(width), dpi, &measure);
                let settings = Settings::parse("bar-side = right\nbar = compact\n");
                appearance(&settings, &mut s);
                let cards: Vec<_> =
                    s.items.iter().filter(|i| matches!(i.look, Look::Widget(Widget::Card(..)))).collect();
                assert_eq!(cards.len(), 12);
                for native in [true, false] {
                    assert!(cards.iter().any(|i| i.act == Some(Act::Preference(Change::NativeSnap(native)))
                        && i.look == Look::Widget(Widget::Card(Sample::Plain, native))));
                }
                for (n, item) in cards.iter().enumerate() {
                    assert!(item.r.l >= 0 && item.r.r <= px(width) && item.r.w() > 0);
                    assert!(cards[..n].iter().all(|other| other.r.b <= item.r.t || other.r.r <= item.r.l));
                }
                assert!(cards.iter().any(|i| i.act == Some(option(Choice::Side(Side::Right)))
                    && i.look == Look::Widget(Widget::Card(Sample::Side(Side::Right), true))));
                assert!(cards.iter().any(|i| i.act == Some(option(Choice::Bar(BarSize::Compact)))
                    && i.look == Look::Widget(Widget::Card(Sample::Size(BarSize::Compact), true))));
            }
        }
    }
}
