//! Workspace profile: a reusable description of Spaces, groups and applications.
//!
//! It never holds what only means something now or here: no window number, no title, no document, no command line. The
//! format is described in `docs/PROFILES.md`.
//!
//! A profile received from someone else is not trusted: [`Origin::Imported`] drops everything that is not needed to show
//! it, and what it would start is switched off.

use crate::model::app_id::{App, AppId, is_place, is_program, portable_place};
use crate::model::bar::Edge;
use crate::model::geom::{Rect, bring_into};
use crate::model::look::Look;
use crate::model::rules::{self, Rule};
use crate::model::session::{Space, clean_name};
use crate::model::split::Split;
use crate::model::stack::{self, Stack};
use std::fmt::{self, Write as _};

const HEADER: &str = "tabspace-profile";
/// Version written. A file of a later version is refused rather than misread.
const VERSION: u32 = 1;
/// Larger files are not profiles.
pub const MAX_BYTES: usize = 256 * 1024;
const MAX_SPACES: usize = 32;
const MAX_SETS: usize = 64;
const MAX_APPS: usize = 32;
const MAX_ON_SCREEN: usize = 32;
/// No screen is larger, and no position is further.
const FAR: i32 = 100_000;

/// Pictures offered for a profile: name in the file, character of the symbol font of Windows, name shown.
pub const ICONS: [(&str, &str, &str); 8] = [
    ("work", "\u{e821}", "workspaces.icon.work"),
    ("code", "\u{e943}", "workspaces.icon.code"),
    ("study", "\u{e7be}", "workspaces.icon.study"),
    ("research", "\u{e721}", "workspaces.icon.research"),
    ("game", "\u{e7fc}", "workspaces.icon.games"),
    ("chat", "\u{e8bd}", "workspaces.icon.communication"),
    ("media", "\u{e768}", "workspaces.icon.media"),
    ("home", "\u{e80f}", "workspaces.icon.home"),
];

/// Where a profile comes from decides what is believed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Written by this TabSpace, on this computer.
    Local,
    /// Given by a file from anywhere.
    Imported,
}

/// Screen as it was when the profile was saved.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Screen {
    /// Model announced by the screen, such as `SAM1047`. The same for two identical screens. Empty if unknown.
    pub model: String,
    pub full: Rect,
    pub work: Rect,
    pub dpi: u32,
    pub primary: bool,
}

/// Space of a screen, made by TabSpace: see `model/board`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OnScreen {
    /// From 1, among those of its screen.
    pub place: usize,
    /// It was the one on screen.
    pub shown: bool,
    /// Empty if the user gave none.
    pub name: String,
}

impl OnScreen {
    fn read(value: &str) -> Option<Self> {
        let mut f = value.splitn(3, ' ');
        let place = f.next()?.parse().ok().filter(|n| (1..=MAX_ON_SCREEN).contains(n))?;
        let shown = match f.next()? {
            "shown" => true,
            "hidden" => false,
            _ => return None,
        };
        Some(Self { place, shown, name: clean_name(f.next().unwrap_or("")) })
    }
}

impl fmt::Display for OnScreen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("{} {} {}", self.place, if self.shown { "shown" } else { "hidden" }, clean_name(&self.name));
        f.write_str(text.trim_end())
    }
}

/// A group, or a window of its own when there is a single application.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Set {
    pub name: String,
    pub look: Look,
    pub frame: Rect,
    pub screen: Screen,
    /// `None`: saved without them, by an earlier version for instance. It stays on screen.
    pub on_screen: Option<OnScreen>,
    pub maximized: bool,
    pub active: usize,
    /// Tabs shown at once, by their place in `apps`. `None`: only the active one.
    pub split: Option<Split<usize>>,
    /// Which tabs they hold is in the marks of each.
    pub stacks: Vec<Stack>,
    /// In the order of the tabs.
    pub apps: Vec<App>,
}

