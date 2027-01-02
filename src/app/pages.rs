//! Workspace manager: what its pages say, and what their buttons do.

#![forbid(unsafe_code)]

use super::*;
use crate::model::condition::Condition;
use crate::model::gesture::Shape;
use crate::model::input::Trigger;
use crate::model::profile::{ICONS, Profile, Set};
use crate::model::restore::{Lack, Options, Seat, Where};
use crate::model::rules::{Action as Wish, Rule};
use crate::model::split::Axis;
use crate::model::text;
use crate::platform::{files, identity};
use manager::{Extra, Look, Manager, Sheet};
use overview::shown_name;
use profiles::{Need, Scope};
use rule_pages::{Change, Draft as Written};

/// Page of the manager.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Page {
    Preferences(preferences::Section),
    Layouts,
    EditLayout(zones::Draft),
    DeleteLayout(zones::Draft),
    ThemeEditor(crate::model::bar_theme::SavedTheme),
    RemoveTheme(crate::model::bar_theme::SavedTheme),
    ConfirmExclusion(String),
    List,
    /// A saved workspace: what it holds and its preferences.
    Detail(String),
    /// Asks before deleting it.
    Delete(String),
    /// What to save, and under which name.
    Save {
        name: String,
        what: Scope,
    },
    /// What a restoration would do.
    Preview,
    /// How far it is, then its results.
    Progress,
    /// Automatic rules.
    Rules,
    /// One of them, being written.
    Rule(Box<Written>),
    /// Application it is about.
    Apps(Box<Written>),
    /// One of its conditions.
    When(Box<Written>),
    /// What the rules say of the windows that are open.
    Tried,
    /// Every command and its shortcut.
    Keys,
    /// One of them, being changed.
    Key(Box<key_pages::Draft>),
    /// Asks before giving the default shortcuts back.
    KeysReset,
    /// What a shortcut of this command leads to, or what this corner, edge or gesture starts with it.
    Targets(Id, Option<Trigger>),
    /// Corners, edges and gestures.
    Inputs,
    /// The switcher, and what TabSpace takes over from Windows.
    Integration,
    Language,
    /// What TabSpace costs the computer.
    Resources,
    /// Spaces of each screen.
    Screens,
    /// Applications whose windows stay whatever the Space.
    Staying,
    FullScreens,
    /// What one of them starts.
    Start(Trigger),
    /// A gesture being made.
    Draw(Option<Shape>),
    /// Applications, and what they are left alone by.
    Alone,
    /// One of them.
    Quiet(String),
}

impl Page {
    pub(super) const GENERAL: Self = Self::Preferences(preferences::Section::General);
}

/// What a name typed over the manager is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Field {
    /// The workspace being saved.
    New,
    Profile(String),
    /// Group of the rule being written.
    Group,
    /// Stack of that group.
    Stack,
    /// Text of its condition.
    Condition,
}

/// Effect of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Act {
    Demo(usize),
    Preference(preferences::Change),
    Theme(themes::Action),
    Zone(zones::Edit),
    Back,
    Close,
    Show(Page),
    /// Prepares a restoration and shows it.
    Prepare(String),
    Import,
    Export(String),
    /// Types the name of the workspace to be saved.
    Name,
    /// Types the name of the group of a rule.
    GroupName,
    StackName,
    ConditionText,
    Rule(Change),
    Key(key_pages::Change),
    Input(input_pages::Change),
    Integration(integration::Change),
    Language(String),
    Screens(screen_pages::Change),
    /// Adds the rules that a workspace carries to the others.
    AddRules(String),
    RenameProfile(String),
    Icon(String, usize),
    /// Offers to start what is missing.
    Launch(String, bool),
    Create(String, bool),
    /// May this application be started? Space, group and rank in the group.
    AppLaunch(String, (usize, usize, usize), bool),
    Update(String),
    Duplicate(String),
    Delete(String),
    TickSpace(u128),
    TickGroup(u32),
    Save,
    Allow(Options),
    /// Another window for this place.
    Next(usize, usize),
    /// Allows an application to be started, for this time.
    AllowApp(usize, usize, bool),
    Restore,
    Cancel,
    Undo,
}

