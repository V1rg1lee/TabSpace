//! Settings: a `key = value` text file, readable and editable by hand.

use crate::model::shortcut::{Action, Shortcut};
use crate::model::tabs::Ends;

/// Colors of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// Height of the tab bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarSize {
    #[default]
    Normal,
    Compact,
}

impl BarSize {
    /// Visible height, in logical pixels.
    pub const fn height(self) -> i32 {
        match self {
            Self::Normal => 36,
            Self::Compact => 28,
        }
    }
}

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

/// Complete settings. Unknown lines are kept as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub bar: BarSize,
    pub regroup: Regroup,
    pub hotkeys: bool,
    /// Shortcut of each action of [`Action::ALL`], in the same order.
    shortcuts: [Option<Shortcut>; Action::ALL.len()],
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
    /// Names of executables in lower case, sorted.
    excluded: Vec<String>,
    unknown: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeChoice::default(),
            bar: BarSize::default(),
            regroup: Regroup::default(),
            hotkeys: true,
            shortcuts: Action::ALL.map(|a| Shortcut::parse(a.2)),
            ends: Ends::default(),
            follow: false,
            to_spaces: false,
            previews: true,
            screen: Screen::default(),
            animations: true,
            excluded: Vec::new(),
            unknown: Vec::new(),
        }
    }
}

/// Name of an executable in lower case, from a full path or a simple name.
fn exe_name(path: &str) -> String {
    path.rsplit(['\\', '/']).next().unwrap_or(path).trim().to_lowercase()
}

const THEMES: [(&str, ThemeChoice); 3] =
    [("system", ThemeChoice::System), ("light", ThemeChoice::Light), ("dark", ThemeChoice::Dark)];
const BARS: [(&str, BarSize); 2] = [("normal", BarSize::Normal), ("compact", BarSize::Compact)];
const REGROUPS: [(&str, Regroup); 3] =
    [("applications", Regroup::Applications), ("same-windows", Regroup::SameWindows), ("no", Regroup::Never)];
const ENDS: [(&str, Ends); 2] = [("yes", Ends::Wrap), ("no", Ends::Stop)];
const SCREENS: [(&str, Screen); 2] = [("pointer", Screen::Pointer), ("active-window", Screen::Active)];
const SWITCH: [(&str, bool); 2] = [("yes", true), ("no", false)];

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
    let found = table.iter().find(|(n, _)| *n == word);
    if let Some((_, v)) = found {
        *into = *v;
    }
    found.is_some()
}

fn name<T: PartialEq>(table: &[(&'static str, T)], value: &T) -> &'static str {
    table.iter().find(|(_, v)| v == value).map_or("", |(n, _)| n)
}

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').map_or((line, ""), |(k, v)| (k.trim(), v.trim()));
            let (key, word) = (key.to_lowercase(), value.to_lowercase());
            let word = current(&OLD_WORDS, &word);
            let known = match current(&OLD_KEYS, &key) {
                "theme" => read(&THEMES, word, &mut s.theme),
                "bar" => read(&BARS, word, &mut s.bar),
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
                name => s.set_shortcut(name, word),
            };
            if !known {
                s.unknown.push(line.to_owned());
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut t = format!(
            "# TabSpace settings. Read at startup.\n\
             # theme: system, light, dark\ntheme = {}\n\
             # bar: normal, compact\nbar = {}\n\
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
             # One line `exclude = program.exe` per application never to be grouped.\n",
            name(&THEMES, &self.theme),
            name(&BARS, &self.bar),
            name(&REGROUPS, &self.regroup),
            name(&SWITCH, &self.hotkeys),
            name(&ENDS, &self.ends),
            name(&SWITCH, &self.follow),
            name(&SWITCH, &self.to_spaces),
            name(&SWITCH, &self.previews),
            name(&SCREENS, &self.screen),
            name(&SWITCH, &self.animations),
            Action::ALL.map(|a| format!("{} = {}\n", a.1, self.keys(a.0))).concat(),
        );
        for e in &self.excluded {
            t += &format!("exclude = {e}\n");
        }
        for u in &self.unknown {
            t += &format!("{u}\n");
        }
        t
    }

    pub fn shortcut(&self, a: Action) -> Option<Shortcut> {
        self.shortcuts[a as usize]
    }
    /// Shortcut of an action as text, `none` without one.
    pub fn keys(&self, a: Action) -> String {
        self.shortcut(a).map_or_else(|| "none".to_owned(), |s| s.to_string())
    }
    fn set_shortcut(&mut self, name: &str, word: &str) -> bool {
        let Some(i) = Action::ALL.iter().position(|a| a.1 == name) else { return false };
        let new = Shortcut::parse(word);
        if new.is_some() || word == "none" {
            self.shortcuts[i] = new;
        }
        new.is_some() || word == "none"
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
    fn a_bad_value_falls_back_to_the_default_and_is_kept() {
        let s = Settings::parse("\u{feff}theme = purple\nBAR = Compact\n");
        assert_eq!((s.theme, s.bar), (ThemeChoice::System, BarSize::Compact));
        assert!(s.to_text().contains("theme = purple"));
    }

    #[test]
    fn shortcuts_can_be_changed_removed_and_survive_a_mistake() {
        let s = Settings::parse("next-tab = win+alt+pagedown\nspaces = none\nquit = Q\nwrap = no\n");
        let keys = |a| s.keys(a);
        assert_eq!((keys(Action::NextTab), keys(Action::Spaces)), ("Alt+Win+PageDown".into(), "none".into()));
        assert_eq!(keys(Action::Quit), "Ctrl+Alt+Shift+Q", "a letter alone is refused");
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
        assert_eq!((s.keys(Action::Spaces), s.keys(Action::Quit)), ("Ctrl+Alt+Up".into(), "none".into()));
        assert_eq!(
            (s.keys(Action::MissionControl), s.screen, s.animations),
            ("Ctrl+Alt+M".into(), Screen::Pointer, true)
        );
        let s = Settings::parse("mission-control-screen = active-window\nanimations = no\n");
        assert_eq!((s.screen, s.animations), (Screen::Active, false));
        assert_eq!(Settings::parse(&s.to_text()), s);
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
}
