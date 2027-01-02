//! What a window tells the taskbar, before and after TabSpace changed it, and what has to be put back.
//!
//! Four properties, documented by Windows, decide the button of a window: its name, its icon, whether it can be pinned, and
//! the identifier that windows of one button share. Only a window whose group has one button in the taskbar has them
//! changed, and its record is in the journal first.

#![forbid(unsafe_code)]

use crate::platform::window::Win;

/// What the identifiers written by TabSpace start with. No application has such a one.
pub const OURS: &str = "TabSpace.Group.";

/// Value of a property.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Held {
    #[default]
    Absent,
    Text(String),
    Flag(bool),
}

/// The four of a window, in the order in which they are written: the identifier last, since the taskbar reads the others
/// when it changes.
pub type Values = [Held; 4];
pub const NAME: usize = 0;
pub const ICON: usize = 1;
pub const NO_PIN: usize = 2;
pub const MODEL: usize = 3;

/// Order of the return. The identifier first: the taskbar gives the window its own button back at once. The last one is
/// always written by TabSpace: while it is there, the return is not complete.
pub const BACK: [usize; 4] = [MODEL, NAME, ICON, NO_PIN];

/// Window whose properties were changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dressed {
    pub win: Win,
    pub pid: u32,
    /// Creation date of the process, as for the other records.
    pub born: u64,
    pub before: Values,
    pub wrote: Values,
}

impl Held {
    fn encode(&self) -> String {
        match self {
            Self::Absent => "-".into(),
            Self::Flag(on) => u8::from(*on).to_string(),
            // A name may hold anything, a line may not.
            Self::Text(t) => t.bytes().fold("s".to_owned(), |s, b| s + &format!("{b:02x}")),
        }
    }
    fn decode(word: &str) -> Option<Self> {
        match word {
            "-" => return Some(Self::Absent),
            "0" | "1" => return Some(Self::Flag(word == "1")),
            _ => {}
        }
        let hex = word.strip_prefix('s').filter(|h| h.is_ascii() && h.len() % 2 == 0)?;
        let bytes = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16));
        String::from_utf8(bytes.collect::<Result<_, _>>().ok()?).ok().map(Self::Text)
    }
    /// An identifier written by TabSpace, by this run or by another one.
    pub fn is_ours(&self) -> bool {
        matches!(self, Self::Text(t) if t.starts_with(OURS))
    }
}

impl Dressed {
    /// Words of its line in the journal.
    pub fn encode(&self) -> String {
        let all: Vec<String> = self.before.iter().chain(&self.wrote).map(Held::encode).collect();
        format!("{} {} {} {}", self.win.0, self.pid, self.born, all.join(" "))
    }
    pub fn decode(words: &[&str]) -> Option<Self> {
        let [win, pid, born, values @ ..] = words else { return None };
        let all: Vec<Held> = values.iter().map(|w| Held::decode(w)).collect::<Option<_>>()?;
        let (before, wrote) = all.split_at_checked(4)?;
        Some(Self {
            win: Win(win.parse().ok()?),
            pid: pid.parse().ok()?,
            born: born.parse().ok()?,
            before: before.to_vec().try_into().ok()?,
            wrote: wrote.to_vec().try_into().ok()?,
        })
    }

    /// What to write, knowing what the window says `now`. What the application changed by itself since stays.
    pub fn undo(&self, now: &Values) -> [Option<Held>; 4] {
        // With an identifier of TabSpace, everything is its work: a change of name may have been stopped in the middle.
        let ours = now[MODEL].is_ours();
        // Nothing written by TabSpace is left: everything is back, or it is another window with the same number. A
        // property that TabSpace had only removed says nothing by itself.
        let trace = (0..4).any(|i| self.wrote[i] != Held::Absent && now[i] == self.wrote[i]);
        std::array::from_fn(|i| {
            let mine = ours || trace && now[i] == self.wrote[i];
            (mine && now[i] != self.before[i]).then(|| self.before[i].clone())
        })
    }
}

/// Identifier shared by the windows of a group. The taskbar remembers the name and the icon of an identifier: others need
/// another one.
pub fn model_of(key: u64, name: &str, icon: &str, test: bool) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for b in name.bytes().chain([0]).chain(icon.bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    }
    format!("{OURS}{}{key:x}.{h:x}", if test { "Test." } else { "" })
}

