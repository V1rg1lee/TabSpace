//! Geometry of the groups: pure computations, without any call to Windows.

/// Rectangle in physical pixels, right and bottom edges excluded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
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
    /// Window rectangle whose visible part will be exactly `visible`.
    pub const fn around(self, visible: Rect) -> Rect {
        Rect::new(visible.l - self.l, visible.t - self.t, visible.r + self.r, visible.b + self.b)
    }
}

/// Lowers the top of the frame if there is no room left for the bar in the work area.
pub fn fit_below_bar(frame: Rect, work: Rect, bar: i32) -> Rect {
    let top = frame.t.max(work.t + bar);
    Rect { t: top, b: frame.b.max(top + bar * 2), ..frame }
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

/// Frame of a maximized group: the whole work area minus the bar.
pub const fn filled(work: Rect, bar: i32) -> Rect {
    Rect::new(work.l, work.t + bar, work.r, work.b)
}

/// Converts a logical size (96 dpi) to physical pixels.
pub const fn scale(v: i32, dpi: u32) -> i32 {
    (v * dpi as i32 + 48) / 96
}

/// Places of the tabs in a bar: `count` tabs of equal, bounded width.
pub fn tab_rects(count: usize, bar: Rect, dpi: u32) -> Vec<Rect> {
    // The "+" button, then a handle always free to move the group.
    let (pad, plus, grip) = (scale(6, dpi), scale(40, dpi), scale(48, dpi));
    let free = bar.w() - 2 * pad - plus - grip;
    let width = (free / count.max(1) as i32).clamp(scale(44, dpi), scale(240, dpi));
    (0..count as i32).map(|i| Rect::new(bar.l + pad + i * width, bar.t, bar.l + pad + (i + 1) * width, bar.b)).collect()
}

/// Narrowest tab: its icon and some air.
const TAB_MIN: i32 = 44;
/// Below this width for all, the active tab keeps this one, so that its title stays readable.
const TAB_ACTIVE: i32 = 120;

/// Places of everything in a bar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BarLayout {
    /// Name of the group.
    pub name: Option<Rect>,
    /// Index of the first tab shown.
    pub first: usize,
    /// Tabs shown, from `first`.
    pub tabs: Vec<Rect>,
    /// Button that lists all the tabs, if some are not shown.
    pub more: Option<Rect>,
    pub plus: Rect,
}

impl BarLayout {
    /// Place of tab `i`, if it is shown.
    pub fn tab(&self, i: usize) -> Option<Rect> {
        self.tabs.get(i.checked_sub(self.first)?).copied()
    }
    pub fn tab_at(&self, x: i32, y: i32) -> Option<usize> {
        self.tabs.iter().position(|r| r.contains(x, y)).map(|i| i + self.first)
    }
    /// Index where a tab dropped at `x` would go, from 0 to the number of tabs.
    pub fn gap_at(&self, x: i32) -> usize {
        self.first + self.tabs.iter().filter(|r| (r.l + r.r) / 2 < x).count()
    }
    /// Index that the tab at `from`, dragged with the pointer at `x`, takes among the others.
    pub fn slot_for(&self, x: i32, from: usize) -> usize {
        let before = |(i, r): (usize, &Rect)| i + self.first != from && (r.l + r.r) / 2 < x;
        self.first.min(from) + self.tabs.iter().enumerate().filter(|&(i, r)| before((i, r))).count()
    }
    /// Horizontal place of the mark of gap `i`.
    pub fn gap(&self, i: usize) -> i32 {
        let i = i.saturating_sub(self.first);
        self.tabs.get(i).map(|r| r.l).or_else(|| self.tabs.last().map(|r| r.r)).unwrap_or_default()
    }
}

/// Lays a bar out: `count` tabs, `active` among them, scrolled to `first`, after a name `name` pixels wide.
pub fn bar_layout(count: usize, active: usize, first: usize, name: Option<i32>, bar: Rect, dpi: u32) -> BarLayout {
    let s = |v| scale(v, dpi);
    let start = bar.l + s(6);
    let name = name.map(|w| Rect::new(start, bar.t, start + w, bar.b));
    let left = name.map_or(bar.l, |n| n.r);
    // The "+" button, then a handle always free to move the group: as in `tab_rects`.
    let end = bar.r - s(6) - s(40) - s(48);
    let from = left + s(6);
    let free = (end - from).max(s(TAB_MIN));
    let n = count.max(1) as i32;
    let even = tab_rects(count, Rect { l: left, ..bar }, dpi);
    let (first, tabs, more) = if free / n >= s(TAB_ACTIVE) {
        (0, even, None)
    } else if (n - 1) * s(TAB_MIN) + s(TAB_ACTIVE) <= free {
        // Room for all: the active one keeps a readable width, the others share the rest.
        let other = if n > 1 { ((free - s(TAB_ACTIVE)) / (n - 1)).min(s(TAB_ACTIVE)) } else { 0 };
        let mut x = from;
        let tabs = (0..count).map(|i| {
            let w = if i == active { s(TAB_ACTIVE) } else { other };
            x += w;
            Rect::new(x - w, bar.t, x, bar.b)
        });
        (0, tabs.collect(), None)
    } else if count <= 1 || n * s(TAB_MIN) <= free {
        (0, even, None)
    } else {
        let room = free - s(36);
        let shown = (((room - s(TAB_ACTIVE)) / s(TAB_MIN) + 1).max(1) as usize).min(count);
        let first = first.min(count - shown);
        let seen = (first..first + shown).contains(&active) && shown > 1;
        let other = if seen { s(TAB_MIN) } else { (room / shown as i32).max(1) };
        let mut x = from;
        let tabs: Vec<Rect> = (first..first + shown)
            .map(|i| {
                let w = if seen && i == active { room - s(TAB_MIN) * (shown as i32 - 1) } else { other };
                x += w;
                Rect::new(x - w, bar.t, x, bar.b)
            })
            .collect();
        (first, tabs, Some(Rect::new(x, bar.t, x + s(36), bar.b)))
    };
    let after = more.or_else(|| tabs.last().copied()).map_or(from, |r| r.r);
    BarLayout { name, first, tabs, more, plus: Rect::new(after, bar.t, after + s(40), bar.b) }
}