/// What a Space holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    /// `None`: wherever the user is.
    pub space: Option<Space>,
    pub sets: Vec<Set>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Profile {
    pub name: String,
    /// Index in [`ICONS`].
    pub icon: usize,
    /// Preferences offered first when it is restored. The user confirms them each time.
    pub launch: bool,
    pub create_spaces: bool,
    pub rooms: Vec<Room>,
    /// Rules that go with it. Never active by themselves.
    pub rules: Vec<Rule>,
}

/// Why a text is not a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    NotAProfile,
    TooLarge,
    /// Made by a later version of TabSpace.
    Newer,
    Empty,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAProfile => tr!("workspaces.fault.not-one"),
            Self::TooLarge => tr!("workspaces.fault.too-large"),
            Self::Newer => tr!("workspaces.fault.later"),
            Self::Empty => tr!("workspaces.fault.empty"),
        })
    }
}

impl std::error::Error for Fault {}

fn numbers(text: &str) -> Option<Vec<i32>> {
    text.split_whitespace().map(|v| v.parse().ok().filter(|n: &i32| n.abs() <= FAR)).collect()
}

fn rect(text: &str) -> Option<Rect> {
    let &[l, t, r, b] = numbers(text)?.as_slice() else { return None };
    (l < r && t < b).then_some(Rect::new(l, t, r, b))
}

fn show(r: Rect) -> String {
    format!("{} {} {} {}", r.l, r.t, r.r, r.b)
}

