//! Gestures of the mouse: one to four movements in a row, each to the left, to the right, up or down.
//!
//! Rules only. A doubt is never decided in favour of a command: a slanted movement, one too many, or a way back that is not
//! part of the gesture gives something that no command waits for.

use crate::model::look::{name_of, named};
use std::fmt;

/// Movements of a gesture, at most. Nobody remembers a longer one.
pub const MOST: usize = 4;

/// Direction of a movement.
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

    const fn arrow(self) -> char {
        match self {
            Self::Left => '\u{2190}',
            Self::Right => '\u{2192}',
            Self::Up => '\u{2191}',
            Self::Down => '\u{2193}',
        }
    }

    /// How far `d` goes this way, and how far it goes aside.
    const fn split(self, (dx, dy): (i32, i32)) -> (i32, i32) {
        match self {
            Self::Left => (-dx, dy.abs()),
            Self::Right => (dx, dy.abs()),
            Self::Up => (-dy, dx.abs()),
            Self::Down => (dy, dx.abs()),
        }
    }
}

/// Movements in their order. Two in a row are never the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shape([Option<Way>; MOST]);

impl From<Way> for Shape {
    fn from(w: Way) -> Self {
        Self([Some(w), None, None, None])
    }
}

impl Shape {
    pub fn ways(&self) -> impl Iterator<Item = Way> + '_ {
        self.0.iter().map_while(|w| *w)
    }
    pub fn len(&self) -> usize {
        self.ways().count()
    }
    /// Never true: a gesture has a movement.
    pub fn is_empty(&self) -> bool {
        self.0[0].is_none()
    }
    fn last(&self) -> Option<Way> {
        self.ways().last()
    }
    /// The same with one more movement, if it can have it.
    pub fn then(mut self, way: Way) -> Option<Self> {
        let n = self.len();
        (n < MOST && self.last() != Some(way)).then(|| {
            self.0[n] = Some(way);
            self
        })
    }
    /// The same without its last movement. `None` if it was the only one.
    pub fn shorter(mut self) -> Option<Self> {
        let n = self.len();
        (n > 1).then(|| {
            self.0[n - 1] = None;
            self
        })
    }
    /// `down-right`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut words = text.split('-').map(|w| named(&Way::ALL, w));
        let first = Self::from(words.next()??);
        words.try_fold(first, |s, w| s.then(w?))
    }
    pub fn arrows(&self) -> String {
        self.ways().map(Way::arrow).collect()
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, w) in self.ways().enumerate() {
            write!(f, "{}{}", if i > 0 { "-" } else { "" }, name_of(&Way::ALL, &w))?;
        }
        Ok(())
    }
}

/// How straight a movement must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Care {
    Loose,
    #[default]
    Normal,
    Strict,
}

impl Care {
    pub const ALL: [(&str, Self); 3] = [("loose", Self::Loose), ("normal", Self::Normal), ("strict", Self::Strict)];

    /// Part of its length that a movement may go aside, in hundredths.
    const fn aside(self) -> i64 {
        match self {
            Self::Loose => 70,
            Self::Normal => 50,
            Self::Strict => 25,
        }
    }
    fn allows(self, along: i32, aside: i32) -> bool {
        i64::from(aside) * 100 <= i64::from(along) * self.aside()
    }
}

/// Direction of a movement of at least `least` pixels. A slanted one says nothing.
pub fn way((dx, dy): (i32, i32), least: i32, care: Care) -> Option<Way> {
    Way::ALL.iter().map(|w| w.1).find(|w| {
        let (along, aside) = w.split((dx, dy));
        along >= least.max(1) && along > aside && care.allows(along, aside)
    })
}

/// What the movement says so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// Too short to mean anything.
    Nothing,
    Shape(Shape),
    /// Slanted, or longer than any gesture: no command, unless what follows makes it clear.
    Unclear,
}

/// Reads a movement point after point.
#[derive(Debug, Clone)]
pub struct Reader {
    least: i32,
    care: Care,
    shape: Option<Shape>,
    /// Where the present movement began, and the furthest it went.
    from: (i32, i32),
    far: (i32, i32),
    /// More movements than a gesture has: nothing can save it.
    lost: bool,
}

const fn minus(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0 - b.0, a.1 - b.1)
}

impl Reader {
    pub const fn new(from: (i32, i32), least: i32, care: Care) -> Self {
        Self { least, care, shape: None, from, far: from, lost: false }
    }