/// What a window of this group must say. Without an icon of its own, the taskbar shows the one of the first window.
pub fn dress(key: u64, name: &str, icon: Option<&str>, test: bool) -> Values {
    let icon_text = icon.map_or(Held::Absent, |i| Held::Text(i.to_owned()));
    let model = model_of(key, name, icon.unwrap_or(""), test);
    // A pinned button would start nothing: the group is not a program.
    [Held::Text(name.to_owned()), icon_text, Held::Flag(true), Held::Text(model)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &str) -> Held {
        Held::Text(t.into())
    }
    fn sample() -> Dressed {
        Dressed {
            win: Win(77),
            pid: 42,
            born: 133_000_000_000,
            before: [Held::Absent, Held::Flag(false), Held::Absent, text("Vendor.App")],
            wrote: dress(0xbeef, "\u{c9}t\u{e9} 2027 \u{1f600}\n", None, true),
        }
    }

    #[test]
    fn a_line_is_read_back_and_a_damaged_one_is_refused() {
        let d = sample();
        let line = d.encode();
        assert!(!line.contains('\n'));
        let words: Vec<&str> = line.split(' ').collect();
        assert_eq!(Dressed::decode(&words), Some(d));
        for cut in 0..words.len() {
            assert_eq!(Dressed::decode(&words[..cut]), None, "cut at {cut}");
        }
        assert_eq!(Held::decode("s4"), None);
        assert_eq!(Held::decode("szz"), None);
        assert_eq!(Held::decode("sff"), None, "not a text");
    }

    #[test]
    fn everything_goes_back_and_only_once() {
        let d = sample();
        let undo = d.undo(&d.wrote);
        assert_eq!(undo, [Some(Held::Absent), Some(Held::Flag(false)), Some(Held::Absent), Some(text("Vendor.App"))]);
        assert_eq!(d.undo(&d.before), [const { None }; 4], "already back");
    }

    #[test]
    fn stopped_in_the_middle_only_what_was_written_goes_back() {
        let d = sample();
        for n in 0..=4 {
            let mut now = d.before.clone();
            now[..n].clone_from_slice(&d.wrote[..n]);
            let undo = d.undo(&now);
            let after: Vec<Held> = undo.into_iter().zip(now).map(|(u, n)| u.unwrap_or(n)).collect();
            assert_eq!(after, d.before, "stopped after {n}");
        }
        // The group changed its name: the record has the new one, the window still the old one.
        let old = dress(0xbeef, "Before", Some("a.ico,0"), true);
        let undo = d.undo(&old);
        let after: Vec<Held> = undo.into_iter().zip(old).map(|(u, n)| u.unwrap_or(n)).collect();
        assert_eq!(after, d.before);
    }

    #[test]
    fn stopped_in_the_middle_of_the_return_the_rest_can_still_go_back() {
        let d = sample();
        let mut now = d.wrote.clone();
        for i in BACK {
            assert!(d.undo(&now)[i].is_some(), "{i} would be forgotten");
            now[i] = d.before[i].clone();
        }
        assert_eq!(d.undo(&now), [const { None }; 4]);
    }

    #[test]
    fn what_the_application_changed_since_stays() {
        let d = sample();
        let mut now = d.wrote.clone();
        now[MODEL] = text("Vendor.App.Document");
        let undo = d.undo(&now);
        assert_eq!(undo[MODEL], None, "its own identifier");
        assert_eq!(undo[NAME], Some(Held::Absent), "ours");
        assert_eq!(undo[ICON], Some(Held::Flag(false)), "removed by TabSpace, and not changed since");
        // Another window with the same number: nothing of ours there.
        assert_eq!(d.undo(&[const { Held::Absent }; 4]), [const { None }; 4]);
    }

    #[test]
    fn another_name_or_icon_is_another_identifier() {
        let of = |name, icon| dress(5, name, icon, false)[MODEL].clone();
        assert_eq!(of("Work", None), of("Work", None));
        assert!(of("Work", None) != of("Home", None) && of("Work", None) != of("Work", Some("x.ico,0")));
        assert!(of("Work", None).is_ours() && !text("Vendor.App").is_ours());
        assert!(matches!(of(&"x".repeat(500), None), Held::Text(t) if t.len() < 128 && !t.contains(' ')));
    }
}
