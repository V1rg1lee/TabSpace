//! The switcher without any call to Windows: where its tiles are, and where each key goes.

use crate::model::geom::Rect;

/// Tiles in rows. The whole panel is made for them, and only whole rows are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    count: usize,
    pub cols: usize,
    /// Rows on screen at once.
    pub shown: usize,
    tile: (i32, i32),
    gap: i32,
}

impl Board {
    /// As many columns as fit in `room`, `most` at the most.
    pub fn new(count: usize, room: (i32, i32), most: (usize, usize), tile: (i32, i32), gap: i32) -> Self {
        let fits = |room: i32, tile: i32| ((room + gap) / (tile + gap)).max(1) as usize;
        let cols = fits(room.0, tile.0).min(most.0).min(count.max(1));
        let shown = fits(room.1, tile.1).min(most.1).min(count.max(1).div_ceil(cols));
        Self { count, cols, shown, tile, gap }
    }
    pub fn size(&self) -> (i32, i32) {
        let all = |n: usize, tile: i32| n as i32 * (tile + self.gap) - self.gap;
        (all(self.cols, self.tile.0), all(self.shown, self.tile.1))
    }
    pub fn rows(&self) -> usize {
        self.count.div_ceil(self.cols)
    }
    /// Place of tile `i` from the corner of the board, when row `first` is at the top.
    pub fn place(&self, i: usize, first: usize) -> Option<Rect> {
        let row = (i / self.cols).checked_sub(first).filter(|&r| r < self.shown && i < self.count)?;
        let (l, t) = ((i % self.cols) as i32 * (self.tile.0 + self.gap), row as i32 * (self.tile.1 + self.gap));
        Some(Rect::new(l, t, l + self.tile.0, t + self.tile.1))
    }
}

/// What the keyboard is on: a tile, and one of its tabs once the user went down into them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Spot {
    pub item: usize,
    pub tab: Option<usize>,
}

/// Where to go from there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Go {
    Next,
    Previous,
    /// Into the tabs of a group, else to the row below.
    Down,
    /// Out of the tabs, else to the row above.
    Up,
    First,
    Last,
}

/// Tabs of a tile: their number, 1 for a window alone, and the one in use.
pub type TabsOf = (usize, usize);

impl Spot {
    /// `tabs`: those of every tile.
    #[must_use]
    pub fn go(self, to: Go, tabs: &[TabsOf], cols: usize) -> Self {
        let Some(last) = tabs.len().checked_sub(1) else { return Self::default() };
        let item = |item| Self { item, tab: None };
        let around = |i: usize, n: usize, back: bool| if back { (i + n - 1) % n } else { (i + 1) % n };
        let n = tabs[self.item].0;
        match (to, self.tab) {
            (Go::Next | Go::Previous, Some(t)) => Self { tab: Some(around(t, n, to == Go::Previous)), ..self },
            (Go::Next | Go::Previous, None) => item(around(self.item, last + 1, to == Go::Previous)),
            (Go::Down, None) if n > 1 => Self { tab: Some(tabs[self.item].1.min(n - 1)), ..self },
            (Go::Down, _) if self.item / cols < last / cols => item((self.item + cols).min(last)),
            (Go::Up, None) if self.item >= cols => item(self.item - cols),
            (Go::Up, Some(_)) => item(self.item),
            (Go::First, Some(_)) => Self { tab: Some(0), ..self },
            (Go::Last, Some(_)) => Self { tab: Some(n - 1), ..self },
            (Go::First, None) => item(0),
            (Go::Last, None) => item(last),
            (Go::Down | Go::Up, _) => self,
        }
    }
}

/// Tile chosen when the switcher opens: the one after the place in use, or before it.
pub fn opening(count: usize, used: Option<usize>, back: bool) -> usize {
    match (count, used) {
        (0, _) => 0,
        (n, None) => {
            if back {
                n - 1
            } else {
                0
            }
        }
        (n, Some(i)) => (i + if back { n - 1 } else { 1 }) % n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_never_overlap_and_the_board_is_no_larger_than_its_room() {
        for room in [(1400, 700), (500, 300), (100, 60)] {
            for count in 1..40 {
                let b = Board::new(count, room, (6, 3), (200, 150), 10);
                assert!(b.cols <= 6 && b.shown <= 3 && b.shown <= b.rows());
                let first = b.rows() - b.shown;
                let (w, h) = b.size();
                let all: Vec<Rect> = (0..count).filter_map(|i| b.place(i, first)).collect();
                assert!(!all.is_empty() && b.place(count - 1, first).is_some(), "the last one can be reached");
                for (i, r) in all.iter().enumerate() {
                    assert!(Rect::new(0, 0, w, h).covers(*r), "{count} in {room:?}: {r:?}");
                    let apart = |o: &Rect| o.r <= r.l || o.l >= r.r || o.b <= r.t || o.t >= r.b;
                    assert!(all[..i].iter().all(apart));
                }
            }
        }
    }

    /// Two groups and three windows, three by row.
    const TABS: [TabsOf; 5] = [(3, 1), (1, 0), (2, 0), (1, 0), (1, 0)];

    fn walk(from: Spot, all: &[Go]) -> Spot {
        all.iter().fold(from, |s, g| s.go(*g, &TABS, 3))
    }

    #[test]
    fn next_and_previous_go_round_the_tiles_then_round_the_tabs() {
        let at = |item, tab| Spot { item, tab };
        assert_eq!(walk(at(4, None), &[Go::Next]), at(0, None));
        assert_eq!(walk(at(0, None), &[Go::Previous]), at(4, None));
        assert_eq!(walk(at(0, None), &[Go::Down]), at(0, Some(1)), "the tab in use first");
        assert_eq!(walk(at(0, None), &[Go::Down, Go::Next, Go::Next]), at(0, Some(0)));
        assert_eq!(walk(at(0, None), &[Go::Down, Go::Previous, Go::Previous]), at(0, Some(2)));
        assert_eq!(walk(at(0, Some(1)), &[Go::Last, Go::First]), at(0, Some(0)));
    }

    #[test]
    fn down_and_up_go_through_the_tabs_then_through_the_rows() {
        let at = |item, tab| Spot { item, tab };
        assert_eq!(walk(at(0, None), &[Go::Down, Go::Down]), at(3, None));
        assert_eq!(walk(at(2, None), &[Go::Down, Go::Down]), at(4, None), "the row below is shorter");
        assert_eq!(walk(at(1, None), &[Go::Down]), at(4, None), "a window has no tabs");
        assert_eq!(walk(at(4, None), &[Go::Down]), at(4, None));
        assert_eq!(walk(at(0, Some(2)), &[Go::Up, Go::Up]), at(0, None));
        assert_eq!(walk(at(4, None), &[Go::Up]), at(1, None));
        assert_eq!(Spot::default().go(Go::Next, &[], 1), Spot::default());
    }

    #[test]
    fn it_opens_on_the_place_used_before() {
        assert_eq!((opening(4, Some(0), false), opening(4, Some(0), true)), (1, 3));
        assert_eq!((opening(4, Some(3), false), opening(1, Some(0), false)), (0, 0));
        assert_eq!((opening(4, None, false), opening(4, None, true), opening(0, None, true)), (0, 3, 0));
    }
}