fn summary(p: &Profile) -> String {
    let spaces = p.rooms.iter().filter(|r| r.space.is_some()).count();
    let mut parts = vec![ui_trn!("count.groups", p.groups()), ui_trn!("count.applications", p.apps())];
    if spaces > 0 {
        parts.insert(0, ui_trn!("count.spaces", spaces));
    }
    text::list(&parts)
}

/// What will be visible of a split view, once the applications that are missing are left out.
fn layout_sentence(s: &Split<usize>, there: &dyn Fn(usize) -> bool) -> String {
    let row = s.axis() == Axis::Row;
    let (all, left) = (s.len(), s.panes().filter(|&i| there(i)).count());
    match left {
        4 if s.is_grid() => tr!("menu.split.grid").into(),
        _ if !s.is_flat() && left == all => ui_tr!("workspaces.split.mixed", count = all),
        2.. if !s.is_flat() => ui_tr!("workspaces.split.mixed-fewer", count = left, all = all),
        _ if left == all && row => ui_tr!("workspaces.split.row", count = all),
        _ if left == all => ui_tr!("workspaces.split.column", count = all),
        0 | 1 => tr!("workspaces.split.too-few").into(),
        _ if row => ui_tr!("workspaces.split.row-fewer", count = left, all = all),
        _ => ui_tr!("workspaces.split.column-fewer", count = left, all = all),
    }
}

fn title_of(set: &Set) -> String {
    match (set.name.as_str(), set.apps.as_slice()) {
        ("", [one]) => shown_name(&one.id.label()),
        ("", _) => tr!("workspaces.group.unnamed").into(),
        (name, _) => ui_tr!("workspaces.group.named", name = name),
    }
}

/// End of a path: the program and the folders around it matter more than the drive.
fn end_of(path: &str) -> String {
    let n = path.chars().count();
    if n <= 60 { path.to_owned() } else { ['\u{2026}'].into_iter().chain(path.chars().skip(n - 59)).collect() }
}

fn short(text: &str) -> String {
    if text.chars().count() <= 48 { text.to_owned() } else { text.chars().take(47).chain(['\u{2026}']).collect() }
}

impl App {
    /// Fills the present page.
    pub(super) fn fill_page(&self, m: &Manager, s: &mut Sheet<'_>) {
        match &m.page {
            Page::Layouts => zones::list(&self.settings, s),
            Page::EditLayout(d) => zones::editor(d, &self.settings, s),
            Page::DeleteLayout(d) => {
                s.title = tr!("zones.confirm").into();
                s.note(&ui_tr!("zones.number", number = d.index + 1));
                s.foot(Look::Button, tr!("common.cancel"), Act::Back);
                s.foot(Look::Button, tr!("workspaces.delete.do"), Act::Zone(zones::Edit::Delete));
            }
            Page::ThemeEditor(t) => themes::editor(&self.settings, t, s),
            Page::RemoveTheme(t) => {
                s.title = tr!("themes.remove").into();
                s.note(&bidi::name(&t.name));
                s.note(tr!("themes.remove.help"));
                s.foot(Look::Button, tr!("common.cancel"), Act::Back);
                s.foot(Look::Button, tr!("workspaces.delete.do"), Act::Theme(themes::Action::Delete(t.palette)));
            }
            Page::ConfirmExclusion(app) => {
                s.title = ui_tr!("menu.never-group", application = app);
                s.note(tr!("preferences.exclude.help"));
                s.foot(Look::Button, tr!("common.cancel"), Act::Back);
                s.foot(
                    Look::Button,
                    tr!("preferences.exclude.confirm"),
                    Act::Preference(preferences::Change::Exclude(app.clone())),
                );
            }
            Page::Preferences(section) => self.preferences_page(*section, m, s),
            Page::List => self.list_page(m, s),
            Page::Detail(stem) => self.detail_page(m, stem, s),
            Page::Delete(stem) => {
                let name = m.stored(stem).map_or("", |p| p.name.as_str());
                s.title = tr!("workspaces.delete.title").into();
                s.note(&ui_tr!("workspaces.delete.note", name = name));
                s.note(tr!("workspaces.delete.stay"));
                s.foot(Look::Main, tr!("workspaces.delete.do"), Act::Delete(stem.clone()));
                s.foot(Look::Button, tr!("workspaces.delete.keep"), Act::Back);
            }
            Page::Save { name, what } => self.save_page(name, what, s),
            Page::Preview => self.preview_page(s),
            Page::Progress => self.progress_page(s),
            Page::Rules => self.rules_page(s),
            Page::Rule(d) => self.rule_page(d, s),
            Page::Apps(d) => self.apps_page(d, s),
            Page::When(d) => Self::when_page(d, s),
            Page::Tried => self.tried_page(s),
            Page::Keys => self.keys_page(&m.sought, m.only, s),
            Page::Key(d) => self.key_page(d, s),
            Page::KeysReset => self.keys_reset_page(s),
            Page::Targets(id, t) => self.targets_page(*id, *t, s),
            Page::Inputs => self.inputs_page(s),
            Page::Integration => self.integration_page(s),
            Page::Language => self.language_page(s),
            Page::Resources => self.resources_page(s),
            Page::Screens => self.screens_page(s),
            Page::Staying => self.staying_page(s),
            Page::FullScreens => self.full_page(s),
            Page::Start(t) => self.start_page(*t, s),
            Page::Draw(shape) => self.draw_page(*shape, s),
            Page::Alone => self.alone_page(s),
            Page::Quiet(app) => self.quiet_page(app, s),
        }
    }

