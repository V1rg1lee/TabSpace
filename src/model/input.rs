//! What can start a command: a shortcut, a corner of the screen, the wheel on an edge, or a gesture. Rules only: nothing
//! here looks at the mouse.

use crate::model::bar::Side;
use crate::model::command::{Call, Care, find};
use crate::model::geom::Rect;
use crate::model::look::{SIDES, name_of, named};
use crate::model::shortcut::Shortcut;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [(&str, Self); 4] = [
        ("top-left", Self::TopLeft),
        ("top-right", Self::TopRight),
        ("bottom-left", Self::BottomLeft),
        ("bottom-right", Self::BottomRight),
    ];
}

/// Direction of a gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

impl Way {
    pub const ALL: [(&str, Self); 4] =
        [("left", Self::Left), ("right", Self::Right), ("up", Self::Up), ("down", Self::Down)];
}

/// Direction of the wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Roll {
    Up,
    Down,
}

impl Roll {
    pub const ALL: [(&str, Self); 2] = [("up", Self::Up), ("down", Self::Down)];
}

/// What starts a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Keys(Shortcut),
    Corner(Corner),
    /// The wheel, with the pointer on this edge of a screen.
    Wheel(Side, Roll),
    Gesture(Way),
}

impl Trigger {
    pub fn parse(text: &str) -> Option<Self> {
        let word = text.trim().to_ascii_lowercase();
        if let Some(c) = word.strip_prefix("corner-") {
            return named(&Corner::ALL, c).map(Self::Corner);
        }
        if let Some(w) = word.strip_prefix("gesture-") {
            return named(&Way::ALL, w).map(Self::Gesture);
        }
        if let Some((side, roll)) = word.strip_prefix("wheel-").and_then(|w| w.split_once('-')) {
            return Some(Self::Wheel(named(&SIDES, side)?, named(&Roll::ALL, roll)?));
        }
        Shortcut::parse(&word).map(Self::Keys)
    }
    pub const fn keys(self) -> Option<Shortcut> {
        if let Self::Keys(s) = self { Some(s) } else { None }
    }
}

impl fmt::Display for Trigger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keys(s) => write!(f, "{s}"),
            Self::Corner(c) => write!(f, "corner-{}", name_of(&Corner::ALL, c)),
            Self::Wheel(side, roll) => write!(f, "wheel-{}-{}", name_of(&SIDES, side), name_of(&Roll::ALL, roll)),
            Self::Gesture(w) => write!(f, "gesture-{}", name_of(&Way::ALL, w)),
        }
    }
}

/// A trigger and what it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub trigger: Trigger,
    pub call: Call,
}

impl Binding {
    /// `None` too for a command that closes something and that a corner, an edge or a gesture could start by accident.
    pub fn new(trigger: Trigger, call: Call) -> Option<Self> {
        let safe = trigger.keys().is_some() || call.id.get().care == Care::Free;
        safe.then_some(Self { trigger, call })
    }
    /// `Ctrl+Alt+F5 workspaces.restore coding-1`. A shortcut may be written with spaces.
    pub fn parse(text: &str) -> Option<Self> {
        let mut at = 0;
        for word in text.split_whitespace() {
            at += text[at..].find(word)?;
            if find(word).is_some() {
                return Self::new(Trigger::parse(&text[..at])?, Call::parse(&text[at..])?);
            }
            at += word.len();
        }
        None
    }
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.trigger, self.call)
    }
}

/// Keys held while something else is done. None at all is a valid choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Held {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Held {
    pub fn parse(text: &str) -> Option<Self> {
        let mut h = Self::default();
        if text.trim().eq_ignore_ascii_case("none") {
            return Some(h);
        }
        for w in text.split('+') {
            let key = match w.trim().to_ascii_lowercase().as_str() {
                "ctrl" => &mut h.ctrl,
                "alt" => &mut h.alt,
                "shift" => &mut h.shift,
                "win" => &mut h.win,
                _ => return None,
            };
            if std::mem::replace(key, true) {
                return None;
            }
        }
        Some(h)
    }
}

impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let all = [(self.ctrl, "Ctrl"), (self.alt, "Alt"), (self.shift, "Shift"), (self.win, "Win")];
        let on: Vec<&str> = all.iter().filter(|k| k.0).map(|k| k.1).collect();
        f.write_str(&if on.is_empty() { "none".to_owned() } else { on.join("+") })
    }
}

/// Kinds of input that an application can be spared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Shortcuts,
    Corners,
    Edges,
    Gestures,
}

impl Kind {
    pub const ALL: [(&str, Self); 4] = [
        ("shortcuts", Self::Shortcuts),
        ("corners", Self::Corners),
        ("edges", Self::Edges),
        ("gestures", Self::Gestures),
    ];
}

