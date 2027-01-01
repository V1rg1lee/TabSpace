//! Settings: a `key = value` text file, readable and editable by hand.

use crate::model::bar::{BarSize, Hiding, Side, Stance};
use crate::model::bar_theme::{BarTheme, PRESETS, SavedTheme};
use crate::model::command::{ALL, Arg, Call, Command, Id};
use crate::model::gesture::Care as Straight;
use crate::model::input::{Binding, Held, Kind, Quiet, Trigger};
use crate::model::look::{HIDINGS, Look, SIDES, SIZES, Tint, name_of as name, named};
use crate::model::shortcut::Shortcut;
use crate::model::tabs::Ends;
use crate::model::text::is_code;

/// Colors of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// Where the cross that closes a tab is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CloseButton {
    /// On the active tab, and on the one under the pointer.
    #[default]
    Active,
    /// Only on the tab under the pointer.
    Hover,
    Never,
}

/// Width of a bar on the side, in logical pixels.
const COLUMN: std::ops::RangeInclusive<i32> = 120..=400;

/// What becomes of a remembered group when TabSpace starts again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Regroup {
    /// Same windows, or failing that a window of the same application (after a restart of the computer).
    #[default]
    Applications,
    /// Only if the original windows are still open.
    SameWindows,
    Never,
}

/// Screen where Mission Control opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    /// That of the pointer.
    #[default]
    Pointer,
    /// That of the window in use.
    Active,
}

/// Screens whose corners and edges are looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screens {
    #[default]
    All,
    /// Only the main one, which has the clock.
    Main,
}

/// Time to rest in a corner, in milliseconds. Less would start things on the way to a button.
const DELAY: std::ops::RangeInclusive<u32> = 150..=3000;
/// Length of a gesture, in logical pixels.
const DISTANCE: std::ops::RangeInclusive<i32> = 30..=600;
const GESTURE_TIME: std::ops::RangeInclusive<u32> = 1000..=10_000;

/// Screen that a command about the Spaces of a screen is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Aimed {
    #[default]
    Pointer,
    /// That of the window in use.
    Active,
    Main,
}

/// Spaces of each screen, made by TabSpace inside one desktop of Windows. Off until the user turns them on.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScreenSpaces {
    pub on: bool,
    /// The windows outside any group belong to them too. Otherwise, only those that the user puts there.
    pub every_window: bool,
    pub aimed: Aimed,
    /// The Spaces of a screen go back there as soon as it returns, without asking.
    pub go_back: bool,
    /// Names of executables whose windows stay whatever the Space, in lower case, sorted.
    apart: Vec<String>,
    /// Those whose full screen has a Space of its own. The same form.
    full: Vec<String>,
}

fn list_exe(list: &mut Vec<String>, path: &str, on: bool) {
    let n = exe_name(path);
    match list.binary_search(&n) {
        Err(at) if on && !n.is_empty() => list.insert(at, n),
        Ok(at) if !on => _ = list.remove(at),
        _ => {}
    }
}

impl ScreenSpaces {
    pub fn full(&self) -> &[String] {
        &self.full
    }
    pub fn gives_full(&self, path: &str) -> bool {
        self.full.contains(&exe_name(path))
    }
    pub fn give_full(&mut self, path: &str, on: bool) {
        list_exe(&mut self.full, path, on);
    }
    pub fn apart(&self) -> &[String] {
        &self.apart
    }
    pub fn leaves(&self, path: &str) -> bool {
        self.apart.contains(&exe_name(path))
    }
    pub fn leave(&mut self, path: &str, on: bool) {
        list_exe(&mut self.apart, path, on);
    }
}

/// What the mouse may start. All of it is off until the user turns it on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inputs {
    pub corners: bool,
    pub corner_delay: u32,
    /// Keys to hold for a corner to do something.
    pub corner_keys: Held,
    pub edges: bool,
    pub edge_keys: Held,
    /// Corners and edges.
    pub screens: Screens,
    /// Shortcut held during a gesture. Without one, there is no gesture.
    pub gesture_keys: Option<Shortcut>,
    pub gesture_distance: i32,
    /// How straight each movement must be.
    pub gesture_care: Straight,
    /// Time after which a gesture is given up, in milliseconds.
    pub gesture_time: u32,
}

impl Default for Inputs {
    fn default() -> Self {
        Self {
            corners: false,
            corner_delay: 400,
            corner_keys: Held::default(),
            edges: false,
            edge_keys: Held::default(),
            screens: Screens::default(),
            gesture_keys: None,
            gesture_distance: 80,
            gesture_care: Straight::default(),
            gesture_time: 4000,
        }
    }
}

/// Something said only once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tip {
    /// What TabSpace is for: said at the very first start.
    Welcome,
    /// TabSpace was never tried on this Windows.
    Windows,
    /// What to do with a group: said beside the first one.
    Group,
    /// Groups came back by themselves at startup.
    Restored,
}
const TIPS: [(&str, Tip); 4] =
    [("welcome", Tip::Welcome), ("windows", Tip::Windows), ("group", Tip::Group), ("restored", Tip::Restored)];

/// Complete settings. Unknown lines are kept as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub palette: Option<BarTheme>,
    pub saved_themes: Vec<SavedTheme>,
    pub bar: BarSize,
    /// Where the bars stand, unless their group says otherwise.
    pub side: Side,
    pub hiding: Hiding,
    /// Width of the bars on the sides, in logical pixels.
    pub column: i32,
    pub close_button: CloseButton,
    pub group_close: bool,
    pub native_snap: bool,
    pub maximize_new: bool,
    /// In a new group, the windows of an application stand side by side.
    pub sort_new: bool,
    /// The tabs that are not shown wait outside the screens: Windows draws one shadow per window, and they add up.
    pub one_shadow: bool,
    /// Things released on the tab of a folder go into it.
    pub file_drops: bool,
    /// Each tab keeps its own size: the group takes the size of the one that is shown.
    pub own_sizes: bool,
    tips: Vec<Tip>,
    pub layouts: Vec<super::zones::Layout>,
    pub regroup: Regroup,
    pub hotkeys: bool,
    /// Shortcuts of the commands that have a line of their own, in the order of [`ALL`].
    shortcuts: Vec<(Id, Option<Shortcut>)>,
    /// Everything else that starts a command.
    bindings: Vec<Binding>,
    /// Keys that, held with a digit from 1 to 9, go to that tab. Kept as the shortcut of tab 1.
    tab_keys: Option<Shortcut>,
    /// What the next tab is, once at the last one.
    pub ends: Ends,
    /// Go to the other Space with a group that is moved there.
    pub follow: bool,
    /// Send the groups restored at startup back to the Space where they were.
    pub to_spaces: bool,
    /// Preview of a tab when the pointer rests on it.
    pub previews: bool,
    pub screen: Screen,
    /// Short transitions in Mission Control. Those of Windows must be on too.
    pub animations: bool,
    pub inputs: Inputs,
    pub screens: ScreenSpaces,
    /// Applications left alone by some kinds of input, sorted by name.
    quiet: Vec<Quiet>,
    /// The palette remembers the commands last used, by name only.
    pub recent: bool,
    /// The switcher shows every Space, not only the one on screen.
    pub switch_all: bool,
    /// The switcher shows what the windows look like now.
    pub switch_images: bool,
    /// Alt+Tab opens the switcher instead of the one of Windows. This needs a hook of the keyboard.
    pub alt_tab: bool,
    /// A group has one button in the taskbar, unless its look says otherwise.
    pub taskbar: bool,
    /// Names of executables in lower case, sorted.
    excluded: Vec<String>,
    /// `en`, `system`, or the code of a language file.
    pub language: String,
    /// Colors of the tabs of an application, by name of executable in lower case, sorted.
    tints: Vec<(String, Tint)>,
    unknown: Vec<String>,
}