    fn list_page(&self, m: &Manager, s: &mut Sheet<'_>) {
        s.title = tr!("workspaces.title").into();
        s.detail = tr!("workspaces.detail").into();
        if m.shelf.is_empty() {
            s.gap(8);
            s.note(tr!("workspaces.none-yet"));
            s.note(tr!("workspaces.none-yet.note"));
        }
        let here = self.restoring.as_ref().filter(|r| !r.over).map(|r| r.name.as_str());
        for x in &m.shelf {
            let mut detail = summary(&x.profile);
            if here == Some(x.profile.name.as_str()) {
                detail = tr!("workspaces.is-restored", content = detail);
            }
            s.row(
                ICONS[x.profile.icon].1,
                &bidi::name(&x.profile.name),
                &detail,
                Some(Act::Show(Page::Detail(x.stem.clone()))),
                vec![Extra::button(tr!("workspaces.restore-dots"), Act::Prepare(x.stem.clone()))],
            );
        }
        if m.unreadable > 0 {
            s.note(&ui_trn!("workspaces.unreadable-files", m.unreadable));
        }
        if let Some(r) = &self.restoring {
            s.gap(6);
            let text = if r.over { tr!("workspaces.last-results") } else { tr!("workspaces.one-is-restored") };
            s.row("\u{e81c}", text, "", Some(Act::Show(Page::Progress)), Vec::new());
        }
        let on = self.auto.rules.iter().filter(|r| r.on).count();
        let detail = match (self.auto.rules.len(), self.auto.paused) {
            (0, _) => tr!("workspaces.rules.none").into(),
            (_, true) => tr!("workspaces.rules.paused").into(),
            (n, false) => ui_tr!("workspaces.rules.active", count = on, all = n),
        };
        s.gap(6);
        s.row("\u{e945}", tr!("rules.title"), &detail, Some(Act::Show(Page::Rules)), Vec::new());
        s.foot(Look::Main, tr!("workspaces.save-dots"), Act::Show(self.new_save()));
        s.foot(Look::Button, tr!("workspaces.import"), Act::Import);
    }

