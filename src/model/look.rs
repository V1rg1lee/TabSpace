//! What the user adds to a tab or a group: names, colors, an icon, a place for the bar.
//!
//! Kept by TabSpace alone. The window of the application is never told, and its title never changes.

use crate::model::app_id::is_program;
use crate::model::bar::{BarSize, Hiding, Side};
use crate::model::session::clean_name;

/// Color given by the user. It never says anything about the state of a tab: the accent color of Windows does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tint {
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
    /// An exact 24-bit sRGB value chosen in the Windows dialog.
    Custom(u32),
}

impl Tint {
    /// Every color, with its name in the files and in the menus.
    pub const ALL: [(&str, Self); 8] = [
        ("red", Self::Red),
        ("orange", Self::Orange),
        ("yellow", Self::Yellow),
        ("green", Self::Green),
        ("teal", Self::Teal),
        ("blue", Self::Blue),
        ("purple", Self::Purple),
        ("pink", Self::Pink),
    ];
    pub fn parse(value: &str) -> Option<Self> {
        if let Some(hex) = value.strip_prefix('#') {
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            return u32::from_str_radix(hex, 16).ok().map(Self::Custom);
        }
        named(&Self::ALL, value)
    }

    pub fn word(self) -> String {
        match self {
            Self::Custom(rgb) => format!("#{rgb:06X}"),
            _ => name_of(&Self::ALL, &self).to_owned(),
        }
    }

    /// Presets adapt to the theme. A custom swatch keeps its exact color.
    pub const fn rgb(self, dark: bool) -> u32 {
        let (on_light, on_dark) = match self {
            Self::Custom(rgb) => return rgb,
            Self::Red => (0xc4_2b1c, 0xff_7b72),
            Self::Orange => (0xb7_4d00, 0xff_a657),
            Self::Yellow => (0x8a_6a00, 0xf2_cc60),
            Self::Green => (0x10_7c10, 0x6c_cb5f),
            Self::Teal => (0x00_7a7c, 0x4f_d1c5),
            Self::Blue => (0x0b_5cad, 0x6c_b6ff),
            Self::Purple => (0x7a_3fb5, 0xc4_9bff),
            Self::Pink => (0xb0_2a7a, 0xff_8fcf),
        };
        if dark { on_dark } else { on_light }
    }
}

/// Small picture beside the name of a group, taken from the icon font of Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emblem {
    Work,
    Code,
    Web,
    Mail,
    Files,
    Music,
    Game,
    Study,
    Star,
    Home,
}

impl Emblem {
    pub const ALL: [(&str, Self); 10] = [
        ("work", Self::Work),
        ("code", Self::Code),
        ("web", Self::Web),
        ("mail", Self::Mail),
        ("files", Self::Files),
        ("music", Self::Music),
        ("game", Self::Game),
        ("study", Self::Study),
        ("star", Self::Star),
        ("home", Self::Home),
    ];
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Work => "\u{e821}",
            Self::Code => "\u{e943}",
            Self::Web => "\u{e774}",
            Self::Mail => "\u{e715}",
            Self::Files => "\u{e8b7}",
            Self::Music => "\u{e8d6}",
            Self::Game => "\u{e7fc}",
            Self::Study => "\u{e7be}",
            Self::Star => "\u{e734}",
            Self::Home => "\u{e80f}",
        }
    }
}

/// Picture of a group, wherever the group is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picture {
    Emblem(Emblem),
    /// Icon of the application in front, whichever it is.
    Active,
    /// Icon of one application of the group, by the name of its program.
    Application(String),
    /// Logo of TabSpace.
    TabSpace,
    /// Icon file chosen by the user, by its number in the state folder. Its place on the computer is written nowhere.
    File(u64),
}