const fn yes(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

impl Profile {
    pub fn sets(&self) -> impl Iterator<Item = &Set> {
        self.rooms.iter().flat_map(|r| &r.sets)
    }
    pub fn groups(&self) -> usize {
        self.sets().filter(|s| s.apps.len() > 1).count()
    }
    pub fn apps(&self) -> usize {
        self.sets().map(|s| s.apps.len()).sum()
    }

    /// What may leave this computer: no identifier of a desktop or of a screen, no folder of the user.
    #[must_use]
    pub fn for_export(&self) -> Self {
        let mut p = self.clone();
        for room in &mut p.rooms {
            if let Some(s) = &mut room.space {
                s.id = 0;
            }
            for set in &mut room.sets {
                set.screen.model.clear();
                for app in &mut set.apps {
                    app.place = portable_place(&app.place);
                    // Often the name of a document, or of a person.
                    app.marks.name.clear();
                }
            }
        }
        p
    }

    pub fn to_text(&self) -> String {
        let mut s = format!("{HEADER} {VERSION}\n");
        let _ = writeln!(s, "name = {}", clean_name(&self.name));
        let _ = writeln!(s, "icon = {}", ICONS[self.icon.min(ICONS.len() - 1)].0);
        let _ = writeln!(s, "launch = {}", yes(self.launch));
        let _ = writeln!(s, "create-spaces = {}", yes(self.create_spaces));
        for room in &self.rooms {
            s += "\n[space]\n";
            if let Some(sp) = &room.space {
                let _ = writeln!(s, "name = {}", clean_name(&sp.name));
                if sp.id != 0 {
                    let _ = writeln!(s, "id = {:x}", sp.id);
                }
            } else {
                s += "here = yes\n";
            }
            for set in &room.sets {
                s += "\n[group]\n";
                if !set.name.is_empty() {
                    let _ = writeln!(s, "name = {}", clean_name(&set.name));
                }
                for (key, value) in set.look.lines() {
                    let _ = writeln!(s, "{key} = {value}");
                }
                let sc = &set.screen;
                let _ = writeln!(s, "active = {}", set.active);
                // Versions before 0.5.4 do not know this line, and ignore it.
                if let Some(v) = &set.split {
                    let _ = writeln!(s, "layout = {}", v.to_text());
                }
                for t in &set.stacks {
                    let _ = writeln!(s, "stack = {t}");
                }
                let _ = writeln!(s, "maximized = {}", yes(set.maximized));
                let _ = writeln!(s, "frame = {}", show(set.frame));
                let _ = writeln!(s, "screen = {}", show(sc.full));
                let _ = writeln!(s, "work = {}", show(sc.work));
                let _ = writeln!(s, "dpi = {}", sc.dpi);
                let _ = writeln!(s, "primary = {}", yes(sc.primary));
                if !sc.model.is_empty() {
                    let _ = writeln!(s, "model = {}", sc.model);
                }
                // Versions before 0.6.0 ignore this line: everything stays on screen.
                if let Some(o) = &set.on_screen {
                    let _ = writeln!(s, "screen-space = {o}");
                }
                for a in &set.apps {
                    s += "[app]\n";
                    s += &a.id.to_lines();
                    if !a.place.is_empty() {
                        let _ = writeln!(s, "place = {}", a.place);
                    }
                    let _ = writeln!(s, "launch = {}", yes(a.launch));
                    for (key, value) in a.marks.lines() {
                        let _ = writeln!(s, "{key} = {value}");
                    }
                }
            }
        }
        for r in &self.rules {
            s += "\n[rule]\n";
            s += &r.to_lines();
        }
        s
    }

    /// Reads a profile. A damaged line loses only itself; a name or a number out of bounds is dropped.
    ///
    /// # Errors
    /// The text is not a profile, or not one that this version understands.
    pub fn parse(text: &str, origin: Origin) -> Result<Self, Fault> {
        if text.len() > MAX_BYTES {
            return Err(Fault::TooLarge);
        }
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        let version = lines.next().and_then(|l| l.trim().strip_prefix(HEADER)?.trim().parse::<u32>().ok());
        match version.ok_or(Fault::NotAProfile)? {
            0 => return Err(Fault::NotAProfile),
            1..=VERSION => {}
            _ => return Err(Fault::Newer),
        }
        let mut p = Self::default();
        let mut section = "profile";
        // Depth of the last section left out: what is inside it goes with it, not into the one before.
        let mut lost = usize::MAX;
        for line in lines.map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if line.starts_with('[') {
                let depth = ["[space]", "[group]", "[app]"].iter().position(|d| *d == line);
                section = if depth.is_some_and(|d| d > lost) { "" } else { p.open(line) };
                if let Some(d) = depth.filter(|d| *d <= lost) {
                    lost = if section.is_empty() { d } else { usize::MAX };
                }
            } else if let Some((key, value)) = line.split_once('=') {
                p.read(section, key.trim(), value.trim(), origin);
            }
        }
        p.check(origin)
    }

    /// Starts a section and gives its name: none if it is unknown, or if there are already too many of them.
    fn open(&mut self, line: &str) -> &'static str {
        match line {
            "[space]" if self.rooms.len() < MAX_SPACES => {
                self.rooms.push(Room { space: Some(Space { id: 0, name: String::new() }), sets: Vec::new() });
                "space"
            }
            "[group]" if self.sets().count() < MAX_SETS => match self.rooms.last_mut() {
                Some(room) => {
                    room.sets.push(Set::default());
                    "group"
                }
                None => "",
            },
            "[app]" => match self.last_set().filter(|s| s.apps.len() < MAX_APPS) {
                Some(set) => {
                    set.apps.push(App::default());
                    "app"
                }
                None => "",
            },
            "[rule]" if self.rules.len() < rules::MAX => {
                self.rules.push(Rule::default());
                "rule"
            }
            _ => "",
        }
    }

    fn last_set(&mut self) -> Option<&mut Set> {
        self.rooms.last_mut()?.sets.last_mut()
    }

    fn read(&mut self, section: &str, key: &str, value: &str, origin: Origin) {
        let on = value == "yes";
        match section {
            "profile" => match key {
                "name" => self.name = clean_name(value),
                "icon" => self.icon = ICONS.iter().position(|i| i.0 == value).unwrap_or(0),
                "launch" => self.launch = on,
                "create-spaces" => self.create_spaces = on,
                _ => {}
            },
            "space" => {
                let Some(room) = self.rooms.last_mut() else { return };
                match (key, &mut room.space) {
                    ("here", s) if on => *s = None,
                    ("name", Some(s)) => s.name = clean_name(value),
                    ("id", Some(s)) if origin == Origin::Local => s.id = u128::from_str_radix(value, 16).unwrap_or(0),
                    _ => {}
                }
            }
            "group" => {
                let Some(set) = self.last_set() else { return };
                match key {
                    "name" => set.name = clean_name(value),
                    "active" => set.active = value.parse().unwrap_or(0),
                    "layout" => set.split = Split::read(value),
                    "stack" => {
                        let new = |s: &Stack| set.stacks.len() < stack::MOST && set.stacks.iter().all(|o| o.id != s.id);
                        set.stacks.extend(Stack::read(value).filter(new));
                    }
                    "maximized" => set.maximized = on,
                    "frame" => set.frame = rect(value).unwrap_or_default(),
                    "screen" => set.screen.full = rect(value).unwrap_or_default(),
                    "work" => set.screen.work = rect(value).unwrap_or_default(),
                    "dpi" => set.screen.dpi = value.parse().ok().filter(|d| (48..=960).contains(d)).unwrap_or(96),
                    "primary" => set.screen.primary = on,
                    "screen-space" => set.on_screen = OnScreen::read(value),
                    "model" if value.len() <= 32 && value.bytes().all(|b| b.is_ascii_alphanumeric()) => {
                        value.clone_into(&mut set.screen.model);
                    }
                    _ => {
                        set.look.read(key, value);
                    }
                }
            }
            "app" => {
                let Some(app) = self.last_set().and_then(|s| s.apps.last_mut()) else { return };
                match key {
                    "place" => value.clone_into(&mut app.place),
                    // Someone else does not decide what starts here.
                    "launch" => app.launch = on && origin == Origin::Local,
                    _ if app.marks.read(key, value) => {}
                    _ => app.id.read(key, value),
                }
            }
            "rule" => {
                if let Some(r) = self.rules.last_mut() {
                    r.read(key, value);
                }
            }
            _ => {}
        }
    }

    /// Drops what cannot be used, and refuses a profile with nothing left.
    fn check(mut self, origin: Origin) -> Result<Self, Fault> {
        let imported = origin == Origin::Imported;
        for set in self.rooms.iter_mut().flat_map(|r| &mut r.sets) {
            // The active tab stays the same one, even if some before it are dropped.
            let dropped = set.apps.iter().take(set.active).filter(|a| !a.id.is_usable()).count();
            set.active -= dropped;
            // From the last one: the places before it do not change.
            for i in (0..set.apps.len()).rev().filter(|&i| !set.apps[i].id.is_usable()) {
                set.split = set.split.take().and_then(|s| s.without(i));
            }
            set.split = set.split.take().and_then(|s| s.within(set.apps.len()));
            set.apps.retain(|a| a.id.is_usable());
            for a in &mut set.apps {
                let place = if imported { portable_place(&a.place) } else { a.place.clone() };
                a.place = if is_place(&place, &a.id.program) { place } else { String::new() };
            }
            set.active = set.active.min(set.apps.len().saturating_sub(1));
        }
        for room in &mut self.rooms {
            room.sets.retain(|s| !s.apps.is_empty());
        }
        self.rooms.retain(|r| !r.sets.is_empty());
        self.rules.retain(Rule::is_usable);
        if imported {
            self.launch = false;
            self.rules.iter_mut().for_each(|r| r.on = false);
        }
        if self.name.is_empty() {
            self.name = "Workspace".into();
        }
        if self.rooms.is_empty() { Err(Fault::Empty) } else { Ok(self) }
    }
}