/// First tab to show so that `active` is among the `shown` ones, moving as little as possible.
pub fn reveal(first: usize, shown: usize, active: usize) -> usize {
    first.clamp((active + 1).saturating_sub(shown), active)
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
    fn every_tab_can_be_reached_whatever_their_number_and_the_width() {
        for dpi in [96, 120, 144, 192] {
            for width in [200, 420, 800, 1920, 3440] {
                let bar = Rect::new(0, 0, width, 36);
                for count in 1..=60 {
                    for name in [None, Some(90)] {
                        let mut seen = vec![false; count];
                        for first in 0..count {
                            let l = bar_layout(count, count / 2, first, name, bar, dpi);
                            assert_eq!(l.more.is_some(), l.tabs.len() < count);
                            assert!(l.tabs.windows(2).all(|p| p[0].r == p[1].l && p[0].w() > 0), "{count} in {width}");
                            (0..count).filter(|&i| l.tab(i).is_some()).for_each(|i| seen[i] = true);
                            let r = l.tabs[0];
                            assert_eq!(l.tab_at(r.l, 1), Some(l.first));
                        }
                        assert!(seen.iter().all(|&s| s), "{count} tabs in {width} at {dpi} dpi");
                    }
                }
            }
        }
    }

    #[test]
    fn few_tabs_keep_the_same_place_as_before() {
        let bar = Rect::new(0, 0, 800, 36);
        assert_eq!(bar_layout(3, 0, 0, None, bar, 96).tabs, tab_rects(3, bar, 96));
    }

    #[test]
    fn a_dropped_tab_goes_to_the_nearest_gap() {
        let l = bar_layout(3, 0, 0, None, Rect::new(0, 0, 1000, 36), 96);
        let r = &l.tabs;
        assert_eq!(l.gap_at(r[0].l), 0);
        assert_eq!(l.gap_at(r[0].r - 1), 1);
        assert_eq!(l.gap_at(r[1].l + 1), 1);
        assert_eq!(l.gap_at(999), 3);
        assert_eq!((l.gap(0), l.gap(1), l.gap(3)), (r[0].l, r[1].l, r[2].r));
    }

    #[test]
    fn a_tab_dragged_along_the_bar_settles_at_once() {
        // Many tabs: the dragged one, active, is wider than the others. The place chosen must not change when the
        // tabs are laid out again under a pointer that does not move.
        for (count, width) in [(3, 1000), (12, 800), (5, 420)] {
            let bar = Rect::new(0, 0, width, 36);
            for from in 0..count {
                for x in (0..width).step_by(7) {
                    let to = bar_layout(count, from, 0, None, bar, 96).slot_for(x, from);
                    assert!(to < count, "{to} of {count}");
                    assert_eq!(bar_layout(count, to, 0, None, bar, 96).slot_for(x, to), to, "{count} {from} {x}");
                }
            }
        }
    }

    #[test]
    fn the_active_tab_is_brought_into_view() {
        assert_eq!(reveal(0, 5, 3), 0);
        assert_eq!(reveal(0, 5, 7), 3);
        assert_eq!(reveal(6, 5, 2), 2);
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
    fn a_window_at_the_top_leaves_room_for_the_bar_and_keeps_its_bottom() {
        let work = Rect::new(0, 0, 1920, 1032);
        let got = fit_below_bar(Rect::new(0, 0, 960, 1032), work, 36);
        assert_eq!(got, Rect::new(0, 36, 960, 1032));
        let low = Rect::new(10, 200, 500, 600);
        assert_eq!(fit_below_bar(low, work, 36), low);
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

    #[test]
    fn negative_monitor_coordinates_work() {
        let work = Rect::new(-1428, -1180, 492, -148);
        assert_eq!(filled(work, 36), Rect::new(-1428, -1144, 492, -148));
        assert_eq!(fit_below_bar(Rect::new(-1428, -1180, 0, -400), work, 36).t, -1144);
    }

    #[test]
    fn tabs_do_not_overlap_and_stay_in_order() {
        for n in 1..30 {
            let tabs = tab_rects(n, Rect::new(0, 0, 1200, 36), 96);
            assert_eq!(tabs.len(), n);
            assert!(tabs.windows(2).all(|p| p[0].r == p[1].l), "{n} tabs");
        }
    }
}
