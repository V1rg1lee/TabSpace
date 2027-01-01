//! Geometry of the groups: pure computations, without any call to Windows.

/// Rectangle in physical pixels, right and bottom edges excluded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl crate::model::text::Direction {
    /// Reflect logical component bounds once, before both painting and hit testing.
    /// Window positions and screen edges always stay in physical coordinates.
    pub(crate) const fn place(self, parent: Rect, child: Rect) -> Rect {
        match self {
            Self::Ltr => child,
            Self::Rtl => Rect { l: parent.l + (parent.r - child.r), r: parent.r - (child.l - parent.l), ..child },
        }
    }

    pub(crate) const fn start(self, r: Rect) -> i32 {
        match self {
            Self::Ltr => r.l,
            Self::Rtl => r.r,
        }
    }
}

impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Self { l, t, r, b }
    }
    pub const fn w(self) -> i32 {
        self.r - self.l
    }
    pub const fn h(self) -> i32 {
        self.b - self.t
    }
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self::new(self.l + dx, self.t + dy, self.r + dx, self.b + dy)
    }
    /// True if each edge differs by at most `tol` pixels.
    pub fn close_to(self, o: Self, tol: i32) -> bool {
        [self.l - o.l, self.t - o.t, self.r - o.r, self.b - o.b].iter().all(|d| d.abs() <= tol)
    }
    /// Smallest rectangle that holds both.
    pub fn with(self, o: Self) -> Self {
        Self { l: self.l.min(o.l), t: self.t.min(o.t), r: self.r.max(o.r), b: self.b.max(o.b) }
    }
    pub const fn covers(self, o: Self) -> bool {
        self.l <= o.l && self.t <= o.t && self.r >= o.r && self.b >= o.b
    }
}

/// Invisible borders of a window: difference between its rectangle and its visible part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Margins {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Margins {
    pub const fn between(window: Rect, visible: Rect) -> Self {
        Self { l: visible.l - window.l, t: visible.t - window.t, r: window.r - visible.r, b: window.b - visible.b }
    }
    /// Visible part of a window whose rectangle is `window`.
    pub const fn within(self, window: Rect) -> Rect {
        Rect::new(window.l + self.l, window.t + self.t, window.r - self.r, window.b - self.b)
    }
    /// Window rectangle whose visible part will be exactly `visible`.
    pub const fn around(self, visible: Rect) -> Rect {
        Rect::new(visible.l - self.l, visible.t - self.t, visible.r + self.r, visible.b + self.b)
    }
}

/// Brings a remembered frame, whose screen may be gone, back into the work area.
pub fn bring_into(frame: Rect, work: Rect) -> Rect {
    let (w, h) = (frame.w().clamp(1, work.w().max(1)), frame.h().clamp(1, work.h().max(1)));
    let (l, t) = (frame.l.clamp(work.l, work.r - w), frame.t.clamp(work.t, work.b - h));
    Rect::new(l, t, l + w, t + h)
}

/// Off-screen position for a window of rectangle `r` shown on `screen`.
///
/// The nearest screen stays `screen`, if possible: Windows ties to it the density announced to the
/// application and the taskbar that shows its button.
pub fn parking_spot(r: Rect, screen: Rect, all: &[Rect]) -> (i32, i32) {
    /// Wide enough for the shadow Windows draws around a window.
    const GAP: i32 = 64;
    let b = all.iter().fold(screen, |a, s| Rect::new(a.l.min(s.l), a.t.min(s.t), a.r.max(s.r), a.b.max(s.b)));
    let spots = [(r.l, b.b + GAP), (r.l, b.t - GAP - r.h()), (b.l - GAP - r.w(), r.t), (b.r + GAP, r.t)];
    let far = |(x, y): (i32, i32), s: Rect| {
        let dx = i64::from((s.l - x - r.w()).max(x - s.r).max(0));
        let dy = i64::from((s.t - y - r.h()).max(y - s.b).max(0));
        dx * dx + dy * dy
    };
    let near = |&p: &(i32, i32)| all.iter().all(|&s| s == screen || far(p, screen) < far(p, s));
    spots.into_iter().find(near).unwrap_or(spots[0])
}