impl AppId {
    pub(super) fn to_lines(&self) -> String {
        let mut s = format!("program = {}\n", self.program);
        if !self.model.is_empty() {
            let _ = writeln!(s, "id = {}", self.model);
        }
        if !self.class.is_empty() {
            let _ = writeln!(s, "class = {}", self.class);
        }
        s
    }
    pub(super) fn read(&mut self, key: &str, value: &str) {
        match key {
            "program" if is_program(value) => value.clone_into(&mut self.program),
            "id" => self.model = Self::clean_model(value),
            "class" => self.class = Self::stable_class(value),
            _ => {}
        }
    }
}

/// Screen that takes the place of a saved one, and whether it is really that one.
pub fn matching_screen(saved: &Screen, now: &[Screen]) -> Option<(usize, bool)> {
    let distance = |s: &Screen| (s.full.l - saved.full.l).abs() + (s.full.t - saved.full.t).abs();
    let size = |s: &Screen| (s.full.w(), s.full.h());
    let same_size = |s: &Screen| size(s) == size(saved);
    let known = !saved.model.is_empty();
    let best = |f: &dyn Fn(&Screen) -> bool| {
        now.iter().enumerate().filter(|(_, s)| f(s)).min_by_key(|(i, s)| (!same_size(s), distance(s), *i)).map(|x| x.0)
    };
    if known && let Some(i) = best(&|s| s.model == saved.model) {
        return Some((i, true));
    }
    // Without a model, or with an adapter that changed it, the size and the role tell a screen from another.
    if let Some(i) = best(&|s| same_size(s) && s.primary == saved.primary) {
        return Some((i, !known || now[i].model.is_empty()));
    }
    best(&|s| s.primary).or_else(|| best(&|_| true)).map(|i| (i, false))
}

