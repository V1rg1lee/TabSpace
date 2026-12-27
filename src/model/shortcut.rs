//! Keyboard shortcuts, as written in the settings: `Ctrl+Alt+Right`.

use std::fmt;

/// What a shortcut does. The order is that of the settings file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    NextTab,
    PreviousTab,
    MoveTabRight,
    MoveTabLeft,
    ListTabs,
    NewGroup,
    Spaces,
    MissionControl,
    Quit,
    RecentTab,
    TabMenu,
    RenameTab,
    PinTab,
    ShowBar,
}

impl Action {
    /// Every action, with its name in the settings and its shortcut by default.
    ///
    /// No digits: on a French keyboard, AltGr is Ctrl+Alt and types # { [ | @ ]. The last ones have none: every shortcut is
    /// taken away from all the applications, so the user decides.
    pub const ALL: [(Self, &str, &str); 14] = [
        (Self::NextTab, "next-tab", "Ctrl+Alt+Right"),
        (Self::PreviousTab, "previous-tab", "Ctrl+Alt+Left"),
        (Self::MoveTabRight, "move-tab-right", "Ctrl+Alt+Shift+Right"),
        (Self::MoveTabLeft, "move-tab-left", "Ctrl+Alt+Shift+Left"),
        (Self::ListTabs, "list-tabs", "Ctrl+Alt+Down"),
        (Self::NewGroup, "new-group", "Ctrl+Alt+G"),
        (Self::Spaces, "spaces", "Ctrl+Alt+Up"),
        (Self::MissionControl, "mission-control", "Ctrl+Alt+M"),
        (Self::Quit, "quit", "Ctrl+Alt+Shift+Q"),
        (Self::RecentTab, "recent-tab", "none"),
        (Self::TabMenu, "tab-menu", "none"),
        (Self::RenameTab, "rename-tab", "none"),
        (Self::PinTab, "pin-tab", "none"),
        (Self::ShowBar, "show-bar", "none"),
    ];
}

/// Keys pressed together. At least one of Ctrl, Alt and Win, unless the key is a function key: a shortcut must not take
/// an ordinary letter away from every application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// Virtual key code of Windows.
    pub key: u16,
}

const NAMED: [(&str, u16); 13] = [
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("Tab", 0x09),
    ("Space", 0x20),
    ("Enter", 0x0d),
    ("Insert", 0x2d),
    ("Delete", 0x2e),
];
const F1: u16 = 0x70;

fn key(word: &str) -> Option<u16> {
    if let Some((_, k)) = NAMED.iter().find(|(n, _)| n.eq_ignore_ascii_case(word)) {
        return Some(*k);
    }
    match word.as_bytes() {
        [c] if c.is_ascii_alphanumeric() => Some(c.to_ascii_uppercase().into()),
        [b'f' | b'F', ..] => word[1..].parse().ok().filter(|n| (1..=24).contains(n)).map(|n: u16| F1 + n - 1),
        _ => None,
    }
}

impl Shortcut {
    pub fn parse(text: &str) -> Option<Self> {
        let mut words: Vec<&str> = text.split('+').map(str::trim).collect();
        let key = key(words.pop()?)?;
        let mut s = Self { ctrl: false, alt: false, shift: false, win: false, key };
        for w in words {
            let held = match w.to_ascii_lowercase().as_str() {
                "ctrl" => &mut s.ctrl,
                "alt" => &mut s.alt,
                "shift" => &mut s.shift,
                "win" => &mut s.win,
                _ => return None,
            };
            if std::mem::replace(held, true) {
                return None;
            }
        }
        (s.ctrl || s.alt || s.win || (F1..F1 + 24).contains(&key)).then_some(s)
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (held, name) in [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift"), (self.win, "Win")] {
            if held {
                write!(f, "{name}+")?;
            }
        }
        match NAMED.iter().find(|(_, k)| *k == self.key) {
            Some((n, _)) => f.write_str(n),
            None if self.key >= F1 => write!(f, "F{}", self.key - F1 + 1),
            None => write!(f, "{}", char::from(self.key as u8)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_is_valid_different_and_written_the_same_way() {
        let mut seen: Vec<Shortcut> = Vec::new();
        for (i, a) in Action::ALL.into_iter().enumerate() {
            assert_eq!(a.0 as usize, i, "the settings find a shortcut by the rank of its action");
            if a.2 != "none" {
                let s = Shortcut::parse(a.2).expect(a.2);
                assert_eq!(s.to_string(), a.2);
                assert!(!seen.contains(&s), "{} twice", a.2);
                seen.push(s);
            }
        }
        assert_eq!(seen.len(), 9, "a new action takes no shortcut by itself");
    }

    #[test]
    fn case_spaces_and_function_keys() {
        let s = Shortcut::parse("ctrl + WIN + pagedown").expect("valid");
        assert_eq!((s.to_string().as_str(), s.key), ("Ctrl+Win+PageDown", 0x22));
        assert_eq!(Shortcut::parse("f13").map(|s| (s.key, s.to_string())), Some((0x7c, "F13".into())));
    }

    #[test]
    fn a_shortcut_never_takes_an_ordinary_key() {
        for bad in
            ["", "A", "Shift+A", "Left", "Ctrl", "Ctrl+", "Ctrl+Ctrl+A", "Ctrl+é", "Ctrl+F25", "Ctrl+AB", "Hyper+A"]
        {
            assert_eq!(Shortcut::parse(bad), None, "{bad}");
        }
    }
}