/// An application left alone by some kinds of input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quiet {
    /// See [`crate::model::app_id::AppId::key`].
    pub app: String,
    kinds: [bool; Kind::ALL.len()],
}

impl Quiet {
    pub fn new(app: &str, kinds: &[Kind]) -> Self {
        let mut q = Self { app: app.trim().to_lowercase(), kinds: [false; Kind::ALL.len()] };
        kinds.iter().for_each(|&k| q.set(k, true));
        q
    }
    /// `game.exe corners edges`. The name of a program may have spaces.
    pub fn parse(text: &str) -> Option<Self> {
        let (mut app, mut kinds) = (text.trim(), Vec::new());
        while let Some((before, kind)) =
            app.rsplit_once(char::is_whitespace).and_then(|(b, w)| Some((b, named(&Kind::ALL, &w.to_lowercase())?)))
        {
            kinds.push(kind);
            app = before.trim_end();
        }
        (!app.is_empty() && !kinds.is_empty()).then(|| Self::new(app, &kinds))
    }
    pub fn has(&self, kind: Kind) -> bool {
        self.kinds[kind as usize]
    }
    pub fn set(&mut self, kind: Kind, on: bool) {
        self.kinds[kind as usize] = on;
    }
    pub fn is_empty(&self) -> bool {
        !self.kinds.contains(&true)
    }
}

impl fmt::Display for Quiet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.app)?;
        Kind::ALL.iter().filter(|k| self.has(k.1)).try_for_each(|k| write!(f, " {}", k.0))
    }
}

/// Corner of a screen under the pointer. `reach`: size of the corner, in pixels. A corner that leads to another screen does
/// not count: the pointer only goes through it.
pub fn corner_at((x, y): (i32, i32), screens: &[Rect], reach: i32) -> Option<(usize, Corner)> {
    let i = screens.iter().position(|s| s.contains(x, y))?;
    let s = screens[i];
    let free = |x, y| !screens.iter().any(|o| o.contains(x, y));
    let (left, right) = (x < s.l + reach, x >= s.r - reach);
    let (top, bottom) = (y < s.t + reach, y >= s.b - reach);
    let corner = match (left, right, top, bottom) {
        (true, _, true, _) => Corner::TopLeft,
        (_, true, true, _) => Corner::TopRight,
        (true, _, _, true) => Corner::BottomLeft,
        (_, true, _, true) => Corner::BottomRight,
        _ => return None,
    };
    let (cx, beyond_x) = if left { (s.l, s.l - 1) } else { (s.r - 1, s.r) };
    let (cy, beyond_y) = if top { (s.t, s.t - 1) } else { (s.b - 1, s.b) };
    (free(beyond_x, cy) && free(cx, beyond_y)).then_some((i, corner))
}

/// Edge of a screen under the pointer, away from the corners, with nothing beyond.
pub fn edge_at((x, y): (i32, i32), screens: &[Rect], corner: i32) -> Option<Side> {
    let s = *screens.iter().find(|s| s.contains(x, y))?;
    let free = |x, y| !screens.iter().any(|o| o.contains(x, y));
    let (inside_x, inside_y) = ((s.l + corner..s.r - corner).contains(&x), (s.t + corner..s.b - corner).contains(&y));
    [
        (Side::Left, x == s.l && inside_y, (s.l - 1, y)),
        (Side::Right, x == s.r - 1 && inside_y, (s.r, y)),
        (Side::Top, y == s.t && inside_x, (x, s.t - 1)),
        (Side::Bottom, y == s.b - 1 && inside_x, (x, s.b)),
    ]
    .into_iter()
    .find(|(_, on, beyond)| *on && free(beyond.0, beyond.1))
    .map(|e| e.0)
}

/// What the pointer does in a corner. A corner starts something once per visit.
#[derive(Debug, Clone, Copy, Default)]
pub struct Dwell {
    /// Corner of the visit, and when the pointer began to rest there.
    at: Option<((usize, Corner), u64)>,
    /// Nothing more until the pointer leaves.
    spent: bool,
    /// When a corner last started something.
    last: Option<u64>,
}

/// Time between two corners, in milliseconds.
const COOLDOWN: u64 = 800;