    pub fn at(&mut self, p: (i32, i32)) -> Reading {
        if self.lost {
            return Reading::Unclear;
        }
        let Some(shape) = self.shape else {
            let d = minus(p, self.from);
            let Some(w) = way(d, self.least, self.care) else {
                // Slanted from the start.
                let long = d.0.abs().max(d.1.abs()) >= self.least.max(1) * 2;
                return if long { Reading::Unclear } else { Reading::Nothing };
            };
            (self.shape, self.far) = (Some(w.into()), p);
            return Reading::Shape(w.into());
        };
        let Some(now) = shape.last() else { return Reading::Unclear };
        // A turn that still goes on a little in the same direction is a turn.
        let (on, aside) = now.split(minus(p, self.far));
        if on > 0 && on >= aside {
            self.far = p;
        }
        let d = minus(p, self.far);
        if let Some(next) = way(d, self.least, self.care) {
            (self.from, self.far) = (self.far, p);
            self.shape = shape.then(next);
            self.lost = self.shape.is_none();
            return self.shape.map_or(Reading::Unclear, Reading::Shape);
        }
        let (along, aside) = now.split(minus(self.far, self.from));
        let wandering = d.0.abs().max(d.1.abs()) >= self.least.max(1) * 3 / 2;
        if wandering || !self.care.allows(along, aside) { Reading::Unclear } else { Reading::Shape(shape) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes through these points by steps of 7 pixels, and gives the last answer.
    fn read(care: Care, points: &[(i32, i32)]) -> Reading {
        let mut r = Reader::new((0, 0), 60, care);
        let (mut at, mut last) = ((0, 0), Reading::Nothing);
        for &to in points {
            let d = minus(to, at);
            let n = (d.0.abs().max(d.1.abs()) / 7).max(1);
            for i in 1..=n {
                last = r.at((at.0 + d.0 * i / n, at.1 + d.1 * i / n));
            }
            at = to;
        }
        last
    }
    fn shape(text: &str) -> Reading {
        Reading::Shape(Shape::parse(text).expect("a gesture"))
    }

    #[test]
    fn one_movement_is_read_as_before() {
        let way = |d, least| way(d, least, Care::Normal);
        assert_eq!((way((100, 10), 60), way((-100, 40), 60)), (Some(Way::Right), Some(Way::Left)));
        assert_eq!((way((5, -80), 60), way((-30, 80), 60)), (Some(Way::Up), Some(Way::Down)));
        assert_eq!((way((40, 0), 60), way((80, 70), 60), way((0, 0), 0)), (None, None, None));
        assert_eq!(read(Care::Normal, &[(200, 12)]), shape("right"));
        assert_eq!(read(Care::Normal, &[(200, 0), (160, 0)]), shape("right"), "the hand comes back a little");
        assert_eq!(read(Care::Normal, &[(40, 10)]), Reading::Nothing);
    }

    #[test]
    fn several_movements_make_one_gesture() {
        for (points, want) in [
            (&[(0, 150), (150, 150)][..], "down-right"),
            (&[(0, -150), (-150, -160)], "up-left"),
            (&[(150, 0), (0, 5)], "right-left"),
            (&[(150, 0), (150, 150), (10, 150), (10, 20)], "right-down-left-up"),
            // A round corner, and a hand that is not a ruler.
            (&[(4, 120), (20, 150), (60, 160), (200, 168)], "down-right"),
        ] {
            assert_eq!(read(Care::Normal, points), shape(want), "{want}");
        }
        assert_eq!(read(Care::Normal, &[(0, 150), (40, 150)]), shape("down"), "the second one is too short");
    }

    #[test]
    fn a_doubt_starts_nothing() {
        for points in [
            &[(200, 190)][..],
            // Clear at first, slanted in the end.
            &[(90, 0), (400, 300)],
            // A fifth movement.
            &[(150, 0), (150, 150), (0, 150), (0, 0), (150, 0)],
            &[(0, 150), (150, 290)],
        ] {
            assert_eq!(read(Care::Normal, points), Reading::Unclear, "{points:?}");
        }
        // Back to the start: it is another gesture, not the first one.
        assert_ne!(read(Care::Normal, &[(200, 0), (0, 0)]), shape("right"));
    }

    #[test]
    fn care_says_how_straight_it_must_be() {
        let slanted = [(200, 120)];
        let little = [(200, 70)];
        assert_eq!((read(Care::Loose, &slanted), read(Care::Normal, &slanted)), (shape("right"), Reading::Unclear));
        assert_eq!((read(Care::Normal, &little), read(Care::Strict, &little)), (shape("right"), Reading::Unclear));
    }

    #[test]
    fn text_round_trip() {
        for text in ["left", "down-right", "up-down-up-down"] {
            assert_eq!(Shape::parse(text).map(|s| s.to_string()).as_deref(), Some(text));
        }
        for bad in ["", "left-left", "left-", "up-down-up-down-up", "north"] {
            assert_eq!(Shape::parse(bad), None, "{bad}");
        }
        let s = Shape::parse("down-right").expect("a gesture");
        assert_eq!((s.arrows().as_str(), s.len()), ("\u{2193}\u{2192}", 2));
        assert_eq!((s.shorter(), s.shorter().and_then(Shape::shorter)), (Some(Way::Down.into()), None));
    }
}