/// Converts a logical size (96 dpi) to physical pixels.
pub const fn scale(v: i32, dpi: u32) -> i32 {
    (v * dpi as i32 + 48) / 96
}

/// The same place on another screen: same distance from its corner, as a part of the work area, and same logical size.
pub fn carry_over(r: Rect, from: (Rect, u32), to: (Rect, u32)) -> Rect {
    let ((a, da), (b, db)) = (from, to);
    // To the nearest: rounded down, a window would lose a pixel each time it goes there and back.
    let part = |v: i32, by: i64, of: i64| ((2 * i64::from(v) * by + of).div_euclid(2 * of.max(1))) as i32;
    let size = |v: i32| part(v, i64::from(db), i64::from(da));
    let at = |v: i32, a: i32, b: i32| part(v, i64::from(b), i64::from(a));
    let (l, t) = (b.l + at(r.l - a.l, a.w(), b.w()), b.t + at(r.t - a.t, a.h(), b.h()));
    bring_into(Rect::new(l, t, l + size(r.w()), t + size(r.h())), b)
}

/// Rectangle of size `w` × `h` hanging from the pointer by its title bar, inside the work area.
pub fn under_pointer((x, y): (i32, i32), (w, h): (i32, i32), grip: (i32, i32), work: Rect) -> Rect {
    let l = x - grip.0.clamp(0, (w - 1).max(0));
    bring_into(Rect::new(l, y - grip.1, l + w, y - grip.1 + h), work)
}

/// Edge of the screen where a group is dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dock {
    Full,
    Left,
    Right,
}