impl Dwell {
    /// Size of the corner to look at: once used, the pointer must go further to leave it than it had to come.
    pub fn reach(&self, normal: i32) -> i32 {
        if self.at.is_some() { normal * 4 } else { normal }
    }
    /// `ready`: the keys asked for are held. `free`: nothing is being dragged, no game is on screen.
    pub fn step(
        &mut self,
        now: u64,
        place: Option<(usize, Corner)>,
        ready: bool,
        free: bool,
        delay: u64,
    ) -> Option<Corner> {
        let Some(place) = place else {
            (self.at, self.spent) = (None, false);
            return None;
        };
        if self.at.map(|a| a.0) != Some(place) {
            (self.at, self.spent) = (Some((place, now)), false);
        }
        // Something dropped in a corner must not start anything afterwards.
        self.spent |= !free;
        if !ready {
            self.at = Some((place, now));
        }
        let since = self.at.map_or(now, |a| a.1);
        if self.spent
            || now.saturating_sub(since) < delay
            || self.last.is_some_and(|l| now.saturating_sub(l) < COOLDOWN)
        {
            return None;
        }
        (self.spent, self.last) = (true, Some(now));
        Some(place.1)
    }
    /// Part of the wait already done, from 0 to 1, if a corner is about to start something.
    pub fn progress(&self, now: u64, delay: u64) -> Option<f64> {
        let (_, since) = self.at.filter(|_| !self.spent)?;
        Some((now.saturating_sub(since) as f64 / delay.max(1) as f64).min(1.0))
    }
}

/// Notches of a wheel. A precise one sends parts of a notch.
#[derive(Debug, Clone, Copy, Default)]
pub struct Notches(i32);

/// What Windows sends for one notch.
const NOTCH: i32 = 120;

impl Notches {
    /// Takes one movement. At most one notch at a time comes out: nobody wants to jump over five desktops.
    pub fn add(&mut self, delta: i32) -> Option<Roll> {
        if self.0.signum() * delta.signum() < 0 {
            self.0 = 0;
        }
        self.0 += delta;
        if self.0.abs() < NOTCH {
            return None;
        }
        let roll = if self.0 > 0 { Roll::Up } else { Roll::Down };
        self.0 = 0;
        Some(roll)
    }
}