impl Picture {
    pub fn word(&self) -> String {
        match self {
            Self::Emblem(e) => name_of(&Emblem::ALL, e).to_owned(),
            Self::Active => "active".to_owned(),
            Self::Application(program) => format!("app:{program}"),
            Self::TabSpace => "tabspace".to_owned(),
            Self::File(number) => format!("file:{number:016x}"),
        }
    }
    pub fn read(word: &str) -> Option<Self> {
        match word.split_once(':') {
            Some(("app", program)) => is_program(program).then(|| Self::Application(program.to_lowercase())),
            Some(("file", n)) if n.len() == 16 => u64::from_str_radix(n, 16).ok().map(Self::File),
            Some(_) => None,
            None if word == "active" => Some(Self::Active),
            None if word == "tabspace" => Some(Self::TabSpace),
            None => named(&Emblem::ALL, word).map(Self::Emblem),
        }
    }
}

pub const SIDES: [(&str, Side); 4] =
    [("top", Side::Top), ("bottom", Side::Bottom), ("left", Side::Left), ("right", Side::Right)];
pub const SIZES: [(&str, BarSize); 3] =
    [("normal", BarSize::Normal), ("compact", BarSize::Compact), ("icons", BarSize::Icons)];
pub const HIDINGS: [(&str, Hiding); 2] = [("never", Hiding::Never), ("always", Hiding::Always)];

/// One button in the taskbar for a group, or one for each window.
const ONE_BUTTON: [(&str, bool); 2] = [("one", true), ("each", false)];

/// Value of a word in one of these tables.
pub fn named<T: Copy>(table: &[(&str, T)], word: &str) -> Option<T> {
    table.iter().find(|(n, _)| *n == word).map(|(_, v)| *v)
}
/// Word of a value in one of these tables.
pub fn name_of<T: PartialEq>(table: &[(&'static str, T)], value: &T) -> &'static str {
    table.iter().find(|(_, v)| v == value).map_or("", |(n, _)| n)
}

/// Size of the visible part of a window, on a screen of density `dpi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    pub w: i32,
    pub h: i32,
    pub dpi: u32,
}

impl Extent {
    /// The same size for the eye, in pixels of a screen of density `dpi`.
    pub fn at(self, dpi: u32) -> (i32, i32) {
        let to = |v: i32| (i64::from(v) * i64::from(dpi) / i64::from(self.dpi.max(1))) as i32;
        (to(self.w), to(self.h))
    }
    fn word(self) -> String {
        format!("{} {} {}", self.w, self.h, self.dpi)
    }
    fn parse(s: &str) -> Option<Self> {
        let n: Vec<u32> = s.split(' ').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let &[w, h, dpi] = n.as_slice() else { return None };
        let sane = [w, h].iter().all(|v| (16..=32_000).contains(v)) && (48..=960).contains(&dpi);
        sane.then_some(Self { w: w as i32, h: h as i32, dpi })
    }
}

/// What the user gave to a tab.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Marks {
    /// Shown instead of the title, empty if none.
    pub name: String,
    pub pinned: bool,
    pub tint: Option<Tint>,
    /// Kept only if each tab has its own size.
    pub size: Option<Extent>,
    /// Number of its stack in the group.
    pub stack: Option<u32>,
}

impl Marks {
    /// True if the user set nothing by hand. A size says nothing of the window it belongs to, and a stack is a place in the
    /// group.
    pub fn is_plain(&self) -> bool {
        self.name.is_empty() && !self.pinned && self.tint.is_none()
    }
    /// Lines `key`, tab, `value`: nothing for a tab like any other.
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if self.pinned {
            out.push(("pinned", "yes".to_owned()));
        }
        if let Some(t) = &self.tint {
            out.push(("color", t.word()));
        }
        if !self.name.is_empty() {
            out.push(("name", clean_name(&self.name)));
        }
        if let Some(s) = self.size {
            out.push(("size", s.word()));
        }
        if let Some(id) = self.stack {
            out.push(("stack", id.to_string()));
        }
        out
    }
    /// Takes one of these lines. False if it says nothing here; a bad value is as good as none.
    pub fn read(&mut self, key: &str, value: &str) -> bool {
        match key {
            "pinned" => self.pinned = value == "yes",
            "color" => self.tint = Tint::parse(value),
            "name" => self.name = clean_name(value),
            "size" => self.size = Extent::parse(value),
            "stack" => self.stack = value.parse().ok().filter(|n| *n != 0),
            _ => return false,
        }
        true
    }
}