impl Dock {
    /// Edge of `screen` touched by a pointer. An edge shared with another screen, as told by `elsewhere`, is only a way
    /// through.
    pub fn at((x, y): (i32, i32), screen: Rect, elsewhere: impl Fn(i32, i32) -> bool) -> Option<Self> {
        if !screen.contains(x, y) {
            None
        } else if y == screen.t && !elsewhere(x, y - 1) {
            Some(Self::Full)
        } else if x == screen.l && !elsewhere(x - 1, y) {
            Some(Self::Left)
        } else if x == screen.r - 1 && !elsewhere(x + 1, y) {
            Some(Self::Right)
        } else {
            None
        }
    }
    /// Part of the work area given to the group, bar included.
    pub const fn cell(self, work: Rect) -> Rect {
        let middle = work.l + work.w() / 2;
        match self {
            Self::Full => work,
            Self::Left => Rect { r: middle, ..work },
            Self::Right => Rect { l: middle, ..work },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_does_not_shrink_when_it_goes_there_and_back() {
        let (a, b) = ((Rect::new(0, 0, 1920, 1020), 120), (Rect::new(-1280, 0, 0, 984), 96));
        for w in 300..900 {
            let start = Rect::new(200 + w % 7, 100 + w % 5, 200 + w % 7 + w, 100 + w % 5 + w / 2);
            let once = carry_over(carry_over(start, a, b), b, a);
            let off = [once.l - start.l, once.t - start.t, once.w() - start.w(), once.h() - start.h()];
            assert!(off.iter().all(|d| d.abs() <= 1), "{start:?} became {once:?}");
            let mut r = once;
            for _ in 0..50 {
                r = carry_over(carry_over(r, a, b), b, a);
            }
            assert_eq!(r, once, "{start:?} drifts");
        }
    }

    #[test]
    fn a_window_keeps_its_logical_size_on_another_screen() {
        let (a, b) = ((Rect::new(0, 0, 1920, 1040), 120), (Rect::new(-1280, 0, 0, 984), 96));
        let r = Rect::new(480, 260, 980, 760);
        let there = carry_over(r, a, b);
        assert_eq!((there.w(), there.h()), (400, 400));
        assert!(b.0.covers(there));
        assert_eq!((there.l, there.t), (-960, 246));
        // Too large for the other screen, it takes all of it.
        assert_eq!(
            carry_over(Rect::new(0, 0, 1920, 1040), a, (Rect::new(0, 0, 800, 600), 96)),
            Rect::new(0, 0, 800, 600)
        );
    }

    #[test]
    fn only_the_outer_edges_dock_and_the_halves_share_the_work_area() {
        let (a, b) = (Rect::new(0, 0, 1920, 1080), Rect::new(1920, 0, 3840, 1080));
        let on = |p, s| Dock::at(p, s, |x, y| a.contains(x, y) || b.contains(x, y));
        assert_eq!(on((0, 500), a), Some(Dock::Left));
        assert_eq!(on((1919, 500), a), None, "way to the second screen");
        assert_eq!(on((1920, 500), b), None);
        assert_eq!(on((3839, 500), b), Some(Dock::Right));
        assert_eq!((on((900, 0), a), on((900, 1), a), on((0, 0), a)), (Some(Dock::Full), None, Some(Dock::Full)));
        let work = Rect::new(-1921, 40, 0, 1080);
        let (l, r) = (Dock::Left.cell(work), Dock::Right.cell(work));
        assert_eq!((l.l, l.r, r.r), (work.l, r.l, work.r));
        assert_eq!(Dock::Full.cell(work), work);
    }

    #[test]
    fn a_detached_window_stays_inside_the_screen() {
        let work = Rect::new(0, 0, 1920, 1040);
        let r = under_pointer((1900, 1030), (800, 600), (300, 14), work);
        assert!(work.covers(r) && (r.w(), r.h()) == (800, 600));
        assert_eq!(under_pointer((500, 300), (800, 600), (300, 14), work), Rect::new(200, 286, 1000, 886));
    }

    #[test]
    fn a_parked_window_is_off_every_screen_and_nearest_to_its_own() {
        let (a, b) = (Rect::new(0, 0, 1920, 1080), Rect::new(1920, -130, 5360, 1310));
        let gap = |p: Rect, s: Rect| {
            let (dx, dy) = ((s.l - p.r).max(p.l - s.r).max(0), (s.t - p.b).max(p.t - s.b).max(0));
            dx * dx + dy * dy
        };
        for (r, own, other) in [
            (Rect::new(500, 200, 1400, 800), a, b),
            (Rect::new(1000, 100, 1910, 1070), a, b),
            (Rect::new(1930, 0, 2900, 700), b, a),
            (Rect::new(-300, 900, 400, 1400), a, b),
        ] {
            let (x, y) = parking_spot(r, own, &[a, b]);
            let p = Rect::new(x, y, x + r.w(), y + r.h());
            assert!(gap(p, own) > 0 && gap(p, other) > gap(p, own), "{r:?} parked at {p:?}");
        }
        assert_eq!(parking_spot(Rect::new(10, 10, 110, 110), a, &[a]), (10, 1144));
    }

    #[test]
    fn margins_round_trip() {
        let (win, vis) = (Rect::new(93, 100, 507, 407), Rect::new(100, 100, 500, 400));
        assert_eq!(Margins::between(win, vis).around(vis), win);
    }

    #[test]
    fn a_frame_from_a_missing_monitor_comes_back_whole() {
        let work = Rect::new(0, 0, 1920, 1032);
        for f in [Rect::new(5000, 40, 5800, 600), Rect::new(-3000, -900, -100, 2000), Rect::default()] {
            assert!(work.covers(bring_into(f, work)), "{f:?}");
        }
        let inside = Rect::new(10, 20, 500, 600);
        assert_eq!(bring_into(inside, work), inside);
    }
}