/// Direction of a movement of at least `least` pixels. A slanted one says nothing.
pub fn way((dx, dy): (i32, i32), least: i32) -> Option<Way> {
    let (x, y) = (dx.abs(), dy.abs());
    if x.max(y) < least.max(1) || x.min(y) * 2 > x.max(y) {
        return None;
    }
    Some(match (x > y, dx > 0, dy > 0) {
        (true, true, _) => Way::Right,
        (true, false, _) => Way::Left,
        (false, _, true) => Way::Down,
        (false, _, false) => Way::Up,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::command::{Arg, Id};

    #[test]
    fn a_binding_is_read_back() {
        for text in [
            "Ctrl+Alt+F5 workspaces.restore coding-1",
            "corner-top-left mission-control.open",
            "wheel-left-up spaces.previous",
            "gesture-right tabs.next",
            "Win+F6 spaces.switch 1f2e|My Space",
            "Ctrl+Alt+K groups.color",
        ] {
            assert_eq!(Binding::parse(text).map(|b| b.to_string()).as_deref(), Some(text));
        }
        let b = Binding::parse("ctrl + alt + f5  groups.color  red").expect("spaces are allowed");
        assert_eq!(b.call, Call::with(Id::ColorGroup, Arg::Word("red".into())));
    }

    #[test]
    fn a_wrong_binding_is_refused() {
        for bad in [
            "",
            "Ctrl+Alt+F5",
            "tabs.next",
            "A tabs.next",
            "corner-middle tabs.next",
            "wheel-left tabs.next",
            "wheel-left-in tabs.next",
            "gesture-round tabs.next",
            "Ctrl+Alt+F5 tabs.fly",
            "Ctrl+Alt+F5 tabs.next now",
            // A pointer that rests in a corner must not close anything.
            "corner-top-left application.quit",
            "gesture-down tabs.close",
            "wheel-top-up tabs.close-others",
        ] {
            assert_eq!(Binding::parse(bad), None, "{bad}");
        }
        assert!(Binding::parse("Ctrl+Alt+F5 tabs.close").is_some(), "keys are pressed on purpose");
    }

    #[test]
    fn keys_held_are_read_back() {
        for text in ["none", "Ctrl", "Ctrl+Shift", "Ctrl+Alt+Shift+Win"] {
            assert_eq!(Held::parse(text).map(|h| h.to_string()).as_deref(), Some(text));
        }
        for bad in ["", "ctrl+", "a", "ctrl+ctrl", "ctrl+none"] {
            assert_eq!(Held::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn an_application_is_left_alone_only_for_what_was_asked() {
        let q = Quiet::parse("My Game.exe Corners edges").expect("valid");
        assert_eq!((q.app.as_str(), q.to_string().as_str()), ("my game.exe", "my game.exe corners edges"));
        assert!(q.has(Kind::Corners) && q.has(Kind::Edges) && !q.has(Kind::Shortcuts) && !q.has(Kind::Gestures));
        assert_eq!(Quiet::parse(&q.to_string()), Some(q));
        assert!(["", "corners", "game.exe", "game.exe loudly"].iter().all(|t| Quiet::parse(t).is_none()));
    }

    /// A small screen on the left of a taller one.
    const SCREENS: [Rect; 2] = [Rect::new(0, 0, 1920, 1080), Rect::new(-1280, 0, 0, 1024)];

    #[test]
    fn only_the_corners_that_stop_the_pointer_count() {
        let at = |x, y| corner_at((x, y), &SCREENS, 4);
        assert_eq!(at(1919, 0), Some((0, Corner::TopRight)));
        assert_eq!(at(1917, 1078), Some((0, Corner::BottomRight)));
        assert_eq!(at(-1280, 1023), Some((1, Corner::BottomLeft)));
        assert_eq!((at(0, 0), at(-1, 0), at(-1, 1023)), (None, None, None), "these lead to the other screen");
        // Lower than the end of the other screen: the pointer does stop here.
        assert_eq!(at(0, 1079), Some((0, Corner::BottomLeft)));
        assert_eq!((at(960, 0), at(1900, 20), at(5000, 0)), (None, None, None));
    }

    #[test]
    fn an_edge_between_two_screens_is_not_an_edge() {
        let at = |x, y| edge_at((x, y), &SCREENS, 4);
        assert_eq!((at(-1280, 500), at(1919, 500)), (Some(Side::Left), Some(Side::Right)));
        assert_eq!((at(600, 0), at(600, 1079)), (Some(Side::Top), Some(Side::Bottom)));
        assert_eq!((at(0, 500), at(-1, 500)), (None, None), "between the screens");
        assert_eq!(at(0, 1050), Some(Side::Left), "below the end of the other screen");
        assert_eq!((at(1919, 2), at(1, 500)), (None, None), "corner, and beside the edge");
    }

    const HERE: Option<(usize, Corner)> = Some((0, Corner::TopLeft));

    #[test]
    fn a_corner_starts_once_after_the_wait() {
        let mut d = Dwell::default();
        assert_eq!(d.step(0, HERE, true, true, 300), None);
        assert_eq!(d.step(200, HERE, true, true, 300), None);
        assert!(d.progress(150, 300).is_some_and(|p| (p - 0.5).abs() < 0.01));
        assert_eq!(d.step(300, HERE, true, true, 300), Some(Corner::TopLeft));
        assert_eq!((d.step(5000, HERE, true, true, 300), d.progress(5000, 300)), (None, None), "still the same visit");
        d.step(5100, None, true, true, 300);
        d.step(5200, HERE, true, true, 300);
        assert_eq!(d.step(5600, HERE, true, true, 300), Some(Corner::TopLeft), "another visit");
    }

    #[test]
    fn leaving_or_dragging_cancels_a_corner() {
        let mut d = Dwell::default();
        d.step(0, HERE, true, true, 300);
        d.step(250, None, true, true, 300);
        assert_eq!(d.step(400, HERE, true, true, 300), None, "crossed twice, never rested");
        let mut d = Dwell::default();
        d.step(0, HERE, true, false, 300);
        assert_eq!(d.step(900, HERE, true, true, 300), None, "something was dropped there");
        let mut d = Dwell::default();
        d.step(0, HERE, false, true, 300);
        d.step(1000, HERE, false, true, 300);
        assert_eq!(d.step(1100, HERE, true, true, 300), None, "the keys come first, then the wait");
        assert_eq!(d.step(1400, HERE, true, true, 300), Some(Corner::TopLeft));
    }

    #[test]
    fn two_corners_need_some_time_between_them() {
        let mut d = Dwell::default();
        d.step(0, HERE, true, true, 0);
        d.step(10, None, true, true, 0);
        assert_eq!(d.step(100, HERE, true, true, 0), None);
        assert_eq!(d.step(900, HERE, true, true, 0), Some(Corner::TopLeft));
        assert_eq!((Dwell::default().reach(4), d.reach(4)), (4, 16));
    }

    #[test]
    fn a_wheel_gives_whole_notches_one_at_a_time() {
        let mut n = Notches::default();
        assert_eq!((n.add(120), n.add(-120)), (Some(Roll::Up), Some(Roll::Down)));
        assert_eq!((n.add(50), n.add(50), n.add(50), n.add(50)), (None, None, Some(Roll::Up), None));
        assert_eq!((n.add(-60), n.add(-60)), (None, Some(Roll::Down)), "the other way starts again from nothing");
        assert_eq!((n.add(600), n.add(60)), (Some(Roll::Up), None), "a strong movement is still one step");
    }

    #[test]
    fn a_gesture_is_long_and_straight() {
        assert_eq!((way((100, 10), 60), way((-100, 40), 60)), (Some(Way::Right), Some(Way::Left)));
        assert_eq!((way((5, -80), 60), way((-30, 80), 60)), (Some(Way::Up), Some(Way::Down)));
        assert_eq!((way((40, 0), 60), way((80, 70), 60), way((0, 0), 0)), (None, None, None));
    }
}