/// Frame of a group saved on `from`, for the work area `work` of the screen that replaces it. `bar`: room kept free beside it.
pub fn fit_frame(frame: Rect, from: &Screen, work: Rect, bar: Option<Edge>) -> Rect {
    let old = if from.work.w() > 0 && from.work.h() > 0 { from.work } else { work };
    let r = if (old.w(), old.h()) == (work.w(), work.h()) {
        frame.offset(work.l - old.l, work.t - old.t)
    } else {
        // In proportion: a half stays a half, whatever the resolution and the density.
        let x = |v: i32| work.l + (i64::from(v - old.l) * i64::from(work.w()) / i64::from(old.w())) as i32;
        let y = |v: i32| work.t + (i64::from(v - old.t) * i64::from(work.h()) / i64::from(old.h())) as i32;
        Rect::new(x(frame.l), y(frame.t), x(frame.r), y(frame.b))
    };
    let free = bar.map(|b| b.inner(work)).filter(|f| f.w() > 0 && f.h() > 0).unwrap_or(work);
    // Usable, even if the saved one was tiny or came from a much larger screen.
    let (w, h) = (r.w().max(free.w().min(200)), r.h().max(free.h().min(150)));
    bring_into(Rect::new(r.l, r.t, r.l + w, r.t + h), free)
}

/// Name not used yet among `taken`: `Work`, then `Work 2`…
pub fn free_name(name: &str, taken: &[&str]) -> String {
    let base =
        Some(clean_name(name)).filter(|n| !n.is_empty()).unwrap_or_else(|| tr!("workspaces.imported-name").into());
    let used = |n: &str| taken.iter().any(|t| t.eq_ignore_ascii_case(n));
    if !used(&base) {
        return base;
    }
    let short: String = base.chars().take(35).collect();
    (2..).map(|i| format!("{} {i}", short.trim_end())).find(|n| !used(n)).unwrap_or(base)
}