/// What the user gave to a group, apart from its name. `None`: as in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Look {
    pub proportions: Vec<crate::model::split::Split<usize>>,
    pub palette: Option<crate::model::bar_theme::BarTheme>,
    pub tint: Option<Tint>,
    pub picture: Option<Picture>,
    pub side: Option<Side>,
    pub size: Option<BarSize>,
    pub hiding: Option<Hiding>,
    /// Above the windows of the other applications.
    pub on_top: bool,
    /// One button in the taskbar for the whole group.
    pub taskbar: Option<bool>,
}

impl Look {
    pub fn remember<T: Copy + PartialEq>(&mut self, s: &crate::model::split::Split<T>) {
        /// More ways to divide a group than anyone goes back to. The oldest are forgotten.
        const KEPT: usize = 8;
        self.proportions.retain(|p| !p.is_like(s));
        self.proportions.push(s.proportions());
        if self.proportions.len() > KEPT {
            self.proportions.remove(0);
        }
    }
    pub fn recall<T: Copy + PartialEq>(&self, mut s: crate::model::split::Split<T>) -> crate::model::split::Split<T> {
        for p in &self.proportions {
            s.restore_parts(p);
        }
        s
    }
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        let own = |v: &'static str| v.to_owned();
        let all = [
            ("color", self.tint.map(Tint::word)),
            (
                "pane-shares",
                (!self.proportions.is_empty())
                    .then(|| self.proportions.iter().map(|p| p.to_text()).collect::<Vec<_>>().join(";")),
            ),
            ("bar-theme", self.palette.map(|p| p.word())),
            ("icon", self.picture.as_ref().map(Picture::word)),
            ("side", self.side.map(|t| own(name_of(&SIDES, &t)))),
            ("bar", self.size.map(|t| own(name_of(&SIZES, &t)))),
            ("hide", self.hiding.map(|t| own(name_of(&HIDINGS, &t)))),
            ("on-top", self.on_top.then(|| own("yes"))),
            ("taskbar", self.taskbar.map(|t| own(name_of(&ONE_BUTTON, &t)))),
        ];
        all.into_iter().filter_map(|(k, v)| Some((k, v?))).collect()
    }
    /// Same as [`Marks::read`].
    pub fn read(&mut self, key: &str, value: &str) -> bool {
        match key {
            "color" => self.tint = Tint::parse(value),
            "pane-shares" => {
                for p in value.split(';').filter_map(crate::model::split::Split::read) {
                    self.remember(&p);
                }
            }
            "bar-theme" => self.palette = crate::model::bar_theme::BarTheme::parse(value),
            "icon" => self.picture = Picture::read(value),
            "side" => self.side = named(&SIDES, value),
            "bar" => self.size = named(&SIZES, value),
            "hide" => self.hiding = named(&HIDINGS, value),
            "on-top" => self.on_top = value == "yes",
            "taskbar" => self.taskbar = named(&ONE_BUTTON, value),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_remembers_size_per_pane_count() {
        use crate::model::split::{Axis, Split};
        let mut look = Look::default();
        let mut two = Split::new(Axis::Row, &[1, 2]).unwrap();
        assert!(two.preset(3000));
        look.remember(&two);
        look.remember(&Split::grid(&[1, 2, 3, 4]).unwrap());
        let mut back = Look::default();
        for (key, value) in look.lines() {
            assert!(back.read(key, &value));
        }
        let s = back.recall(Split::new(Axis::Column, &[7, 9]).unwrap());
        assert_eq!(s.parts().collect::<Vec<_>>(), vec![(7, 3000), (9, 7000)]);
        assert_eq!(s.axis(), Axis::Column);
    }
    #[test]
    fn a_size_is_the_same_for_the_eye_on_another_screen_and_a_bad_one_is_none() {
        let s = Extent { w: 800, h: 600, dpi: 96 };
        assert_eq!((s.at(96), s.at(144)), ((800, 600), (1200, 900)));
        assert_eq!(Extent::parse(&s.word()), Some(s));
        for bad in ["", "800", "800 600", "800 600 0", "-5 600 96", "800 600 96 1", "9000000000 600 96", "1 1 96"] {
            assert_eq!(Extent::parse(bad), None, "{bad}");
        }
        assert!(Marks { size: Some(s), ..Marks::default() }.is_plain());
    }
    #[test]
    fn everything_given_by_the_user_is_read_back() {
        let size = Some(Extent { w: 800, h: 600, dpi: 120 });
        let marks = Marks { name: "Budget 2027".into(), pinned: true, tint: Some(Tint::Teal), size, stack: Some(3) };
        let mut back = Marks::default();
        assert!(marks.lines().iter().all(|(k, v)| back.read(k, v)));
        assert_eq!(back, marks);
        assert!(Marks::default().lines().is_empty() && Look::default().lines().is_empty());
        let look = Look {
            proportions: vec![crate::model::split::Split::grid(&[0, 1, 2, 3]).unwrap()],
            palette: Some(crate::model::bar_theme::PRESETS[0].1),
            tint: Some(Tint::Pink),
            picture: Some(Picture::Emblem(Emblem::Code)),
            side: Some(Side::Left),
            size: Some(BarSize::Icons),
            hiding: Some(Hiding::Always),
            on_top: true,
            taskbar: Some(false),
        };
        let mut back = Look::default();
        assert!(look.lines().iter().all(|(k, v)| back.read(k, v)));
        assert_eq!(back, look);
    }

    #[test]
    fn every_picture_is_read_back_and_nothing_else_is() {
        let emblems = Emblem::ALL.map(|(_, e)| Picture::Emblem(e));
        let app = Picture::Application("my app.exe".into());
        for p in emblems.into_iter().chain([Picture::Active, app, Picture::TabSpace, Picture::File(7)]) {
            assert_eq!(Picture::read(&p.word()), Some(p));
        }
        for bad in [
            "",
            "app:",
            r"app:..\x.exe",
            "app:notes.txt",
            "file:7",
            r"file:C:\icons\a.ico",
            "file:+00000000000007",
            "none",
        ] {
            assert_eq!(Picture::read(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_bad_value_is_as_good_as_none() {
        let (mut m, mut l) = (Marks::default(), Look::default());
        for (k, v) in [("color", "octarine"), ("pinned", "perhaps"), ("name", "\u{202e}\t")] {
            assert!(m.read(k, v));
        }
        for (k, v) in [("side", "middle"), ("bar", ""), ("on-top", "1"), ("icon", "skull"), ("hide", "?")] {
            assert!(l.read(k, v));
        }
        assert_eq!((m, l), (Marks::default(), Look::default()));
        assert!(!Marks::default().read("later", "x") && !Look::default().read("later", "x"));
    }

    /// Contrast of two colors, as defined by WCAG.
    fn contrast(a: u32, b: u32) -> f64 {
        let light = |c: u32| {
            let part = |s: u32| {
                let v = f64::from(c >> s & 0xff) / 255.0;
                if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0) + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn exact_colors_round_trip_with_named_presets() {
        for t in Tint::ALL.map(|(_, t)| t).into_iter().chain([
            Tint::Custom(0),
            Tint::Custom(0x00ab09),
            Tint::Custom(0xffffff),
        ]) {
            assert_eq!(Tint::parse(&t.word()), Some(t));
            let (mut marks, mut look) = (Marks::default(), Look::default());
            for (k, v) in (Marks { tint: Some(t), ..Default::default() }).lines() {
                assert!(marks.read(k, &v));
            }
            for (k, v) in (Look { tint: Some(t), ..Default::default() }).lines() {
                assert!(look.read(k, &v));
            }
            assert_eq!((marks.tint, look.tint), (Some(t), Some(t)));
        }
        assert_eq!(Tint::parse("#00ab09"), Some(Tint::Custom(0x00ab09)));
        for bad in ["#abc", "#+abcd1", "#0011zz", "#ffffffff", "00ab09"] {
            assert_eq!(Tint::parse(bad), None);
        }
    }

    #[test]
    fn every_color_can_be_seen_on_both_themes() {
        for (name, t) in Tint::ALL {
            assert!(contrast(t.rgb(false), 0xe8_e8e8) >= 3.0, "{name} on light");
            assert!(contrast(t.rgb(true), 0x2b_2b2b) >= 3.0, "{name} on dark");
        }
    }
}