/// Who has a shortcut in TabSpace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Use {
    Command(Call),
    TabNumber(u16),
    Gestures,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::default(),
            palette: None,
            saved_themes: Vec::new(),
            bar: BarSize::default(),
            side: Side::default(),
            hiding: Hiding::default(),
            column: 200,
            close_button: CloseButton::default(),
            group_close: true,
            native_snap: true,
            maximize_new: false,
            sort_new: true,
            one_shadow: true,
            file_drops: true,
            own_sizes: false,
            tips: Vec::new(),
            layouts: Vec::new(),
            regroup: Regroup::default(),
            hotkeys: true,
            shortcuts: keyed().map(|(c, _)| (c.id, Shortcut::parse(c.shortcut))).collect(),
            bindings: Vec::new(),
            tab_keys: None,
            ends: Ends::default(),
            follow: false,
            to_spaces: false,
            previews: true,
            screen: Screen::default(),
            animations: true,
            inputs: Inputs::default(),
            screens: ScreenSpaces::default(),
            quiet: Vec::new(),
            recent: true,
            switch_all: false,
            switch_images: true,
            alt_tab: false,
            taskbar: false,
            excluded: Vec::new(),
            language: "en".into(),
            tints: Vec::new(),
            unknown: Vec::new(),
        }
    }
}

/// Commands whose shortcut has a line of its own, and the name of this line. All but one are those of 0.5.1.
fn keyed() -> impl Iterator<Item = (&'static Command, &'static str)> {
    ALL.iter().filter_map(|c| Some((c, c.key?)))
}

/// Name of an executable in lower case, from a full path or a simple name.
pub(crate) fn exe_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).trim().to_lowercase()
}

pub const THEMES: [(&str, ThemeChoice); 3] =
    [("system", ThemeChoice::System), ("light", ThemeChoice::Light), ("dark", ThemeChoice::Dark)];
const CLOSE_BUTTONS: [(&str, CloseButton); 3] =
    [("active", CloseButton::Active), ("hover", CloseButton::Hover), ("never", CloseButton::Never)];
const REGROUPS: [(&str, Regroup); 3] =
    [("applications", Regroup::Applications), ("same-windows", Regroup::SameWindows), ("no", Regroup::Never)];
const ENDS: [(&str, Ends); 2] = [("yes", Ends::Wrap), ("no", Ends::Stop)];
const SCREENS: [(&str, Screen); 2] = [("pointer", Screen::Pointer), ("active-window", Screen::Active)];
const AIMED: [(&str, Aimed); 3] =
    [("pointer", Aimed::Pointer), ("active-window", Aimed::Active), ("main", Aimed::Main)];
const TAKEN: [(&str, bool); 2] = [("all", true), ("chosen", false)];
const SCREENS_USED: [(&str, Screens); 2] = [("all", Screens::All), ("main", Screens::Main)];
const GROUP_SIZES: [(&str, bool); 2] = [("original", false), ("maximized", true)];
const GROUP_ORDERS: [(&str, bool); 2] = [("application", true), ("chosen", false)];
const SNAP_PICKERS: [(&str, bool); 2] = [("windows", true), ("tabspace", false)];
const SWITCH: [(&str, bool); 2] = [("yes", true), ("no", false)];
const REACH: [(&str, bool); 2] = [("all", true), ("current", false)];
/// Commands that came with a shortcut after 0.5.1, when files were already written.
const NEWCOMERS: [Id; 2] = [Id::Palette, Id::Switcher];

/// Words of version 0.1.0, still understood so that existing files keep their meaning. Never written.
const OLD_WORDS: [(&str, &str); 8] = [
    ("systeme", "system"),
    ("clair", "light"),
    ("sombre", "dark"),
    ("normale", "normal"),
    ("compacte", "compact"),
    ("memes-fenetres", "same-windows"),
    ("oui", "yes"),
    ("non", "no"),
];
const OLD_KEYS: [(&str, &str); 4] =
    [("barre", "bar"), ("regrouper", "regroup"), ("raccourcis", "hotkeys"), ("exclure", "exclude")];

/// Current name of a key or a word of version 0.1.0; any other text is returned as it is.
fn current<'a>(table: &[(&str, &'static str)], word: &'a str) -> &'a str {
    table.iter().find(|(old, _)| *old == word).map_or(word, |(_, new)| new)
}

fn read<T: Copy>(table: &[(&str, T)], word: &str, into: &mut T) -> bool {
    let found = named(table, word);
    if let Some(v) = found {
        *into = v;
    }
    found.is_some()
}

/// Takes a value that may be refused.
fn take<T>(new: Option<T>, into: &mut T) -> bool {
    let ok = new.is_some();
    if let Some(v) = new {
        *into = v;
    }
    ok
}

impl Settings {
    /// Shift temporarily switches to the other picker without changing the saved preference.
    pub fn use_native_snap(&self, shift: bool) -> bool {
        self.native_snap != shift
    }