    fn detail_page(&self, m: &Manager, stem: &str, s: &mut Sheet<'_>) {
        let Some(p) = m.stored(stem) else { return };
        let of = || stem.to_owned();
        s.title = bidi::name(&p.name).into_owned();
        s.detail = summary(p);
        let icon = |(i, x): (usize, &(&str, &'static str, &'static str))| {
            Extra::symbol(i == p.icon, x.1, text::text(x.2), Act::Icon(of(), i))
        };
        s.buttons(ICONS.iter().enumerate().map(icon).collect());
        s.buttons(vec![
            Extra::button(tr!("workspaces.rename"), Act::RenameProfile(of())),
            Extra::button(tr!("workspaces.update"), Act::Update(of())),
            Extra::button(tr!("workspaces.duplicate"), Act::Duplicate(of())),
            Extra::button(tr!("workspaces.export"), Act::Export(of())),
            Extra::button(tr!("workspaces.delete-dots"), Act::Show(Page::Delete(of()))),
        ]);
        s.head(tr!("workspaces.shortcuts"));
        let keys = |s: &mut Sheet<'_>, id: Id, text: &str, detail: &str| {
            let what = Use::Command(Call::with(id, Arg::Workspace(of())));
            let keys = self.keys_text(&what);
            s.row("\u{e765}", text, detail, Some(key_pages::edit(what)), Vec::new()).keys = keys;
        };
        keys(s, Id::PreviewWorkspace, tr!("workspaces.shortcut.open"), tr!("workspaces.shortcut.open.detail"));
        keys(s, Id::RestoreWorkspace, tr!("workspaces.shortcut.back"), tr!("workspaces.shortcut.back.detail"));
        s.head(tr!("workspaces.options"));
        let text = tr!("workspaces.option.start");
        s.toggle(p.launch, text, tr!("workspaces.option.start.detail"), Act::Launch(of(), !p.launch));
        let text = tr!("workspaces.option.create");
        s.toggle(p.create_spaces, text, "", Act::Create(of(), !p.create_spaces));
        for (r, room) in p.rooms.iter().enumerate() {
            s.head(
                &room
                    .space
                    .as_ref()
                    .map_or_else(|| tr!("workspaces.wherever").into(), |x| self.space_title(&x.name, x.id)),
            );
            for (g, set) in room.sets.iter().enumerate() {
                let many = set.apps.len() > 1;
                if many {
                    s.note(&title_of(set));
                }
                for (a, app) in set.apps.iter().enumerate() {
                    let beside = set.split.as_ref().is_some_and(|s| s.holds(a));
                    let how = match (many, a == set.active, set.maximized) {
                        (true, true, _) => tr!("workspaces.tab.active"),
                        (true, false, _) if beside => tr!("workspaces.tab.visible"),
                        (true, false, _) => tr!("workspaces.tab"),
                        (false, _, true) => tr!("workspaces.window.maximized"),
                        (false, ..) => tr!("workspaces.window"),
                    };
                    let act = Act::AppLaunch(of(), (r, g, a), !app.launch);
                    let start = Extra::toggle(app.launch, tr!("workspaces.may-start"), act);
                    s.row("\u{e737}", &shown_name(&app.id.label()), how, None, vec![start]);
                }
            }
        }
        if !p.rules.is_empty() {
            s.head(tr!("workspaces.own-rules"));
            for r in &p.rules {
                s.note(&r.sentence());
            }
            s.buttons(vec![Extra::button(tr!("workspaces.own-rules.add"), Act::AddRules(of()))]);
        }
        s.foot(Look::Main, tr!("workspaces.restore-dots"), Act::Prepare(of()));
    }

    /// Name of a Space that exists. A test shows only those it made.
    pub(super) fn space_label(&self, id: u128) -> String {
        let l = self.layout.as_ref();
        if isolation::is_test() && !isolation::may_change_desktop(id) {
            return l.and_then(|l| l.position(id)).map_or_else(String::new, |i| tr!("spaces.numbered", number = i + 1));
        }
        l.and_then(|l| l.label(id)).unwrap_or_default()
    }

    fn is_unnamed(&self, id: u128) -> bool {
        self.layout.iter().flat_map(Layout::desktops).any(|d| d.id == id && d.name.is_empty())
    }

    /// The same in a sentence. `name`: as the workspace remembers it.
    fn space_title(&self, name: &str, id: u128) -> String {
        let label = self.space_label(id);
        let shown = if label.is_empty() { name } else { &label };
        match shown {
            "" => tr!("workspaces.space.unnamed").into(),
            // Windows numbers those that have no name.
            _ if name.is_empty() && self.is_unnamed(id) => label,
            _ => ui_tr!("workspaces.space.named", name = shown),
        }
    }

    /// Save page for the Space the user is on.
    pub(super) fn new_save(&self) -> Page {
        self.save_of(self.here())
    }

    /// Save page for this Space.
    pub(super) fn save_of(&self, id: u128) -> Page {
        let label = self.space_label(id);
        let name = if label.is_empty() { tr!("workspaces.default-name").into() } else { label };
        Page::Save { name, what: Scope::Spaces(vec![id]) }
    }

    fn save_page(&self, name: &str, what: &Scope, s: &mut Sheet<'_>) {
        s.title = tr!("workspaces.save.title").into();
        s.detail = tr!("workspaces.save.detail").into();
        s.head(tr!("common.name"));
        s.row("\u{e70f}", &bidi::name(name), tr!("common.click-to-change"), Some(Act::Name), Vec::new());
        s.head(tr!("workspaces.save.spaces"));
        let ticked = |id: u128| matches!(what, Scope::Spaces(ids) if ids.contains(&id));
        for d in self.layout.iter().flat_map(Layout::desktops) {
            let n = self.groups.iter().filter(|g| g.space == d.id).count();
            let groups = ui_trn!("count.groups", n);
            let detail = if d.id == self.here() { tr!("workspaces.save.current", content = groups) } else { groups };
            s.toggle(ticked(d.id), &bidi::name(&self.space_label(d.id)), &detail, Act::TickSpace(d.id));
        }
        if !self.groups.is_empty() {
            s.head(tr!("workspaces.save.group"));
        }
        for (g, gr) in self.groups.iter().enumerate() {
            let on = *what == Scope::Group(gr.id);
            s.toggle(on, &bidi::name(&self.label(g)), &ui_trn!("count.windows", gr.tabs.len()), Act::TickGroup(gr.id));
        }
        s.gap(6);
        s.note(tr!("workspaces.save.note"));
        if *what != Scope::Spaces(Vec::new()) {
            s.foot(Look::Main, tr!("workspaces.save.do"), Act::Save);
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    fn preview_page(&self, s: &mut Sheet<'_>) {
        let Some(d) = &self.draft else { return };
        let (t, o) = (d.plan.tally(), d.options);
        s.title = ui_tr!("workspaces.preview.title", name = d.profile.name);
        s.detail = tr!("workspaces.preview.nothing-moved").into();
        let mut parts = vec![ui_trn!("workspaces.preview.open-already", t.reused)];
        parts.extend((t.launched > 0).then(|| ui_trn!("workspaces.preview.to-start", t.launched)));
        parts.extend((t.missing > 0).then(|| ui_trn!("workspaces.preview.missing", t.missing)));
        parts.extend((t.spaces > 0).then(|| ui_trn!("workspaces.preview.spaces", t.spaces)));
        s.head(&tr!("workspaces.preview.applications", list = text::list(&parts)));
        let allow = |f: &dyn Fn(&mut Options)| {
            let mut new = o;
            f(&mut new);
            Act::Allow(new)
        };
        s.toggle(o.launch, tr!("workspaces.preview.start"), "", allow(&|n| n.launch = !o.launch));
        s.toggle(o.create, tr!("workspaces.preview.create"), "", allow(&|n| n.create = !o.create));
        s.toggle(o.regroup, tr!("workspaces.preview.regroup"), "", allow(&|n| n.regroup = !o.regroup));
        for (n, target) in d.plan.targets.iter().enumerate() {
            let set = &d.profile.rooms[target.room].sets[target.set];
            let to = match &target.to {
                Where::Here => tr!("workspaces.preview.here").into(),
                Where::Known(id) => self.space_title("", *id),
                Where::Create(name) => tr!("workspaces.preview.space-new", space = self.space_title(name, 0)),
                Where::Missing(name) => tr!("workspaces.preview.space-missing", space = self.space_title(name, 0)),
            };
            s.head(&text::list(&[title_of(set), to]));
            if let Some(text) = self.on_screen_sentence(set) {
                s.note(&text);
            }
            if let Some(v) = &set.split {
                let there = |i: usize| target.seats.get(i).is_some_and(|x| !matches!(x, Seat::Missing(_)));
                s.note(&layout_sentence(v, &there));
            }
            for (i, (seat, app)) in target.seats.iter().zip(&set.apps).enumerate() {
                let mut after = Vec::new();
                let (symbol, detail) = match seat {
                    Seat::Open { win, others } => {
                        if !others.is_empty() {
                            after.push(Extra::button(tr!("workspaces.preview.another-window"), Act::Next(n, i)));
                        }
                        ("\u{e73e}", ui_tr!("workspaces.preview.open", window = short(&Win(*win).title())))
                    }
                    Seat::Launch => {
                        after.push(Extra::toggle(
                            true,
                            tr!("workspaces.preview.start-one"),
                            Act::AllowApp(n, i, false),
                        ));
                        let how = identity::find(app);
                        (
                            "\u{e768}",
                            how.map_or_else(
                                || tr!("workspaces.preview.not-found").into(),
                                |h| ui_tr!("workspaces.preview.will-start", application = end_of(&h.to_string())),
                            ),
                        )
                    }
                    Seat::Missing(l) => {
                        if *l == Lack::Closed && !app.launch {
                            after.push(Extra::toggle(
                                false,
                                tr!("workspaces.preview.start-one"),
                                Act::AllowApp(n, i, true),
                            ));
                        }
                        ("\u{e711}", restoring::lack(*l).to_owned())
                    }
                };
                s.row(symbol, &shown_name(&app.id.label()), &detail, None, after);
            }
        }
        if t.launched > 0 {
            s.gap(4);
            s.note(tr!("workspaces.preview.note"));
        }
        if t.reused + t.launched > 0 {
            s.foot(Look::Main, tr!("workspaces.preview.restore"), Act::Restore);
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    fn progress_page(&self, s: &mut Sheet<'_>) {
        let Some(r) = &self.restoring else { return };
        let (done, all) = r.progress();
        let name = format!("\u{201c}{}\u{201d}", r.name);
        let bad = r.lines.iter().filter(|l| !l.ok).count();
        s.title = match (r.name.is_empty(), r.over) {
            (true, false) => tr!("workspaces.progress.undoing").into(),
            (true, true) => tr!("workspaces.progress.undone").into(),
            (false, false) => ui_tr!("workspaces.progress.restoring", name = name),
            (false, true) => ui_tr!("workspaces.progress.restored", name = name),
        };
        s.detail = match (r.over, bad) {
            (false, _) => ui_tr!("workspaces.progress.count", done = done, all = all),
            (true, 0) => tr!("workspaces.progress.all-in-place").into(),
            (true, n) => ui_trn!("workspaces.progress.problems", n),
        };
        for l in &r.lines {
            s.report(l.ok, &l.text);
        }
        if !r.over {
            s.head(tr!("workspaces.progress.applications"));
            for (known, text) in r.status() {
                match known {
                    Some(ok) => s.report(ok, &text),
                    None => s.pending(&text),
                }
            }
            s.foot(Look::Button, tr!("common.cancel"), Act::Cancel);
            return;
        }
        s.foot(Look::Main, tr!("common.close"), Act::Close);
        if !self.undo.is_empty() {
            s.gap(6);
            s.note(tr!("workspaces.progress.undo-note"));
            s.foot(Look::Button, tr!("workspaces.progress.undo"), Act::Undo);
        }
    }

    /// Does what an element says.
    pub(super) fn act(&mut self, act: Act) {
        let Some(page) = self.manager.as_ref().map(|m| m.page.clone()) else { return };
        match act {
            Act::Demo(index) => {
                if let Some(m) = &mut self.manager
                    && index < 3
                {
                    m.demo.active = index;
                }
                self.refresh_manager();
            }
            Act::Preference(change) => self.preference(change),
            Act::Zone(action) => self.edit_layout(action, 50),
            Act::Theme(action) => self.theme_action(action, page),
            Act::Back => {
                self.draft = None;
                self.turn_to(match page {
                    Page::Language => Page::GENERAL,
                    Page::Resources => Page::Preferences(preferences::Section::About),
                    Page::Layouts => Page::Preferences(preferences::Section::Appearance),
                    Page::EditLayout(_) => Page::Layouts,
                    Page::DeleteLayout(d) => Page::EditLayout(d),
                    Page::ThemeEditor(_) | Page::RemoveTheme(_) => Page::Preferences(preferences::Section::Themes),
                    Page::ConfirmExclusion(_) => Page::Preferences(preferences::Section::Exclusions),
                    Page::Delete(stem) => Page::Detail(stem),
                    Page::Rule(_) | Page::Tried => Page::Rules,
                    Page::Apps(d) if d.rule == Rule::default() => Page::Rules,
                    Page::Apps(d) | Page::When(d) => Page::Rule(d),
                    Page::Key(d) if d.what == Use::Gestures => Page::Inputs,
                    Page::Key(_) | Page::KeysReset => Page::Keys,
                    Page::Start(_) | Page::Draw(_) | Page::Alone => Page::Inputs,
                    Page::Quiet(_) => Page::Alone,
                    Page::Staying | Page::FullScreens => Page::Screens,
                    Page::Targets(_, Some(t)) => Page::Start(t),
                    Page::Targets(id, None) => Page::Key(Box::new(key_pages::Draft::of(Use::Command(id.into())))),
                    _ => Page::List,
                });
            }
            Act::Close => self.close_manager(),
            Act::Show(p) => self.turn_to(p),
            Act::Prepare(stem) => self.prepare(stem),
            Act::Import => self.ask(|| space::Reply::Picked(None, files::ask(None))),
            Act::Export(stem) => {
                let Some(name) = self.manager.as_ref().and_then(|m| m.stored(&stem)).map(|p| p.name.clone()) else {
                    return;
                };
                let name: String = name.chars().filter(|c| !r#"\/:*?"<>|"#.contains(*c)).collect();
                self.ask(move || space::Reply::Picked(Some(stem), files::ask(Some(&name))));
            }
            Act::Name => self.type_name(Field::New),
            Act::GroupName => self.type_name(Field::Group),
            Act::StackName => self.type_name(Field::Stack),
            Act::ConditionText => self.type_name(Field::Condition),
            Act::RenameProfile(stem) => self.type_name(Field::Profile(stem)),
            Act::Rule(change) => self.change_rule(change),
            Act::Key(change) => self.change_keys(change),
            Act::Input(change) => self.change_inputs(change),
            Act::Integration(change) => self.change_integration(change),
            Act::Language(choice) => self.choose_language(choice),
            Act::Screens(change) => self.change_screens(change),
            Act::AddRules(stem) => {
                if let Some(p) = self.stored(&stem) {
                    self.add_rules(p.rules);
                    self.turn_to(Page::Rules);
                }
            }
            Act::Icon(stem, i) => self.edit(&stem, |p| p.icon = i),
            Act::Launch(stem, on) => self.edit(&stem, |p| p.launch = on),
            Act::Create(stem, on) => self.edit(&stem, |p| p.create_spaces = on),
            Act::AppLaunch(stem, (r, g, a), on) => self.edit(&stem, |p| {
                if let Some(app) = p.rooms.get_mut(r).and_then(|r| r.sets.get_mut(g)?.apps.get_mut(a)) {
                    app.launch = on;
                }
            }),
            Act::Update(stem) => self.survey(Need::Update(stem)),
            Act::Duplicate(stem) => self.duplicate(&stem),
            Act::Delete(stem) => {
                self.delete_profile(&stem);
                self.turn_to(Page::List);
            }
            Act::TickSpace(id) => self.tick(|what| match what {
                Scope::Spaces(ids) if ids.contains(&id) => ids.retain(|x| *x != id),
                Scope::Spaces(ids) => ids.push(id),
                Scope::Group(_) => *what = Scope::Spaces(vec![id]),
            }),
            Act::TickGroup(gid) => self.tick(|what| *what = Scope::Group(gid)),
            Act::Save => {
                if let Page::Save { name, what } = page {
                    self.survey(Need::Save(what, name));
                }
            }
            Act::Allow(options) => self.plan_again(|d| d.options = options),
            Act::Next(t, i) => {
                if let Some(d) = &mut self.draft {
                    d.plan.next_choice(t, i);
                }
                self.refresh_manager();
            }
            Act::AllowApp(t, i, on) => self.plan_again(|d| {
                let target = &d.plan.targets[t];
                d.profile.rooms[target.room].sets[target.set].apps[i].launch = on;
                d.options.launch |= on;
            }),
            Act::Restore => {
                if let Some(d) = self.draft.take() {
                    self.apply(d);
                }
            }
            Act::Cancel => self.cancel_restoration(),
            Act::Undo => self.undo_restoration(),
        }
    }

    fn tick(&mut self, change: impl FnOnce(&mut Scope)) {
        if let Some(Page::Save { what, .. }) = self.manager.as_mut().map(|m| &mut m.page) {
            change(what);
        }
        self.refresh_manager();
    }

    /// Changes what is allowed, then makes the plan again.
    fn plan_again(&mut self, change: impl FnOnce(&mut Draft)) {
        if let Some(mut d) = self.draft.take() {
            change(&mut d);
            d.plan = self.planned(&d.profile, &d.open, d.options);
            self.draft = Some(d);
        }
        self.refresh_manager();
    }

    /// F2 and Delete, on the workspace of the page or of the selected line.
    pub(super) fn shortcut_on(&mut self, delete: bool, focus: Option<Act>) {
        let Some(m) = &self.manager else { return };
        let stem = match (&m.page, focus) {
            (Page::Detail(stem), _) => stem.clone(),
            (Page::List, Some(Act::Show(Page::Detail(stem)) | Act::Prepare(stem))) => stem,
            _ => return,
        };
        if delete {
            return self.turn_to(Page::Delete(stem));
        }
        self.type_name(Field::Profile(stem));
    }

    fn type_name(&mut self, field: Field) {
        let m = self.manager.as_ref();
        let text = match (&field, m.map(|m| &m.page)) {
            (Field::New, Some(Page::ThemeEditor(t))) => Some(t.name.clone()),
            (Field::New, Some(Page::Save { name, .. })) => Some(name.clone()),
            (Field::Profile(stem), _) => m.and_then(|m| m.stored(stem)).map(|p| p.name.clone()),
            (Field::Group, Some(Page::Rule(d))) => match &d.rule.action {
                Wish::Group(name) => Some(name.clone()),
                _ => None,
            },
            (Field::Stack, Some(Page::Rule(d))) => Some(d.rule.stack.clone()),
            (Field::Condition, Some(Page::When(d))) => d.condition.as_ref().map(|c| c.1.text.clone()),
            _ => None,
        };
        let (Some(text), Some((at, dpi))) = (text, self.manager_field()) else { return };
        self.naming = Some(field);
        self.open_field(rename::Named::Workspace, at, dpi, &text);
    }

    /// A name was typed over the manager.
    pub(super) fn workspace_named(&mut self, name: &str, keep: bool) {
        if self.naming == Some(Field::Condition) && keep {
            self.change_rule(Change::Text(Condition::clean(name)));
        }
        let name = session::clean_name(name);
        let field = self.naming.take().filter(|_| keep && !name.is_empty());
        match (field, self.manager.as_mut().map(|m| &mut m.page)) {
            (Some(Field::Profile(stem)), _) => self.edit(&stem, |p| p.name = name),
            (Some(Field::New), Some(Page::ThemeEditor(t))) => t.name = name,
            (Some(Field::New), Some(Page::Save { name: old, .. })) => *old = name,
            (Some(Field::Group), _) => self.change_rule(Change::Wish(Wish::Group(name))),
            (Some(Field::Stack), _) => self.change_rule(Change::Stack(name)),
            _ => {}
        }
        self.refresh_manager();
        if let Some(m) = &self.manager {
            m.win.activate();
        }
    }

    /// The saved workspaces changed. `stem`: the one just written, `new` if it did not exist.
    pub(super) fn shelf_changed(&mut self, stem: Option<&str>, new: bool) {
        let Some(m) = self.manager.as_mut() else { return };
        (m.shelf, m.unreadable) = profiles::shelf();
        match stem {
            Some(stem) if new => self.turn_to(Page::Detail(stem.to_owned())),
            _ => self.refresh_manager(),
        }
    }

    /// Shows a plan before anything is done.
    pub(super) fn show_draft(&mut self, d: Draft) {
        self.draft = Some(d);
        if self.manager.is_some() {
            self.turn_to(Page::Preview);
        } else {
            self.open_manager(Page::Preview);
        }
    }

    /// A restoration advanced.
    pub(super) fn restoration_moved(&mut self) {
        match self.manager.as_ref().map(|m| &m.page) {
            Some(Page::Preview) => self.turn_to(Page::Progress),
            Some(_) => self.refresh_manager(),
            None => {}
        }
    }
}