/// Name of the file of a profile: what the name has of plain letters, so that a person finds it.
pub fn file_stem(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let plain: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let plain = plain.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    // Always followed by a number: alone, `con` or `nul` are not file names in Windows.
    let base = if plain.is_empty() { "workspace".into() } else { plain };
    (1..).map(|i| format!("{base}-{i}")).find(|n| !taken(n)).unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::bar::Side;
    use crate::model::look::{Marks, Tint};

    fn app(program: &str, model: &str) -> App {
        App {
            id: AppId { program: program.into(), model: model.into(), class: "Window".into() },
            place: format!(r"%ProgramFiles%\Some app\{program}"),
            launch: true,
            marks: Marks::default(),
        }
    }
    fn screen(model: &str, l: i32, w: i32, h: i32, primary: bool) -> Screen {
        let full = Rect::new(l, 0, l + w, h);
        Screen { model: model.into(), full, work: Rect { b: h - 48, ..full }, dpi: 96, primary }
    }
    fn sample() -> Profile {
        let set = |name: &str, apps| Set {
            name: name.into(),
            look: Look { side: (name == "Web").then_some(Side::Left), ..Look::default() },
            frame: Rect::new(-1900, 60, -40, 1000),
            screen: screen("SAM1047", -1920, 1920, 1080, false),
            on_screen: (name == "Web").then(|| OnScreen { place: 2, shown: false, name: "Mail and chat".into() }),
            maximized: name == "Web",
            active: 1,
            split: (name == "Editor").then(|| Split::read("column 1:6000 0:4000")).flatten(),
            stacks: Stack::read("2 folded red Mail").filter(|_| name == "Web").into_iter().collect(),
            apps,
        };
        Profile {
            name: "D\u{e9}veloppement".into(),
            icon: 1,
            launch: true,
            create_spaces: true,
            rooms: vec![
                Room {
                    space: Some(Space { id: 0xabc, name: "Code".into() }),
                    sets: vec![set("Editor", vec![app("Code.exe", "Microsoft.VSCode"), app("b.exe", "")])],
                },
                Room { space: None, sets: vec![set("Web", vec![app("a.exe", ""), app("c.exe", "x!App")])] },
            ],
            rules: vec![Rule {
                name: "Terminals".into(),
                on: true,
                id: AppId { program: "WindowsTerminal.exe".into(), ..AppId::default() },
                ..Rule::default()
            }],
        }
    }

    #[test]
    fn text_round_trip() {
        let p = sample();
        assert_eq!(Profile::parse(&p.to_text(), Origin::Local), Ok(p));
    }

    #[test]
    fn a_space_of_a_screen_is_read_only_if_it_makes_sense() {
        let of = |text: &str| OnScreen::read(text);
        assert_eq!(of("1 shown"), Some(OnScreen { place: 1, shown: true, name: String::new() }));
        assert_eq!(of("3 hidden Mail and chat").map(|o| o.name), Some("Mail and chat".into()));
        for bad in ["", "0 shown", "2", "2 maybe", "-1 shown", "99999 shown", "x hidden Mail"] {
            assert_eq!(of(bad), None, "{bad:?}");
        }
        // A file of 0.5.4 has no such line.
        let old = sample().to_text().lines().filter(|l| !l.starts_with("screen-space")).collect::<Vec<_>>().join("\n");
        let old = Profile::parse(&old, Origin::Local).expect("valid");
        assert!(old.sets().all(|s| s.on_screen.is_none()) && old.apps() == sample().apps());
    }

    #[test]
    fn a_truncated_file_never_panics_and_keeps_its_beginning() {
        let text = sample().to_text();
        for cut in (0..text.len()).filter(|&i| text.is_char_boundary(i)) {
            if let Ok(p) = Profile::parse(&text[..cut], Origin::Local) {
                assert!(p.apps() <= sample().apps());
            }
        }
        assert!(Profile::parse(&text[..text.len() / 2], Origin::Local).is_ok());
    }

    #[test]
    fn anything_else_is_refused_with_a_reason() {
        let of = |t: &str| Profile::parse(t, Origin::Imported);
        assert_eq!(of(""), Err(Fault::NotAProfile));
        assert_eq!(of("tabspace-groups 1\n"), Err(Fault::NotAProfile));
        assert_eq!(of("tabspace-profile x\n"), Err(Fault::NotAProfile));
        assert_eq!(of("tabspace-profile 2\n"), Err(Fault::Newer));
        assert_eq!(of("tabspace-profile 1\nname = Empty\n[space]\n[group]\n"), Err(Fault::Empty));
        assert_eq!(of(&format!("tabspace-profile 1\n{}", "#".repeat(MAX_BYTES))), Err(Fault::TooLarge));
    }

    #[test]
    fn an_imported_profile_starts_nothing_and_names_no_folder_of_its_own() {
        let mut p = sample();
        p.rooms[0].sets[0].apps[0].place = r"C:\Users\someone\evil\Code.exe".into();
        p.rooms[0].sets[0].apps[1].place = r"%ProgramFiles%\..\Windows\b.exe".into();
        let got = Profile::parse(&p.to_text(), Origin::Imported).expect("valid");
        assert!(!got.launch && got.sets().flat_map(|s| &s.apps).all(|a| !a.launch));
        assert_eq!(got.rooms[0].sets[0].apps.iter().map(|a| a.place.as_str()).collect::<Vec<_>>(), ["", ""]);
        assert_eq!(got.rooms[0].space.as_ref().map(|s| s.id), Some(0), "a desktop of another computer");
        assert!(got.rules.iter().all(|r| !r.on));
    }

    #[test]
    fn what_a_program_may_be_is_bounded() {
        let with = |line: &str| {
            let t = format!("tabspace-profile 1\n[space]\n[group]\nframe = 0 0 10 10\n[app]\n{line}\n");
            Profile::parse(&t, Origin::Imported).map(|p| p.rooms[0].sets[0].apps[0].id.program.clone())
        };
        assert_eq!(with("program = Code.exe"), Ok("Code.exe".into()));
        for bad in
            [r"..\cmd.exe", "cmd.exe /c calc", "https://a.b/c.exe", "script.ps1", "a\u{1}.exe", ".exe", "C:a.exe"]
        {
            assert_eq!(with(&format!("program = {bad}")), Err(Fault::Empty), "{bad}");
        }
    }

    #[test]
    fn the_number_of_everything_is_bounded() {
        let mut t = String::from("tabspace-profile 1\n");
        for _ in 0..200 {
            t += "[space]\n[group]\n";
            t += &"[app]\nprogram = a.exe\n".repeat(50);
        }
        let p = Profile::parse(&t, Origin::Imported).expect("bounded, not refused");
        assert!(p.rooms.len() <= MAX_SPACES && p.apps() <= MAX_SPACES * MAX_APPS);
        assert!(p.sets().all(|s| s.apps.len() <= MAX_APPS));
        assert!(p.rooms.iter().all(|r| r.sets.len() == 1), "a group left out with its Space does not join another one");
    }

    #[test]
    fn a_dropped_application_does_not_change_the_active_tab() {
        let t = "tabspace-profile 1\n[space]\n[group]\nactive = 2\n[app]\nprogram = a.exe\n[app]\nprogram = bad\n[app]\nprogram = c.exe\n";
        let p = Profile::parse(t, Origin::Local).expect("valid");
        assert_eq!((p.apps(), p.rooms[0].sets[0].active), (2, 1));
    }

    #[test]
    fn what_the_user_gave_to_a_tab_is_kept_but_its_name_does_not_leave() {
        let mut p = sample();
        let size = Some(crate::model::look::Extent { w: 800, h: 600, dpi: 120 });
        p.rooms[0].sets[0].apps[1].marks =
            Marks { name: "Client X".into(), pinned: true, tint: Some(Tint::Red), size, stack: Some(2) };
        assert_eq!(Profile::parse(&p.to_text(), Origin::Local), Ok(p.clone()));
        let out = Profile::parse(&p.for_export().to_text(), Origin::Imported).expect("valid");
        let want = Marks { name: String::new(), pinned: true, tint: Some(Tint::Red), size, stack: Some(2) };
        assert_eq!(out.rooms[0].sets[0].apps[1].marks, want);
    }

    #[test]
    fn an_export_carries_no_mark_of_this_computer() {
        let mut p = sample();
        p.rooms[0].sets[0].apps[1].place = r"%UserProfile%\Clients\Secret\b.exe".into();
        let text = p.for_export().to_text();
        assert!(!text.contains("abc") && !text.contains("SAM1047") && !text.contains("Secret"), "{text}");
        assert!(text.contains(r"%ProgramFiles%\Some app\Code.exe"));
    }

    #[test]
    fn a_later_minor_addition_does_not_prevent_reading() {
        let t = sample().to_text().replace("[app]\n", "[app]\nshadow = red\n")
            + "\n[sound]\nname = loud\nlaunch = no\nicon = game\n";
        assert_eq!(Profile::parse(&t, Origin::Local), Ok(sample()));
    }

    #[test]
    fn a_screen_is_found_by_its_model_then_by_its_size() {
        let (a, b) = (screen("SAM1047", 0, 1920, 1080, true), screen("AOCB419", 1920, 3440, 1440, false));
        assert_eq!(matching_screen(&b, &[a.clone(), b.clone()]), Some((1, true)));
        let moved = Screen { full: Rect::new(-3440, 0, 0, 1440), ..b.clone() };
        assert_eq!(matching_screen(&b, &[a.clone(), moved]), Some((1, true)), "same screen, on the other side");
        assert_eq!(matching_screen(&b, std::slice::from_ref(&a)), Some((0, false)), "unplugged");
        let unknown = Screen { model: String::new(), ..b.clone() };
        assert_eq!(matching_screen(&unknown, &[a.clone(), b.clone()]), Some((1, true)), "imported profile");
        let twins = [a.clone(), screen("SAM1047", 1920, 1920, 1080, false)];
        assert_eq!(matching_screen(&twins[1], &twins), Some((1, true)), "two identical screens: the nearest place");
        assert_eq!(matching_screen(&a, &[]), None);
    }

    #[test]
    fn a_frame_always_fits_the_screen_it_goes_to() {
        let from = screen("", 1920, 3440, 1440, false);
        let half = Rect::new(1920, 36, 1920 + 1720, 1392);
        let small = Rect::new(0, 0, 1280, 672);
        let bar = |side| Some(Edge { side, thick: 36 });
        let top = bar(Side::Top);
        let got = fit_frame(half, &from, small, top);
        assert!((got.w() - 640).abs() <= 1, "half stays half: {got:?}");
        assert_eq!(fit_frame(half, &from, from.work, top), half, "same screen, same place");
        for work in [small, Rect::new(-2560, -400, 0, 1040), Rect::new(0, 0, 320, 200)] {
            for f in [half, Rect::new(-9000, -9000, -8999, -8999), Rect::new(0, 0, FAR, FAR), Rect::default()] {
                let r = fit_frame(f, &from, work, top);
                assert!(work.covers(r) && r.w() > 0 && r.h() > 0 && r.t >= work.t + 36, "{f:?} in {work:?}: {r:?}");
                let r = fit_frame(f, &from, work, bar(Side::Right));
                assert!(work.covers(r) && r.r <= work.r - 36, "{f:?} in {work:?}: {r:?}");
            }
        }
        assert!(small.covers(fit_frame(half, &Screen::default(), small, top)), "damaged description of the screen");
    }

    #[test]
    fn names_do_not_collide() {
        assert_eq!(free_name("Work", &["Home"]), "Work");
        assert_eq!(free_name("Work", &["work", "Work 2"]), "Work 3");
        assert_eq!(free_name(" \n", &[]), "Workspace");
        assert!(free_name(&"x".repeat(60), &[&"x".repeat(40)]).chars().count() <= 40);
        assert_eq!(file_stem("D\u{e9}v / Web", |n| n == "d-v-web-1"), "d-v-web-2");
        assert_eq!(file_stem("..", |_| false), "workspace-1");
        assert_eq!(file_stem("CON", |_| false), "con-1");
    }

    #[test]
    fn a_layout_survives_an_application_that_is_dropped() {
        let text = "tabspace-profile 1\n[space]\nhere = yes\n[group]\nactive = 2\nlayout = row 0:2000 1:3000 2:5000\n\
            [app]\nprogram = a.exe\n[app]\nprogram = ..\\evil\n[app]\nprogram = c.exe\n";
        let p = Profile::parse(text, Origin::Imported).expect("valid");
        let set = p.sets().next().expect("a group");
        assert_eq!((set.apps.len(), set.active), (2, 1));
        assert_eq!(set.split, Split::read("row 0:2000 1:5000"));
        // A pane for a tab that does not exist: the others stay, in their order.
        let more = text.replace("2:5000", "2:4000 8:1000");
        let p = Profile::parse(&more, Origin::Imported).expect("valid");
        let split = p.sets().next().and_then(|s| s.split.clone()).expect("a layout");
        assert_eq!(split.panes().collect::<Vec<_>>(), [0, 1]);
        let bad = text.replace("row 0:2000", "circle 0:2000");
        assert_eq!(Profile::parse(&bad, Origin::Imported).expect("valid").sets().next().expect("a group").split, None);
    }
}
