//! Keyboard shortcuts, as written in the settings: `Ctrl+Alt+Right`.

use crate::model::input::Held;
use std::fmt;

/// Keys pressed together. At least one of Ctrl, Alt and Win, unless the key is a function key: a shortcut must not take
/// an ordinary letter away from every application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

/// Shortcuts that Windows keeps for itself, and what it does with them. Not all of them: Windows refuses the others when they
/// are asked for.
const KEPT: [(&str, &str); 32] = [
    ("F12", "it is the key of the debuggers"),
    ("Alt+F4", "they close a window"),
    ("Alt+Space", "they open the menu of a window"),
    ("Alt+Tab", "they go through the windows"),
    ("Alt+Shift+Tab", "they go through the windows"),
    ("Ctrl+Alt+Tab", "they go through the windows"),
    ("Ctrl+Alt+Delete", "they open its security screen"),
    ("Win+Tab", "they show the desktops"),
    ("Win+L", "they lock the computer"),
    ("Win+D", "they show the desktop"),
    ("Win+M", "they minimize the windows"),
    ("Win+E", "they open the files"),
    ("Win+R", "they run a program"),
    ("Win+I", "they open its settings"),
    ("Win+S", "they search"),
    ("Win+Q", "they search"),
    ("Win+X", "they open a menu of Windows"),
    ("Win+V", "they open the clipboard"),
    ("Win+A", "they open its quick settings"),
    ("Win+N", "they open the notifications"),
    ("Win+P", "they choose the screens"),
    ("Win+Space", "they change the language of the keyboard"),
    ("Win+Left", "they place a window"),
    ("Win+Right", "they place a window"),
    ("Win+Up", "they place a window"),
    ("Win+Down", "they place a window"),
    ("Shift+Win+Left", "they move a window to another screen"),
    ("Shift+Win+Right", "they move a window to another screen"),
    ("Shift+Win+S", "they capture the screen"),
    ("Ctrl+Win+Left", "they change of desktop"),
    ("Ctrl+Win+Right", "they change of desktop"),
    ("Ctrl+Win+D", "they create a desktop"),
];

/// What the keys pressed so far mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// Only keys such as Ctrl: the rest is to come.
    Part,
    /// They cannot be a shortcut, for this reason.
    Wrong(&'static str),
    Keys(Shortcut),
}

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
        s.is_whole().then_some(s)
    }

    const fn is_function(&self) -> bool {
        self.key >= F1 && self.key < F1 + 24
    }
    const fn is_whole(&self) -> bool {
        self.ctrl || self.alt || self.win || self.is_function()
    }

    /// Reads a key and those held with it.
    pub fn pressed(held: Held, vk: u16) -> Pressed {
        // Shift, Ctrl, Alt and the Windows keys, with their left and right versions.
        if matches!(vk, 0x10..=0x12 | 0x5b | 0x5c | 0xa0..=0xa5) {
            return Pressed::Part;
        }
        let s = Self { ctrl: held.ctrl, alt: held.alt, shift: held.shift, win: held.win, key: vk };
        let letter = u8::try_from(vk).is_ok_and(|c| c.is_ascii_digit() || c.is_ascii_uppercase());
        if !letter && !s.is_function() && !NAMED.iter().any(|(_, k)| *k == vk) {
            return Pressed::Wrong(
                "Only letters, digits, arrows, F1 to F24, Tab, Space, Enter and the keys above the arrows can be used.",
            );
        }
        if s.is_whole() { Pressed::Keys(s) } else { Pressed::Wrong("Hold Ctrl, Alt or Windows with it.") }
    }

    /// What Windows does with these keys, if it is known to keep them.
    pub fn kept_by_windows(&self) -> Option<&'static str> {
        if self.win && !self.ctrl && !self.alt && !self.shift && (0x30..=0x39).contains(&self.key) {
            return Some("they open the applications of the taskbar");
        }
        KEPT.iter().find(|k| Self::parse(k.0) == Some(*self)).map(|k| k.1)
    }

    /// Keys of a kind that applications use for themselves: copy, print, search, underlined letters of the menus.
    pub const fn is_common(&self) -> bool {
        !self.win && !(self.ctrl && self.alt)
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
    fn case_spaces_and_function_keys() {
        let s = Shortcut::parse("ctrl + WIN + pagedown").expect("valid");
        assert_eq!((s.to_string().as_str(), s.key), ("Ctrl+Win+PageDown", 0x22));
        assert_eq!(Shortcut::parse("f13").map(|s| (s.key, s.to_string())), Some((0x7c, "F13".into())));
    }

    #[test]
    fn keys_are_read_as_they_are_pressed() {
        let held = |t: &str| Held::parse(t).expect("keys");
        let of = |h: &str, vk: u16| Shortcut::pressed(held(h), vk);
        assert_eq!(of("Ctrl", 0x11), Pressed::Part);
        assert_eq!(of("Ctrl+Alt", 0x47), Pressed::Keys(Shortcut::parse("Ctrl+Alt+G").expect("valid")));
        assert_eq!(of("none", 0x74), Pressed::Keys(Shortcut::parse("F5").expect("valid")));
        for (h, vk) in [("none", 0x47), ("Shift", 0x25), ("Ctrl", 0xba), ("Ctrl", 0x1b), ("Alt", 0x61)] {
            assert!(matches!(of(h, vk), Pressed::Wrong(_)), "{h} {vk}");
        }
        for (_, k) in NAMED {
            let Pressed::Keys(s) = of("Win", k) else { panic!("{k}") };
            assert_eq!(Shortcut::parse(&s.to_string()), Some(s), "what is pressed can be written and read back");
        }
    }

    #[test]
    fn the_keys_of_windows_are_known() {
        let kept = |t: &str| Shortcut::parse(t).expect(t).kept_by_windows().is_some();
        assert!(KEPT.iter().all(|k| kept(k.0)), "one of them is written badly");
        assert!(kept("Win+3") && kept("alt+f4"));
        assert!(!kept("Ctrl+Alt+M") && !kept("Win+F6") && !kept("Ctrl+Win+3"));
        let common = |t: &str| Shortcut::parse(t).expect(t).is_common();
        assert!(common("Ctrl+C") && common("F5") && common("Alt+Shift+K"));
        assert!(!common("Ctrl+Alt+C") && !common("Win+F5"));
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