    pub fn has_seen(&self, tip: Tip) -> bool {
        self.tips.contains(&tip)
    }
    pub fn see(&mut self, tip: Tip) {
        if !self.has_seen(tip) {
            self.tips.push(tip);
            // One order, so that equal settings stay equal once saved and read back.
            self.tips.sort_by_key(|&t| TIPS.iter().position(|x| x.1 == t));
        }
    }
    fn tips_seen(&self) -> String {
        let seen: Vec<&str> = TIPS.iter().filter(|t| self.has_seen(t.1)).map(|t| t.0).collect();
        if seen.is_empty() { "none".into() } else { seen.join(" ") }
    }

    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        let mut said: Vec<Id> = Vec::new();
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').map_or((line, ""), |(k, v)| (k.trim(), v.trim()));
            let (key, word) = (key.to_lowercase(), value.to_lowercase());
            let word = current(&OLD_WORDS, &word);
            let known = match current(&OLD_KEYS, &key) {
                "theme" => read(&THEMES, word, &mut s.theme),
                "language" => {
                    let ok = value == "system" || is_code(value);
                    if ok {
                        value.clone_into(&mut s.language);
                    }
                    ok
                }
                "bar" => read(&SIZES, word, &mut s.bar),
                "bar-side" => read(&SIDES, word, &mut s.side),
                "bar-hide" => read(&HIDINGS, word, &mut s.hiding),
                "bar-width" => {
                    let width = word.parse().ok().filter(|w| COLUMN.contains(w));
                    s.column = width.unwrap_or(s.column);
                    width.is_some()
                }
                "group-close-button" => read(&SWITCH, word, &mut s.group_close),
                "saved-theme" => value.split_once(' ').is_some_and(|(rgb, name)| {
                    let Some(palette) = BarTheme::parse(rgb) else {
                        return false;
                    };
                    s.add_theme(SavedTheme { name: name.into(), palette })
                }),
                "bar-theme" => BarTheme::parse(word).map(|p| s.palette = Some(p)).is_some(),
                "snap-layout" if s.layouts.len() < super::zones::MAX_LAYOUTS => {
                    super::zones::Layout::parse(word).map(|layout| s.layouts.push(layout)).is_some()
                }
                "new-group-size" => read(&GROUP_SIZES, word, &mut s.maximize_new),
                "new-group-order" => read(&GROUP_ORDERS, word, &mut s.sort_new),
                "one-shadow" => read(&SWITCH, word, &mut s.one_shadow),
                "folder-drops" => read(&SWITCH, word, &mut s.file_drops),
                "own-sizes" => read(&SWITCH, word, &mut s.own_sizes),
                "tips-seen" => word.split_whitespace().filter(|w| *w != "none").fold(true, |ok, w| {
                    let tip = named(&TIPS, w);
                    tip.into_iter().for_each(|t| s.see(t));
                    ok && tip.is_some()
                }),
                "snap-picker" => read(&SNAP_PICKERS, word, &mut s.native_snap),
                "close-button" => read(&CLOSE_BUTTONS, word, &mut s.close_button),
                "tab-keys" => {
                    let keys = Shortcut::parse(&format!("{word}+1"));
                    if keys.is_some() || word == "none" {
                        s.tab_keys = keys;
                    }
                    keys.is_some() || word == "none"
                }
                "color" => match value.rsplit_once(' ').map(|(app, t)| (app, Tint::parse(&t.to_lowercase()))) {
                    Some((app, Some(t))) => {
                        s.set_app_tint(app, Some(t));
                        true
                    }
                    _ => false,
                },
                "regroup" => read(&REGROUPS, word, &mut s.regroup),
                "hotkeys" => read(&SWITCH, word, &mut s.hotkeys),
                "previews" => read(&SWITCH, word, &mut s.previews),
                "mission-control-screen" => read(&SCREENS, word, &mut s.screen),
                "animations" => read(&SWITCH, word, &mut s.animations),
                "wrap" => read(&ENDS, word, &mut s.ends),
                "follow-moved-group" => read(&SWITCH, word, &mut s.follow),
                "restore-spaces" => read(&SWITCH, word, &mut s.to_spaces),
                "exclude" if !word.is_empty() => {
                    s.exclude(value);
                    true
                }
                "bind" => Binding::parse(value).map(|b| s.bind(b)).is_some(),
                "corners" => read(&SWITCH, word, &mut s.inputs.corners),
                "corner-delay" => take(word.parse().ok().filter(|d| DELAY.contains(d)), &mut s.inputs.corner_delay),
                "corner-keys" => take(Held::parse(word), &mut s.inputs.corner_keys),
                "edges" => read(&SWITCH, word, &mut s.inputs.edges),
                "edge-keys" => take(Held::parse(word), &mut s.inputs.edge_keys),
                "corner-screens" => read(&SCREENS_USED, word, &mut s.inputs.screens),
                "gesture-keys" => {
                    let keys = Shortcut::parse(word);
                    take((keys.is_some() || word == "none").then_some(keys), &mut s.inputs.gesture_keys)
                }
                "gesture-distance" => {
                    take(word.parse().ok().filter(|d| DISTANCE.contains(d)), &mut s.inputs.gesture_distance)
                }
                "gesture-straightness" => read(&Straight::ALL, word, &mut s.inputs.gesture_care),
                "gesture-time" => {
                    take(word.parse().ok().filter(|t| GESTURE_TIME.contains(t)), &mut s.inputs.gesture_time)
                }
                "screen-spaces" => read(&SWITCH, word, &mut s.screens.on),
                "screen-spaces-windows" => read(&TAKEN, word, &mut s.screens.every_window),
                "screen-spaces-target" => read(&AIMED, word, &mut s.screens.aimed),
                "screen-spaces-go-back" => read(&SWITCH, word, &mut s.screens.go_back),
                "screen-spaces-leave" if !word.is_empty() => {
                    s.screens.leave(value, true);
                    true
                }
                "screen-spaces-full" if !word.is_empty() => {
                    s.screens.give_full(value, true);
                    true
                }
                "quiet" => Quiet::parse(value).map(|q| s.set_quiet(q)).is_some(),
                "recent-commands" => read(&SWITCH, word, &mut s.recent),
                "switcher-spaces" => read(&REACH, word, &mut s.switch_all),
                "switcher-previews" => read(&SWITCH, word, &mut s.switch_images),
                "alt-tab" => read(&SWITCH, word, &mut s.alt_tab),
                "taskbar-groups" => read(&SWITCH, word, &mut s.taskbar),
                name => {
                    said.extend(NEWCOMERS.into_iter().filter(|id| id.get().key == Some(name)));
                    s.set_shortcut(name, word)
                }
            };
            if !known {
                s.unknown.push(line.to_owned());
            }
        }
        // A file of an earlier version says nothing about these. What the user chose keeps its keys.
        for id in NEWCOMERS.into_iter().filter(|id| !said.contains(id)) {
            if s.shortcut(id).is_some_and(|k| s.used_by(k).len() > 1) {
                s.assign(&id.into(), None);
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let i = &self.inputs;
        let mut t = format!(
            "# TabSpace settings. Read at startup.\n\
             # language: en, system, or the name of a file of the folder locales, such as fr\nlanguage = {}\n\
             # theme: system, light, dark\ntheme = {}\n\
             # bar: normal, compact, icons\nbar = {}\n\
             # bar-side: top, bottom, left, right. A group may have its own\nbar-side = {}\n\
             # bar-hide: never, always. Hidden, a bar leaves a thin line that shows it under the pointer\nbar-hide = {}\n\
             # bar-width of the bars on the left or on the right, from 120 to 400\nbar-width = {}\n\
             # close-button on the tabs: active (and under the pointer), hover, never\nclose-button = {}\n\
             group-close-button = {}\n\
             # new-group-size: original, maximized\nnew-group-size = {}\n\
             # new-group-order: application (its windows side by side), chosen (as they were picked)\nnew-group-order = {}\n\
             # one-shadow: the tabs that are not shown wait outside the screens\none-shadow = {}\n\
             # folder-drops: what is released on the tab of a folder goes into it\nfolder-drops = {}\n\
             # own-sizes: each tab keeps its own size, and the group takes the one of the tab shown\nown-sizes = {}\n\
             # tips-seen, not to be said again: welcome windows group restored, or none\ntips-seen = {}\n\
             # snap-picker on maximize hover: windows, tabspace\nsnap-picker = {}\n\
             # regroup at startup: applications, same-windows, no\nregroup = {}\n\
             hotkeys = {}\n\
             # wrap: the first tab comes after the last one\nwrap = {}\n\
             # follow-moved-group: go to the Space where a group is moved\nfollow-moved-group = {}\n\
             # restore-spaces at startup: a restored group goes back to its Space, if it still exists\n\
             restore-spaces = {}\n\
             # previews: a tab shows its window when the pointer rests on it\npreviews = {}\n\
             # mission-control-screen: pointer, active-window\nmission-control-screen = {}\n\
             # animations in Mission Control: yes, no\nanimations = {}\n\
             # Shortcuts, such as Ctrl+Alt+Right or Win+F6, or none. They need Ctrl, Alt or Win, or a key from F1 to F24.\n\
             {}\
             # tab-keys, such as Ctrl+Win: held with a digit from 1 to 9, they go to that tab. Or none\ntab-keys = {}\n\
             # One line `bind = Ctrl+Alt+F5 workspaces.restore coding-1` per other shortcut: `tabspace-cli command list` gives\n\
             # the commands. Instead of keys: corner-top-left, wheel-left-up (wheel on the left edge), gesture-right,\n\
             # gesture-down-right (several movements, four at most)\n\
             # corners of the screen: yes, no\ncorners = {}\n\
             # corner-delay, in milliseconds, from 150 to 3000\ncorner-delay = {}\n\
             # corner-keys to hold, such as Ctrl, or none\ncorner-keys = {}\n\
             # edges of the screen, with the wheel: yes, no\nedges = {}\n\
             edge-keys = {}\n\
             # corner-screens, for the corners and the edges: all, main\ncorner-screens = {}\n\
             # gesture-keys: shortcut to hold while the mouse moves, or none\ngesture-keys = {}\n\
             # gesture-distance, from 30 to 600\ngesture-distance = {}\n\
             # gesture-straightness: loose, normal or strict\ngesture-straightness = {}\n\
             # gesture-time: milliseconds after which a gesture is given up, from 1000 to 10000\ngesture-time = {}\n\
             # recent-commands: the palette shows the last ones first. Only their names are kept\nrecent-commands = {}\n\
             # switcher-spaces: current, all\nswitcher-spaces = {}\n\
             # switcher-previews: the switcher shows the windows as they are now\nswitcher-previews = {}\n\
             # alt-tab: yes gives Alt+Tab to the switcher of TabSpace, no leaves it to Windows\nalt-tab = {}\n\
             # taskbar-groups: yes gives each group one button in the taskbar, no leaves one to each window\ntaskbar-groups = {}\n\
             # screen-spaces: yes gives each screen its own Spaces, made by TabSpace. Those of Windows stay as they are\nscreen-spaces = {}\n\
             # screen-spaces-windows outside any group: chosen, all\nscreen-spaces-windows = {}\n\
             # screen-spaces-target of the commands: pointer, active-window, main\nscreen-spaces-target = {}\n\
             # screen-spaces-go-back: the Spaces of a screen go back there as soon as it returns\nscreen-spaces-go-back = {}\n\
             # One line `screen-spaces-leave = program.exe` per application that stays whatever the Space of its screen.\n\
             # One line `quiet = program.exe shortcuts corners edges gestures` per application left alone by some of them.\n\
             # One line `color = program.exe blue` per application whose tabs have a color.\n\
             # One line `exclude = program.exe` per application never to be grouped.\n",
            self.language,
            name(&THEMES, &self.theme),
            name(&SIZES, &self.bar),
            name(&SIDES, &self.side),
            name(&HIDINGS, &self.hiding),
            self.column,
            name(&CLOSE_BUTTONS, &self.close_button),
            name(&SWITCH, &self.group_close),
            name(&GROUP_SIZES, &self.maximize_new),
            name(&GROUP_ORDERS, &self.sort_new),
            name(&SWITCH, &self.one_shadow),
            name(&SWITCH, &self.file_drops),
            name(&SWITCH, &self.own_sizes),
            self.tips_seen(),
            name(&SNAP_PICKERS, &self.native_snap),
            name(&REGROUPS, &self.regroup),
            name(&SWITCH, &self.hotkeys),
            name(&ENDS, &self.ends),
            name(&SWITCH, &self.follow),
            name(&SWITCH, &self.to_spaces),
            name(&SWITCH, &self.previews),
            name(&SCREENS, &self.screen),
            name(&SWITCH, &self.animations),
            keyed().map(|(c, key)| format!("{key} = {}\n", self.keys(c.id))).collect::<String>(),
            self.tab_keys.map_or_else(|| "none".to_owned(), |k| k.to_string().trim_end_matches("+1").to_owned()),
            name(&SWITCH, &i.corners),
            i.corner_delay,
            i.corner_keys,
            name(&SWITCH, &i.edges),
            i.edge_keys,
            name(&SCREENS_USED, &i.screens),
            i.gesture_keys.map_or_else(|| "none".to_owned(), |k| k.to_string()),
            i.gesture_distance,
            name(&Straight::ALL, &i.gesture_care),
            i.gesture_time,
            name(&SWITCH, &self.recent),
            name(&REACH, &self.switch_all),
            name(&SWITCH, &self.switch_images),
            name(&SWITCH, &self.alt_tab),
            name(&SWITCH, &self.taskbar),
            name(&SWITCH, &self.screens.on),
            name(&TAKEN, &self.screens.every_window),
            name(&AIMED, &self.screens.aimed),
            name(&SWITCH, &self.screens.go_back),
        );
        for layout in &self.layouts {
            t += &format!("snap-layout = {}\n", layout.word());
        }
        for theme in &self.saved_themes {
            t += &format!("saved-theme = {} {}\n", theme.palette.word(), theme.name);
        }
        if let Some(p) = self.palette {
            t += &format!("bar-theme = {}\n", p.word());
        }
        for b in &self.bindings {
            t += &format!("bind = {b}\n");
        }
        for e in &self.screens.apart {
            t += &format!("screen-spaces-leave = {e}\n");
        }
        for e in &self.screens.full {
            t += &format!("screen-spaces-full = {e}\n");
        }
        for q in &self.quiet {
            t += &format!("quiet = {q}\n");
        }
        for (app, tint) in &self.tints {
            t += &format!("color = {app} {}\n", tint.word());
        }
        for e in &self.excluded {
            t += &format!("exclude = {e}\n");
        }
        for u in &self.unknown {
            t += &format!("{u}\n");
        }
        t
    }

    // --- What starts a command ----------------------------------------------------------------

    /// Shortcut of a command without a target.
    pub fn shortcut(&self, id: Id) -> Option<Shortcut> {
        self.keys_of(&id.into())
    }
    /// The same as text, `none` without one.
    pub fn keys(&self, id: Id) -> String {
        self.shortcut(id).map_or_else(|| "none".to_owned(), |s| s.to_string())
    }
    pub fn keys_of(&self, call: &Call) -> Option<Shortcut> {
        let own = || self.shortcuts.iter().find(|k| k.0 == call.id && call.arg.is_none()).and_then(|k| k.1);
        own().or_else(|| self.bindings.iter().filter(|b| b.call == *call).find_map(|b| b.trigger.keys()))
    }
    /// Every shortcut and what it starts, apart from the numbers of the tabs.
    pub fn shortcuts(&self) -> impl Iterator<Item = (Shortcut, Call)> + '_ {
        let own = self.shortcuts.iter().filter_map(|&(id, k)| Some((k?, id.into())));
        own.chain(self.bindings.iter().filter_map(|b| Some((b.trigger.keys()?, b.call.clone()))))
    }
    pub fn bindings(&self) -> &[Binding] {
        &self.bindings
    }
    /// Every shortcut, with the numbers of the tabs and the key of the gestures.
    pub fn every_shortcut(&self) -> Vec<(Shortcut, Use)> {
        let mut out: Vec<(Shortcut, Use)> = self.shortcuts().map(|(k, c)| (k, Use::Command(c))).collect();
        out.extend((1..=9).filter_map(|n| Some((self.tab_shortcut(n)?, Use::TabNumber(n)))));
        out.extend(self.inputs.gesture_keys.map(|k| (k, Use::Gestures)));
        out
    }
    /// What this shortcut starts: more than one is a mistake. The gestures and the tabs count too, in words.
    pub fn used_by(&self, keys: Shortcut) -> Vec<Use> {
        self.every_shortcut().into_iter().filter(|s| s.0 == keys).map(|s| s.1).collect()
    }
    /// Shortcut of anything that can have one.
    pub fn keys_for(&self, what: &Use) -> Option<Shortcut> {
        match what {
            Use::Command(call) => self.keys_of(call),
            Use::TabNumber(_) => self.tab_shortcut(1),
            Use::Gestures => self.inputs.gesture_keys,
        }
    }
    /// Gives it another shortcut, or none. For the numbers of the tabs, the one of tab 1.
    pub fn give(&mut self, what: &Use, keys: Option<Shortcut>) {
        match what {
            Use::Command(call) => self.assign(call, keys),
            Use::TabNumber(_) => self.tab_keys = keys,
            Use::Gestures => self.inputs.gesture_keys = keys,
        }
    }
    /// Turns the gestures on, with keys that nothing else has, or off. They can be changed afterwards.
    pub fn switch_gestures(&mut self, on: bool) {
        let free = || {
            let all = (9..=12).filter_map(|n| Shortcut::parse(&format!("Ctrl+Alt+F{n}")));
            all.into_iter().find(|k| self.used_by(*k).is_empty())
        };
        self.inputs.gesture_keys = if on { self.inputs.gesture_keys.or_else(free) } else { None };
    }
    /// Every command gets the shortcut of a new installation, unless something with a target has it. What leads to one
    /// target stays.
    pub fn default_shortcuts(&mut self) {
        let own = |b: &Binding| b.trigger.keys().is_some() && b.call.arg.is_none();
        self.bindings.retain(|b| !own(b));
        self.shortcuts.iter_mut().for_each(|s| s.1 = None);
        for (c, _) in keyed() {
            let keys = Shortcut::parse(c.shortcut).filter(|k| self.used_by(*k).is_empty());
            self.assign(&c.id.into(), keys);
        }
    }
    /// Command started by a corner, an edge or a gesture.
    pub fn started_by(&self, t: Trigger) -> Option<&Call> {
        self.bindings.iter().find(|b| b.trigger == t).map(|b| &b.call)
    }
    /// Gives a command another shortcut, or none.
    pub fn assign(&mut self, call: &Call, keys: Option<Shortcut>) {
        self.bindings.retain(|b| b.trigger.keys().is_none() || b.call != *call);
        if let Some(own) = self.shortcuts.iter_mut().find(|k| k.0 == call.id && call.arg.is_none()) {
            own.1 = keys;
        } else if let Some(k) = keys {
            self.bindings.push(Binding { trigger: Trigger::Keys(k), call: call.clone() });
        }
    }
    /// Adds a binding. A corner, an edge or a gesture starts only one thing.
    pub fn bind(&mut self, b: Binding) {
        let same = |o: &Binding| *o == b || b.trigger.keys().is_none() && o.trigger == b.trigger;
        self.bindings.retain(|o| !same(o));
        self.bindings.push(b);
    }
    pub fn unbind(&mut self, t: Trigger) {
        self.bindings.retain(|b| b.trigger != t);
    }
    /// The workspace was deleted: nothing must open another one that would take its place.
    pub fn forget_workspace(&mut self, stem: &str) {
        self.bindings.retain(|b| !matches!(&b.call.arg, Some(Arg::Workspace(s)) if s == stem));
    }
    fn set_shortcut(&mut self, name: &str, word: &str) -> bool {
        let Some((c, _)) = keyed().find(|k| k.1 == name) else { return false };
        let new = Shortcut::parse(word);
        if new.is_some() || word == "none" {
            self.assign(&c.id.into(), new);
        }
        new.is_some() || word == "none"
    }

    // --- Applications left alone --------------------------------------------------------------

    pub fn quiet(&self) -> &[Quiet] {
        &self.quiet
    }
    /// True if the application with this name is left alone by this kind of input.
    pub fn is_quiet(&self, app: &str, kind: Kind) -> bool {
        self.quiet.iter().any(|q| q.app == app && q.has(kind))
    }
    /// Takes the place of what was known of this application. Without any kind, nothing is left of it.
    pub fn set_quiet(&mut self, q: Quiet) {
        self.quiet.retain(|o| o.app != q.app);
        if !q.is_empty() {
            let at = self.quiet.partition_point(|o| o.app < q.app);
            self.quiet.insert(at, q);
        }
    }

    /// Shortcut of tab `n`, from 1 to 9.
    pub fn tab_shortcut(&self, n: u16) -> Option<Shortcut> {
        self.tab_keys.map(|k| Shortcut { key: k.key + n - 1, ..k })
    }

    pub fn themes(&self) -> impl Iterator<Item = (&str, BarTheme)> {
        PRESETS.into_iter().chain(self.saved_themes.iter().map(|t| (t.name.as_str(), t.palette)))
    }

    pub fn add_theme(&mut self, theme: SavedTheme) -> bool {
        if !SavedTheme::valid_name(&theme.name)
            || self.themes().any(|(name, p)| p == theme.palette || name.to_lowercase() == theme.name.to_lowercase())
        {
            return false;
        }
        self.saved_themes.push(theme);
        true
    }

    pub fn bar_theme(&self, look: &Look) -> Option<BarTheme> {
        look.palette.or(self.palette)
    }

    /// How the bar of a group with this look stands.
    pub fn stance(&self, look: &Look) -> Stance {
        Stance {
            side: look.side.unwrap_or(self.side),
            size: look.size.unwrap_or(self.bar),
            hiding: look.hiding.unwrap_or(self.hiding),
            column: self.column,
        }
    }

    pub fn colored_apps(&self) -> impl Iterator<Item = &str> {
        self.tints.iter().map(|(app, _)| app.as_str())
    }
    pub fn app_tint(&self, path: &str) -> Option<Tint> {
        if self.tints.is_empty() {
            return None;
        }
        let n = exe_name(path);
        self.tints.iter().find(|(app, _)| *app == n).map(|(_, t)| *t)
    }
    pub fn set_app_tint(&mut self, path: &str, tint: Option<Tint>) {
        let n = exe_name(path);
        self.tints.retain(|(app, _)| *app != n);
        if let Some(t) = tint.filter(|_| !n.is_empty()) {
            let at = self.tints.partition_point(|(app, _)| *app < n);
            self.tints.insert(at, (n, t));
        }
    }

    pub fn excluded(&self) -> &[String] {
        &self.excluded
    }
    pub fn excludes(&self, path: &str) -> bool {
        self.excluded.contains(&exe_name(path))
    }
    pub fn exclude(&mut self, path: &str) {
        let n = exe_name(path);
        if let Err(at) = self.excluded.binary_search(&n) {
            self.excluded.insert(at, n);
        }
    }
    pub fn include(&mut self, path: &str) {
        let n = exe_name(path);
        self.excluded.retain(|e| *e != n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trip_keeps_unknown_lines() {
        let mut s = Settings { theme: ThemeChoice::Dark, bar: BarSize::Compact, ..Settings::default() };
        s.regroup = Regroup::SameWindows;
        s.hotkeys = false;
        s.exclude(r"C:\Games\Game.EXE");
        s.unknown.push("future = 3".into());
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn the_order_of_new_groups_and_the_tips_are_read_back() {
        let old = Settings::parse("theme = dark\n");
        assert!(old.sort_new, "side by side unless the user says otherwise");
        assert!(![Tip::Windows, Tip::Group, Tip::Restored].iter().any(|&t| old.has_seen(t)));
        assert!(old.one_shadow && !old.own_sizes, "settings written before the keys get the default");
        let mut s =
            Settings { sort_new: false, one_shadow: false, file_drops: false, own_sizes: true, ..Settings::default() };
        s.see(Tip::Restored);
        s.see(Tip::Restored);
        s.see(Tip::Group);
        let text = s.to_text();
        assert!(text.contains("new-group-order = chosen"), "{text}");
        let back = Settings::parse(&text);
        assert_eq!(back, s);
        assert!(back.has_seen(Tip::Group) && back.has_seen(Tip::Restored) && !back.has_seen(Tip::Windows));
        // A word of a later version is not a reason to forget the others.
        assert!(Settings::parse("tips-seen = group something-new\n").has_seen(Tip::Group));
    }

    #[test]
    fn the_spaces_of_the_screens_are_off_until_asked_and_read_back() {
        let old = Settings::parse("theme = dark\n");
        assert_eq!(old.screens, ScreenSpaces::default(), "a file of 0.5.4");
        assert!(!old.screens.on);
        let screens =
            ScreenSpaces { on: true, every_window: true, aimed: Aimed::Main, go_back: true, ..ScreenSpaces::default() };
        let mut s = Settings { screens, ..Settings::default() };
        s.screens.give_full(r"C:\Media\Film.EXE", true);
        assert!(s.screens.gives_full("film.exe") && !s.screens.leaves("film.exe"));
        s.screens.leave(r"C:\Music\Player.EXE", true);
        assert!(s.screens.leaves(r"D:\player.exe") && !s.excludes("player.exe"));
        assert_eq!(Settings::parse(&s.to_text()), s);
        s.screens.leave("player.exe", false);
        assert!(s.screens.apart().is_empty());
    }

    #[test]
    fn a_bad_value_falls_back_to_the_default_and_is_kept() {
        let s = Settings::parse("\u{feff}theme = purple\nBAR = Compact\n");
        assert_eq!((s.theme, s.bar), (ThemeChoice::System, BarSize::Compact));
        assert!(s.to_text().contains("theme = purple"));
    }

    #[test]
    fn shortcuts_can_be_changed_removed_and_survive_a_mistake() {
        let s = Settings::parse("next-tab = win+alt+pagedown\nspaces = none\nquit = Q\nwrap = no\n");
        let keys = |a| s.keys(a);
        assert_eq!((keys(Id::NextTab), keys(Id::Navigator)), ("Alt+Win+PageDown".into(), "none".into()));
        assert_eq!(keys(Id::Quit), "Ctrl+Alt+Shift+Q", "a letter alone is refused");
        assert!(s.to_text().contains("quit = Q"), "and stays in the file for the user to see");
        assert_eq!(s.ends, Ends::Stop);
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn a_file_of_0_2_0_keeps_its_meaning_and_gets_the_new_defaults() {
        let s = Settings::parse("theme = dark\nhotkeys = no\npreviews = no\nexclude = game.exe\n");
        assert_eq!((s.theme, s.hotkeys, s.previews, s.excludes("game.exe")), (ThemeChoice::Dark, false, false, true));
        let new = Settings::default();
        assert_eq!((s.ends, s.follow, s.to_spaces, s.shortcuts), (new.ends, false, false, new.shortcuts));
    }

    #[test]
    fn a_file_of_0_3_0_opens_mission_control_with_its_defaults() {
        let old = "spaces = Ctrl+Alt+Up\nquit = none\n";
        let s = Settings::parse(old);
        assert_eq!((s.keys(Id::Navigator), s.keys(Id::Quit)), ("Ctrl+Alt+Up".into(), "none".into()));
        assert_eq!((s.keys(Id::MissionControl), s.screen, s.animations), ("Ctrl+Alt+M".into(), Screen::Pointer, true));
        let s = Settings::parse("mission-control-screen = active-window\nanimations = no\n");
        assert_eq!((s.screen, s.animations), (Screen::Active, false));
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn a_file_of_0_5_0_keeps_its_bar_on_top_and_takes_no_new_key() {
        let s = Settings::parse("bar = compact\nhotkeys = yes\nwrap = no\n");
        let look = Look::default();
        let want = Stance { side: Side::Top, size: BarSize::Compact, hiding: Hiding::Never, column: 200 };
        assert_eq!((s.stance(&look), s.close_button), (want, CloseButton::Active));
        assert_eq!((s.tab_shortcut(1), s.shortcut(Id::LastTab), s.app_tint("a.exe")), (None, None, None));
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn a_group_may_differ_from_the_settings() {
        let s = Settings::parse("bar-side = left\nbar-hide = always\nbar-width = 260\nbar = icons\n");
        assert_eq!(s.stance(&Look::default()).side, Side::Left);
        let own = Look { side: Some(Side::Bottom), hiding: Some(Hiding::Never), ..Look::default() };
        let want = Stance { side: Side::Bottom, size: BarSize::Icons, hiding: Hiding::Never, column: 260 };
        assert_eq!(s.stance(&own), want);
        assert_eq!(Settings::parse(&s.to_text()), s);
        let bad = Settings::parse("bar-width = 4000\nbar-side = middle\n");
        assert_eq!((bad.column, bad.side), (200, Side::Top));
        assert!(bad.to_text().contains("bar-side = middle"), "kept for the user to see");
    }

    #[test]
    fn nine_tabs_share_the_same_keys() {
        let s = Settings::parse("tab-keys = ctrl+win\n");
        assert_eq!(s.tab_shortcut(9).map(|k| k.to_string()), Some("Ctrl+Win+9".into()));
        assert!(s.to_text().contains("tab-keys = Ctrl+Win\n"));
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse("tab-keys = shift\n").tab_shortcut(1), None, "shift alone types ! \" #");
    }

    #[test]
    fn an_application_has_one_color() {
        let mut s = Settings::parse("color = My App.exe blue\ncolor = a.exe pink\ncolor = b.exe mauve\n");
        assert_eq!((s.app_tint(r"C:\x\MY APP.exe"), s.app_tint("b.exe")), (Some(Tint::Blue), None));
        s.set_app_tint("a.exe", Some(Tint::Red));
        s.set_app_tint("custom.exe", Some(Tint::Custom(0x00bcde)));
        assert_eq!(Settings::parse(&s.to_text()), s);
        s.set_app_tint("a.exe", None);
        assert_eq!(s.app_tint("a.exe"), None);
    }

    #[test]
    fn saved_themes_preserve_names_without_overwriting_existing_colors() {
        let mut s = Settings::default();
        let mut theme = SavedTheme { name: "Nuit = 星".into(), palette: PRESETS[1].1 };
        assert!(!s.add_theme(theme.clone()));
        theme.palette.0[7] = 0x123456;
        assert!(s.add_theme(theme.clone()));
        theme.palette.0[7] = 0x654321;
        assert!(!s.add_theme(theme));
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn group_theme_overrides_the_global_palette() {
        let themes = crate::model::bar_theme::PRESETS;
        let mut settings = Settings::default();
        let mut look = Look::default();
        assert_eq!(settings.bar_theme(&look), None);
        settings.palette = Some(themes[0].1);
        assert_eq!(Settings::parse(&settings.to_text()), settings);
        assert_eq!(settings.bar_theme(&look), settings.palette);
        look.palette = Some(themes[1].1);
        assert_eq!(settings.bar_theme(&look), look.palette);
    }

    #[test]
    fn snap_layouts_round_trip() {
        let s = Settings::parse("snap-layout = 0:x:18 1:y:30\nsnap-layout = 0:y:48");
        assert_eq!(s.layouts.len(), 2);
        assert_eq!(Settings::parse(&s.to_text()), s);
    }
    #[test]
    fn group_size_and_custom_maximize_shortcut_round_trip() {
        assert!(!Settings::parse("").maximize_new);
        assert!(!Settings::parse("new-group-size = unknown").maximize_new);
        for (word, maximize) in GROUP_SIZES {
            let settings =
                Settings::parse(&format!("new-group-size = {word}\nbind = Ctrl+Alt+F9 windows.toggle-maximized\n"));
            assert_eq!(settings.maximize_new, maximize);
            assert!(settings.shortcut(Id::MaximizeGroup).is_some());
            assert_eq!(Settings::parse(&settings.to_text()), settings);
        }
    }

    #[test]
    fn shift_reverses_the_saved_snap_picker() {
        assert!(Settings::parse("").native_snap);
        assert!(Settings::parse("snap-picker = unknown").native_snap);
        for (word, native) in SNAP_PICKERS {
            let settings = Settings::parse(&format!("snap-picker = {word}"));
            assert_eq!(settings.use_native_snap(false), native);
            assert_eq!(settings.use_native_snap(true), !native);
            assert_eq!(Settings::parse(&settings.to_text()), settings);
        }
    }

    #[test]
    fn group_cross_is_independent_of_tab_crosses() {
        assert!(Settings::parse("close-button = never").group_close);
        let settings = Settings::parse("group-close-button = no");
        assert!(!settings.group_close);
        assert_eq!(settings.close_button, CloseButton::Active);
        assert_eq!(Settings::parse(&settings.to_text()), settings);
    }

    #[test]
    fn exclusion_ignores_case_and_folder() {
        let mut s = Settings::default();
        s.exclude("Discord.exe");
        assert!(s.excludes(r"D:\Apps\DISCORD.EXE") && !s.excludes("notdiscord.exe"));
        s.exclude("discord.exe");
        assert_eq!(s.excluded().len(), 1);
        s.include("DISCORD.exe");
        assert!(!s.excludes("discord.exe"));
    }

    #[test]
    fn a_file_of_0_5_1_gets_the_palette_and_nothing_else() {
        let old = "next-tab = Ctrl+Alt+Right\nnew-group = Ctrl+Alt+G\npin-tab = Ctrl+Alt+F8\ntab-keys = none\n";
        let s = Settings::parse(old);
        assert_eq!((s.keys(Id::Palette), s.keys(Id::PinTab)), ("Ctrl+Alt+P".into(), "Ctrl+Alt+F8".into()));
        assert_eq!((s.inputs.clone(), s.bindings().len()), (Inputs::default(), 0));
        assert!(!s.inputs.corners && !s.inputs.edges && s.inputs.gesture_keys.is_none(), "nothing new by itself");
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn a_file_of_0_5_2_gets_the_switcher_and_leaves_alt_tab_to_windows() {
        let old = "palette = Ctrl+Alt+P\npreviews = no\nrecent-commands = no\ncorners = yes\n";
        let s = Settings::parse(old);
        assert_eq!((s.keys(Id::Switcher), s.previews, s.inputs.corners), ("Ctrl+Alt+S".into(), false, true));
        assert!(!s.alt_tab && !s.taskbar && !s.switch_all && s.switch_images);
        assert_eq!(Settings::parse(&s.to_text()), s);
        let s = Settings::parse("rename-tab = Ctrl+Alt+S\n");
        assert_eq!((s.keys(Id::Switcher), s.keys(Id::RenameTab)), ("none".into(), "Ctrl+Alt+S".into()));
        let s = Settings::parse("alt-tab = yes\ntaskbar-groups = yes\nswitcher-spaces = all\nswitcher-previews = no\n");
        assert!(s.alt_tab && s.taskbar && s.switch_all && !s.switch_images);
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn the_palette_never_takes_a_shortcut_of_the_user() {
        let s = Settings::parse("rename-tab = Ctrl+Alt+P\n");
        assert_eq!((s.keys(Id::Palette), s.keys(Id::RenameTab)), ("none".into(), "Ctrl+Alt+P".into()));
        let again = Settings::parse(&s.to_text());
        assert_eq!(again, s, "and it stays so");
        // Written by hand, both are the choice of the user: kept, and shown as a conflict.
        let s = Settings::parse("rename-tab = Ctrl+Alt+P\npalette = Ctrl+Alt+P\n");
        assert_eq!(s.used_by(s.shortcut(Id::Palette).expect("kept")).len(), 2);
    }

    #[test]
    fn a_command_with_a_target_has_its_own_shortcut() {
        let mut s = Settings::parse(
            "bind = Ctrl+Alt+F1 workspaces.restore coding-1\nbind = Ctrl+Alt+F2 workspaces.restore mail-1\n\
             bind = corner-top-left palette.open\nbind = corner-top-left mission-control.open\n\
             bind = Ctrl+Alt+F3 tabs.fly\n",
        );
        let restore = |stem: &str| Call::with(Id::RestoreWorkspace, Arg::Workspace(stem.into()));
        let keys = |s: &Settings, c: &Call| s.keys_of(c).map(|k| k.to_string());
        assert_eq!(keys(&s, &restore("mail-1")).as_deref(), Some("Ctrl+Alt+F2"));
        let corner = Trigger::parse("corner-top-left").expect("valid");
        assert_eq!(s.started_by(corner), Some(&Id::MissionControl.into()), "one command for a corner");
        assert!(s.to_text().contains("bind = Ctrl+Alt+F3 tabs.fly"), "kept for the user to see");
        assert_eq!(Settings::parse(&s.to_text()), s);
        s.assign(&restore("mail-1"), Shortcut::parse("Ctrl+Alt+F9"));
        assert_eq!(keys(&s, &restore("mail-1")).as_deref(), Some("Ctrl+Alt+F9"));
        s.forget_workspace("mail-1");
        assert_eq!((keys(&s, &restore("mail-1")), keys(&s, &restore("coding-1")).is_some()), (None, true));
        s.assign(&Id::NextTab.into(), None);
        s.unbind(corner);
        assert_eq!((s.keys(Id::NextTab), s.started_by(corner)), ("none".into(), None));
    }

    #[test]
    fn a_shortcut_used_twice_is_seen() {
        let s = Settings::parse("tab-keys = ctrl+win\npin-tab = ctrl+win+3\ngesture-keys = ctrl+win+3\n");
        let keys = Shortcut::parse("Ctrl+Win+3").expect("valid");
        assert_eq!(s.used_by(keys), [Use::Command(Id::PinTab.into()), Use::TabNumber(3), Use::Gestures]);
        assert!(s.used_by(Shortcut::parse("Ctrl+Alt+F9").expect("valid")).is_empty());
    }

    #[test]
    fn the_inputs_are_read_back_and_kept_within_reason() {
        let text = "corners = yes\ncorner-delay = 700\ncorner-keys = ctrl\nedges = yes\nedge-keys = ctrl+shift\n\
                    corner-screens = main\ngesture-keys = ctrl+alt+z\ngesture-distance = 120\ngesture-straightness = strict\ngesture-time = 2500\nrecent-commands = no\n\
                    quiet = my game.exe corners shortcuts\n";
        let s = Settings::parse(text);
        let i = &s.inputs;
        assert!(i.corners && i.edges && !s.recent && i.corner_keys.ctrl && i.edge_keys.shift);
        assert_eq!((i.corner_delay, i.gesture_distance, i.screens), (700, 120, Screens::Main));
        assert_eq!((i.gesture_care, i.gesture_time), (Straight::Strict, 2500));
        assert!(s.is_quiet("my game.exe", Kind::Corners) && !s.is_quiet("my game.exe", Kind::Edges));
        assert_eq!(Settings::parse(&s.to_text()), s);
        let bad = Settings::parse("corner-delay = 0\ngesture-distance = 9999\ncorner-keys = maybe\ngesture-keys = z\n");
        assert_eq!(bad.inputs, Inputs::default());
        assert!(bad.to_text().contains("gesture-keys = z"), "kept for the user to see");
        let mut s = s;
        s.set_quiet(Quiet::new("My Game.exe", &[]));
        assert!(s.quiet().is_empty());
    }

    #[test]
    fn the_default_shortcuts_come_back_and_targets_stay() {
        let keys = |t: &str| Shortcut::parse(t).expect(t);
        let mut s = Settings::default();
        s.assign(&Id::NextTab.into(), None);
        s.assign(&Id::NewGroup.into(), Some(keys("F9")));
        s.assign(&Id::ShowDesktop.into(), Some(keys("F8")));
        let to = Call::with(Id::RestoreWorkspace, Arg::Workspace("dev".into()));
        // It has the default keys of Mission Control.
        s.assign(&Id::MissionControl.into(), None);
        s.assign(&to, Some(keys("Ctrl+Alt+M")));
        s.default_shortcuts();
        assert_eq!(s.keys(Id::NextTab), "Ctrl+Alt+Right");
        assert_eq!(s.keys(Id::NewGroup), "Ctrl+Alt+G");
        assert_eq!((s.shortcut(Id::ShowDesktop), s.shortcut(Id::MissionControl)), (None, None));
        assert_eq!(s.keys_of(&to), Some(keys("Ctrl+Alt+M")));
        s.unbind(Trigger::Keys(keys("Ctrl+Alt+M")));
        s.default_shortcuts();
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn anything_can_be_given_keys() {
        let k = Shortcut::parse("Ctrl+Win+1");
        let mut s = Settings::default();
        for what in [Use::Command(Id::NewSpace.into()), Use::TabNumber(1), Use::Gestures] {
            s.give(&what, k);
            assert_eq!(s.keys_for(&what), k);
            assert_eq!(Settings::parse(&s.to_text()), s);
            s.give(&what, None);
        }
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn gestures_are_turned_on_with_keys_that_nothing_else_has() {
        let keys = |k: &str| Shortcut::parse(k).expect("a shortcut");
        let mut s = Settings::default();
        s.give(&Use::Command(Id::PinTab.into()), Some(keys("Ctrl+Alt+F9")));
        s.switch_gestures(true);
        assert_eq!(s.inputs.gesture_keys, Some(keys("Ctrl+Alt+F10")));
        s.give(&Use::Gestures, Some(keys("Ctrl+Alt+Shift+F2")));
        s.switch_gestures(true);
        assert_eq!(s.inputs.gesture_keys, Some(keys("Ctrl+Alt+Shift+F2")), "chosen keys stay");
        s.switch_gestures(false);
        assert_eq!(s.inputs.gesture_keys, None);
    }
}
