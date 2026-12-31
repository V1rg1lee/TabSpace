//! Layout of a group that shows several tabs at once, without any call to Windows.
//!
//! The group keeps one frame. The visible tabs, its panes, share it along one axis, with a separator between two
//! neighbours. Everything is computed from the frame and from the part of each pane, so a group that moves, changes
//! screen or is maximized keeps its proportions.

use super::geom::Rect;
use std::fmt::Write as _;

/// How the panes stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Axis {
    /// Side by side.
    #[default]
    Row,
    /// One above another.
    Column,
}

impl Axis {
    pub const fn turned(self) -> Self {
        match self {
            Self::Row => Self::Column,
            Self::Column => Self::Row,
        }
    }
    pub const fn word(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
        }
    }
    pub fn parse(word: &str) -> Option<Self> {
        [Self::Row, Self::Column].into_iter().find(|a| a.word() == word)
    }
    /// Start and length of `r` along this axis.
    const fn span(self, r: Rect) -> (i32, i32) {
        match self {
            Self::Row => (r.l, r.r - r.l),
            Self::Column => (r.t, r.b - r.t),
        }
    }
    /// `r` cut to `length` from `start` along this axis.
    const fn cut(self, r: Rect, start: i32, length: i32) -> Rect {
        match self {
            Self::Row => Rect { l: start, r: start + length, ..r },
            Self::Column => Rect { t: start, b: start + length, ..r },
        }
    }
    /// Part of a size along this axis.
    pub const fn along(self, (w, h): (i32, i32)) -> i32 {
        match self {
            Self::Row => w,
            Self::Column => h,
        }
    }
}

/// More would leave no pane usable on an ordinary screen.
pub const MOST: usize = 4;
/// The parts of all the panes make this together.
const WHOLE: u32 = 10_000;
/// Smallest part of a pane, whatever is written in a file.
const LEAST: u32 = 500;

/// The panes of a group: two to [`MOST`], all different, whose parts make [`WHOLE`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split<T> {
    axis: Axis,
    /// Left and top shares of a four-pane grid, in row-major order.
    grid: Option<[u32; 2]>,
    panes: Vec<(T, u32)>,
    /// One pane takes the whole frame for a while. The others keep their part.
    expanded: bool,
}

fn track_limits(min: [i32; 2]) -> impl Fn(usize) -> (i32, i32) {
    move |j| (min[j], min[j])
}

impl<T: Copy + PartialEq> Split<T> {
    /// Equal panes. `None` unless there are two to [`MOST`] different ones.
    pub fn new(axis: Axis, panes: &[T]) -> Option<Self> {
        Self::with_parts(axis, &panes.iter().map(|&p| (p, 1)).collect::<Vec<_>>())
    }
    /// Panes whose parts are given in any unit.
    pub fn with_parts(axis: Axis, panes: &[(T, u32)]) -> Option<Self> {
        let twice = panes.iter().enumerate().any(|(i, p)| panes[..i].iter().any(|o| o.0 == p.0));
        if twice || !(2..=MOST).contains(&panes.len()) {
            return None;
        }
        let mut it = Self { axis, grid: None, panes: panes.to_vec(), expanded: false };
        it.even_out();
        Some(it)
    }
    pub fn is_grid(&self) -> bool {
        self.grid.is_some()
    }

    pub fn grid(panes: &[T]) -> Option<Self> {
        if panes.len() != 4 {
            return None;
        }
        let mut s = Self::new(Axis::Row, panes)?;
        s.grid = Some([WHOLE / 2; 2]);
        Some(s)
    }

    pub fn separator_axis(&self, index: usize) -> Axis {
        if self.is_grid() && index > 0 { Axis::Column } else { self.axis }
    }

    /// The two tracks of each axis share their boundary across both rows or columns.
    fn tracks(axis: Axis, share: u32) -> Split<usize> {
        Split { axis, panes: vec![(0, share), (1, WHOLE - share)], expanded: false, grid: None }
    }

    fn limits(&self, least: impl Fn(T) -> (i32, i32)) -> [[i32; 2]; 2] {
        let mut min = [[0; 2]; 2];
        for (i, p) in self.panes().enumerate() {
            let (w, h) = least(p);
            min[0][i % 2] = min[0][i % 2].max(w);
            min[1][i / 2] = min[1][i / 2].max(h);
        }
        min
    }

    pub fn proportions(&self) -> Split<usize> {
        Split {
            axis: self.axis,
            grid: self.grid,
            expanded: false,
            panes: self.parts().enumerate().map(|(i, (_, p))| (i, p)).collect(),
        }
    }

    pub fn restore_parts(&mut self, saved: &Split<usize>) {
        if self.len() == saved.len() && self.is_grid() == saved.is_grid() {
            self.grid = saved.grid;
            for (p, (_, n)) in self.panes.iter_mut().zip(saved.parts()) {
                p.1 = n;
            }
        }
    }

    pub fn preset(&mut self, first: u32) -> bool {
        if self.len() != 2 || !(LEAST..=WHOLE - LEAST).contains(&first) {
            return false;
        }
        self.expanded = false;
        self.panes[0].1 = first;
        self.panes[1].1 = WHOLE - first;
        true
    }

    pub fn axis(&self) -> Axis {
        self.axis
    }
    pub fn panes(&self) -> impl ExactSizeIterator<Item = T> + '_ {
        self.panes.iter().map(|p| p.0)
    }
    pub fn len(&self) -> usize {
        self.panes.len()
    }
    /// Never true: a layout without panes does not exist.
    pub fn is_empty(&self) -> bool {
        self.panes.is_empty()
    }
    /// Part of each pane, out of 10 000.
    pub fn parts(&self) -> impl Iterator<Item = (T, u32)> + '_ {
        self.panes.iter().copied()
    }
    pub fn position(&self, it: T) -> Option<usize> {
        self.panes.iter().position(|p| p.0 == it)
    }
    pub fn holds(&self, it: T) -> bool {
        self.position(it).is_some()
    }
    pub fn is_expanded(&self) -> bool {
        self.expanded
    }
    pub fn expand(&mut self, on: bool) {
        self.expanded = on;
    }

    /// Makes the parts add up to [`WHOLE`], none below [`LEAST`].
    fn even_out(&mut self) {
        let sum: u64 = self.panes.iter().map(|p| u64::from(p.1)).sum();
        let equal = sum == 0;
        for p in &mut self.panes {
            let part = if equal { u64::from(WHOLE) } else { u64::from(p.1) * u64::from(WHOLE) / sum };
            p.1 = (part as u32).max(LEAST);
        }
        // What the rounding and the smallest parts changed is taken from, or given to, the largest pane.
        let sum: u32 = self.panes.iter().map(|p| p.1).sum();
        if let Some(p) = self.panes.iter_mut().max_by_key(|p| p.1) {
            p.1 = (p.1 + WHOLE).saturating_sub(sum).max(LEAST);
        }
        if equal {
            self.equalize();
        }
    }

    /// The same layout for other names of the panes. A pane without one is dropped, and the others share its room:
    /// `None` if fewer than two are left.
    pub fn map<U: Copy + PartialEq>(&self, f: impl Fn(T) -> Option<U>) -> Option<Split<U>> {
        let panes: Vec<(U, u32)> = self.panes.iter().filter_map(|&(p, n)| Some((f(p)?, n))).collect();
        let mut s = Split::with_parts(self.axis, &panes)?;
        if s.len() == 4 {
            s.grid = self.grid;
        }
        s.expanded = self.expanded;
        Some(s)
    }

    // --- Changes -----------------------------------------------------------------------------

    pub fn turn(&mut self, axis: Axis) -> bool {
        let before = std::mem::replace(&mut self.axis, axis);
        self.grid.take().is_some() || before != axis
    }
    pub fn equalize(&mut self) {
        if self.is_grid() {
            self.grid = Some([WHOLE / 2; 2]);
        }
        let n = self.panes.len() as u32;
        self.panes.iter_mut().for_each(|p| p.1 = WHOLE / n);
        self.panes[0].1 += WHOLE % n;
    }
    /// `new` takes the pane of `old`. False if `old` has none, or if `new` already has one.
    pub fn replace(&mut self, old: T, new: T) -> bool {
        if self.holds(new) {
            return false;
        }
        match self.panes.iter_mut().find(|p| p.0 == old) {
            Some(p) => {
                p.0 = new;
                true
            }
            None => false,
        }
    }
    /// Exchanges two tabs. The panes keep their sizes.
    pub fn swap(&mut self, a: T, b: T) -> bool {
        let (Some(i), Some(j)) = (self.position(a), self.position(b)) else { return false };
        (self.panes[i].0, self.panes[j].0) = (b, a);
        i != j
    }
    /// Pane before or after `from`, going round.
    pub fn beside(&self, from: T, forward: bool) -> Option<T> {
        let (i, n) = (self.position(from)?, self.panes.len());
        Some(self.panes[if forward { i + 1 } else { i + n - 1 } % n].0)
    }
    /// Gives `it` a pane at `at`, with an equal share: the others shrink together. False if there is no room.
    pub fn add(&mut self, it: T, at: usize) -> bool {
        if self.holds(it) || self.panes.len() >= MOST {
            return false;
        }
        let n = self.panes.len() as u32;
        self.panes.insert(at.min(self.panes.len()), (it, WHOLE / n));
        self.expanded = false;
        self.even_out();
        true
    }
    /// Takes the pane of `it` away: its neighbours share its room. False if a single pane would be left: there is no
    /// layout any more.
    #[must_use]
    pub fn remove(&mut self, it: T) -> bool {
        let Some(i) = self.position(it) else { return true };
        if self.panes.len() == 2 {
            return false;
        }
        let (_, part) = self.panes.remove(i);
        if self.grid.take().is_some() {
            self.equalize();
            return true;
        }
        match (i.checked_sub(1), self.panes.get(i).is_some()) {
            (Some(before), true) => {
                self.panes[before].1 += part / 2;
                self.panes[i].1 += part - part / 2;
            }
            (Some(before), false) => self.panes[before].1 += part,
            (None, _) => self.panes[0].1 += part,
        }
        true
    }

    // --- Geometry ----------------------------------------------------------------------------

    /// Room left to the panes, along the axis.
    fn room(&self, frame: Rect, gap: i32) -> i32 {
        (self.axis.span(frame).1 - gap * (self.panes.len() as i32 - 1)).max(0)
    }
    /// Lengths of the panes. They fill `room` to the pixel.
    fn lengths(&self, room: i32) -> Vec<i32> {
        let mut done = 0u32;
        let mut before = 0;
        self.panes
            .iter()
            .map(|p| {
                done += p.1;
                let end = (i64::from(room) * i64::from(done) / i64::from(WHOLE)) as i32;
                end - std::mem::replace(&mut before, end)
            })
            .collect()
    }
    /// Places of the panes in `frame`, in order, as if none was expanded.
    pub fn places(&self, frame: Rect, gap: i32) -> Vec<(T, Rect)> {
        if let Some([x, y]) = self.grid {
            let left = Self::tracks(Axis::Row, x).lengths((frame.w() - gap).max(0))[0] + frame.l;
            let top = Self::tracks(Axis::Column, y).lengths((frame.h() - gap).max(0))[0] + frame.t;
            return self
                .panes()
                .enumerate()
                .map(|(i, p)| {
                    let (l, r) = if i % 2 == 0 { (frame.l, left) } else { (left + gap, frame.r) };
                    let (t, b) = if i < 2 { (frame.t, top) } else { (top + gap, frame.b) };
                    (p, Rect::new(l, t, r, b))
                })
                .collect();
        }
        let mut at = self.axis.span(frame).0;
        let lengths = self.lengths(self.room(frame, gap));
        let place = |(p, n): (&(T, u32), i32)| {
            let r = self.axis.cut(frame, at, n);
            at += n + gap;
            (p.0, r)
        };
        self.panes.iter().zip(lengths).map(place).collect()
    }
    /// Place of `it` as it is shown: the whole frame for an expanded one.
    pub fn place_of(&self, it: T, frame: Rect, gap: i32) -> Option<Rect> {
        if self.expanded {
            return self.holds(it).then_some(frame);
        }
        self.places(frame, gap).into_iter().find(|p| p.0 == it).map(|p| p.1)
    }
    /// Separators, from the first to the last. None while a pane is expanded.
    pub fn separators(&self, frame: Rect, gap: i32) -> Vec<Rect> {
        if self.expanded {
            return Vec::new();
        }
        let mut places = self.places(frame, gap);
        if self.is_grid() {
            let a = places[0].1;
            return vec![
                Rect::new(a.r, frame.t, a.r + gap, frame.b),
                Rect::new(frame.l, a.b, a.r, a.b + gap),
                Rect::new(a.r + gap, a.b, frame.r, a.b + gap),
            ];
        }
        places.pop();
        let after = |(_, r): (T, Rect)| {
            let (start, n) = self.axis.span(r);
            self.axis.cut(frame, start + n, gap)
        };
        places.into_iter().map(after).collect()
    }

    /// Size that the frame needs for each pane to have at least its own, given in `least`.
    pub fn least(&self, gap: i32, least: impl Fn(T) -> (i32, i32)) -> (i32, i32) {
        if self.is_grid() {
            let [[l, r], [t, b]] = self.limits(least);
            return (l + gap + r, t + gap + b);
        }
        let gaps = gap * (self.panes.len() as i32 - 1);
        self.panes().map(least).fold(
            match self.axis {
                Axis::Row => (gaps, 0),
                Axis::Column => (0, gaps),
            },
            |all, one| match self.axis {
                Axis::Row => (all.0 + one.0, all.1.max(one.1)),
                Axis::Column => (all.0.max(one.0), all.1 + one.1),
            },
        )
    }
    /// Gives each pane at least its own length, taken from those that have some to spare. False if the frame is too small.
    pub fn respect(&mut self, frame: Rect, gap: i32, least: impl Fn(T) -> (i32, i32)) -> bool {
        if let Some(mut ratios) = self.grid {
            let limits = self.limits(least);
            for (i, axis) in [Axis::Row, Axis::Column].into_iter().enumerate() {
                let mut tracks = Self::tracks(axis, ratios[i]);
                if !tracks.respect(frame, gap, track_limits(limits[i])) {
                    return false;
                }
                ratios[i] = tracks.panes[0].1;
            }
            self.grid = Some(ratios);
            return true;
        }
        let room = self.room(frame, gap);
        let least: Vec<i32> = self.panes().map(|p| self.axis.along(least(p))).collect();
        let mut n = self.lengths(room);
        if least.iter().sum::<i32>() > room {
            return false;
        }
        if n.iter().zip(&least).all(|(n, l)| n >= l) {
            return true;
        }
        for i in 0..n.len() {
            while n[i] < least[i] {
                // The one that has the most to spare gives what it can.
                let Some(j) = (0..n.len()).max_by_key(|&j| n[j] - least[j]).filter(|&j| n[j] > least[j]) else {
                    return false;
                };
                let given = (least[i] - n[i]).min(n[j] - least[j]);
                (n[i], n[j]) = (n[i] + given, n[j] - given);
            }
        }
        self.take(&n);
        true
    }
    /// Moves separator `i` so that it starts at `at`, on the screen. It stops where one of its two neighbours reaches its
    /// smallest size. The other panes do not change.
    pub fn slide(&mut self, i: usize, at: i32, frame: Rect, gap: i32, least: impl Fn(T) -> (i32, i32)) -> bool {
        if let Some(mut ratios) = self.grid {
            if i >= 3 {
                return false;
            }
            let n = usize::from(i > 0);
            let limits = self.limits(least)[n];
            let mut tracks = Self::tracks(self.separator_axis(i), ratios[n]);
            if !tracks.slide(0, at, frame, gap, track_limits(limits)) {
                return false;
            }
            ratios[n] = tracks.panes[0].1;
            self.grid = Some(ratios);
            return true;
        }
        let Some([a, b]) = self.panes.get(i..i + 2).map(|p| [p[0].0, p[1].0]) else { return false };
        let mut n = self.lengths(self.room(frame, gap));
        let start = self.axis.span(frame).0 + n[..i].iter().sum::<i32>() + gap * i as i32;
        let both = n[i] + n[i + 1];
        let (la, lb) = (self.axis.along(least(a)), self.axis.along(least(b)));
        if la + lb > both {
            return false;
        }
        let first = (at - start).clamp(la, both - lb);
        if first == n[i] {
            return false;
        }
        (n[i], n[i + 1]) = (first, both - first);
        self.take(&n);
        true
    }
    /// Takes these lengths. Rounded up, so that the same room gives back the same lengths.
    fn take(&mut self, lengths: &[i32]) {
        let room = i64::from(lengths.iter().sum::<i32>().max(1));
        let (mut done, mut before) = (0i64, 0u32);
        for (p, &n) in self.panes.iter_mut().zip(lengths) {
            done += i64::from(n);
            let end = ((done * i64::from(WHOLE) + room - 1) / room) as u32;
            p.1 = end - std::mem::replace(&mut before, end);
        }
    }

    /// The user moved or resized the pane of `it` itself, to `now`. Gives the new frame: an edge shared with a
    /// neighbour moves the separator, the others move the edge of the group.
    pub fn follow(&mut self, it: T, now: Rect, frame: Rect, gap: i32, least: impl Fn(T) -> (i32, i32)) -> Rect {
        let (Some(i), Some(was)) = (self.position(it), self.place_of(it, frame, gap)) else { return frame };
        if (now.w(), now.h()) == (was.w(), was.h()) {
            return frame.offset(now.l - was.l, now.t - was.t);
        }
        if self.expanded {
            return now;
        }
        if let Some(mut ratios) = self.grid {
            let limits = self.limits(least);
            let mut result = frame;
            for (n, axis) in [Axis::Row, Axis::Column].into_iter().enumerate() {
                let mut tracks = Self::tracks(axis, ratios[n]);
                let (start, len) = axis.span(now);
                let projection = axis.cut(frame, start, len);
                let to =
                    tracks.follow(if n == 0 { i % 2 } else { i / 2 }, projection, frame, gap, track_limits(limits[n]));
                let (start, len) = axis.span(to);
                result = axis.cut(result, start, len);
                ratios[n] = tracks.panes[0].1;
            }
            self.grid = Some(ratios);
            return result;
        }
        let (first, last) = (i == 0, i + 1 == self.panes.len());
        let mut to = frame;
        // Across the axis, all the panes have the edges of the group.
        match self.axis {
            Axis::Row => {
                (to.t, to.b) = (now.t, now.b);
                (to.l, to.r) = (if first { now.l } else { to.l }, if last { now.r } else { to.r });
            }
            Axis::Column => {
                (to.l, to.r) = (now.l, now.r);
                (to.t, to.b) = (if first { now.t } else { to.t }, if last { now.b } else { to.b });
            }
        }
        // The other panes keep their lengths: only the pane that is held changes.
        let mut n: Vec<i32> = self.places(frame, gap).iter().map(|p| self.axis.span(p.1).1).collect();
        n[i] += self.axis.span(to).1 - self.axis.span(frame).1;
        if n[i] >= 1 {
            self.take(&n);
        }
        let (start, length) = self.axis.span(now);
        if !first {
            self.slide(i - 1, start - gap, to, gap, &least);
        }
        if !last {
            self.slide(i, start + length, to, gap, &least);
        }
        to
    }
}

/// In a file, a pane is the place of its tab in the group, from 0.
impl Split<usize> {
    /// Such as `row 0:5000 2:5000`, with `expanded` at the end if one pane takes the whole group for a while.
    pub fn to_text(&self) -> String {
        let mut s = self.grid.map_or_else(|| self.axis.word().to_owned(), |[x, y]| format!("grid:{x}:{y}"));
        for (i, part) in self.parts() {
            let _ = write!(s, " {i}:{part}");
        }
        s + if self.expanded { " expanded" } else { "" }
    }
    /// Reads a layout. A damaged pane loses only itself.
    pub fn read(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let head = words.next()?;
        let (axis, grid) = if let Some(spec) = head.strip_prefix("grid:") {
            let (x, y) = spec.split_once(':')?;
            let ratios = [x.parse::<u32>().ok()?, y.parse::<u32>().ok()?];
            if ratios.iter().any(|n| !(1..WHOLE).contains(n)) {
                return None;
            }
            (Axis::Row, Some(ratios))
        } else {
            (Axis::parse(head)?, None)
        };
        let (mut panes, mut expanded) = (Vec::new(), false);
        for w in words {
            expanded |= w == "expanded";
            let pane = w.split_once(':').and_then(|(i, part)| Some((i.parse().ok()?, part.parse().ok()?)));
            panes.extend(pane.filter(|p: &(usize, u32)| p.1 <= WHOLE));
        }
        let mut s = Self::with_parts(axis, &panes)?;
        if s.len() == 4 {
            s.grid = grid;
        }
        s.expanded = expanded;
        Some(s)
    }
    /// The layout once tab `gone` is taken out of the group.
    #[must_use]
    pub fn without(&self, gone: usize) -> Option<Self> {
        self.map(|i| (i != gone).then_some(i - usize::from(i > gone)))
    }
    /// Only the panes of tabs that exist, in a group of `tabs`.
    #[must_use]
    pub fn within(&self, tabs: usize) -> Option<Self> {
        self.map(|i| (i < tabs).then_some(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Rect = Rect::new(100, 50, 1108, 650);
    const GAP: i32 = 8;

    fn none(_: char) -> (i32, i32) {
        (0, 0)
    }
    #[test]
    fn grid_tracks_resize_together_and_survive_restore() {
        let mut s = Split::grid(&[0usize, 1, 2, 3]).unwrap();
        let r = Rect::new(-900, 10, 109, 719);
        let least = |i| if i == 3 { (300, 220) } else { (100, 100) };
        assert_eq!(s.least(8, least), (408, 328));
        assert!(s.slide(0, 0, r, 8, least));
        assert!(s.slide(2, 700, r, 8, least));
        let p = s.places(r, 8);
        assert_eq!(p[3].1, Rect::new(-191, 499, 109, 719));
        assert_eq!(p[0].1.r, p[2].1.r);
        assert_eq!(p[1].1.b, p[0].1.b);
        let area = |r: Rect| r.w() * r.h();
        assert_eq!(
            p.iter().map(|p| area(p.1)).sum::<i32>() + s.separators(r, 8).into_iter().map(area).sum::<i32>(),
            area(r)
        );
        assert_eq!(Split::read(&s.to_text()), Some(s.clone()));
        assert!(!s.without(1).unwrap().is_grid());
        assert!(!s.respect(Rect::new(0, 0, 400, 300), 8, least));
        s.equalize();
        assert!(s.swap(0, 3));
        assert_eq!(s.place_of(3, r, 8).unwrap().w(), 500);
        assert!(Split::read("grid:0:1 0:1 1:1 2:1 3:1").is_none());
    }

    fn two() -> Split<char> {
        Split::new(Axis::Row, &['a', 'b']).expect("two panes")
    }
    fn widths(s: &Split<char>, frame: Rect) -> Vec<i32> {
        s.places(frame, GAP).iter().map(|p| p.1.w()).collect()
    }

    #[test]
    fn only_two_to_four_different_panes_make_a_layout() {
        assert!(Split::new(Axis::Row, &['a']).is_none());
        assert!(Split::new(Axis::Row, &['a', 'a']).is_none());
        assert!(Split::new(Axis::Row, &['a', 'b', 'c', 'd']).is_some());
        assert!(Split::new(Axis::Row, &['a', 'b', 'c', 'd', 'e']).is_none());
    }

    #[test]
    fn panes_and_separators_fill_the_frame_to_the_pixel() {
        for axis in [Axis::Row, Axis::Column] {
            for n in 2..=MOST {
                let names = ['a', 'b', 'c', 'd'];
                let s = Split::new(axis, &names[..n]).expect("panes");
                for grow in 0..23 {
                    let frame = Rect::new(-1280, 7, -1280 + 700 + grow, 7 + 500 + grow);
                    let (places, seps) = (s.places(frame, GAP), s.separators(frame, GAP));
                    assert_eq!(seps.len(), n - 1);
                    let mut at = axis.span(frame).0;
                    for (i, (_, r)) in places.iter().enumerate() {
                        assert_eq!(axis.span(*r).0, at, "{axis:?} {n} {grow}");
                        at += axis.span(*r).1;
                        if let Some(sep) = seps.get(i) {
                            assert_eq!(axis.span(*sep), (at, GAP));
                            at += GAP;
                        }
                    }
                    assert_eq!(at, axis.span(frame).0 + axis.span(frame).1);
                }
            }
        }
    }

    #[test]
    fn parts_from_a_file_are_made_right() {
        let of = |parts: &[(char, u32)]| {
            let s = Split::with_parts(Axis::Row, parts).expect("panes");
            let v: Vec<u32> = s.parts().map(|p| p.1).collect();
            assert_eq!(v.iter().sum::<u32>(), WHOLE, "{parts:?}");
            v
        };
        assert_eq!(of(&[('a', 0), ('b', 0)]), [5000, 5000]);
        assert_eq!(of(&[('a', 3), ('b', 1)]), [7500, 2500]);
        assert_eq!(of(&[('a', u32::MAX), ('b', 0)]), [9500, 500]);
        assert_eq!(of(&[('a', 7000), ('b', 3000)]), [7000, 3000]);
    }

    #[test]
    fn a_separator_stops_at_the_smallest_sizes() {
        let least = |p| if p == 'a' { (300, 0) } else { (200, 0) };
        let mut s = two();
        assert!(s.slide(0, 700, FRAME, GAP, least));
        assert_eq!(widths(&s, FRAME), [600, 400]);
        assert!(s.slide(0, 0, FRAME, GAP, least));
        assert_eq!(widths(&s, FRAME), [300, 700]);
        assert!(s.slide(0, 5000, FRAME, GAP, least));
        assert_eq!(widths(&s, FRAME), [800, 200]);
        assert!(!s.slide(0, 5000, FRAME, GAP, least), "already there");
        assert!(!s.slide(1, 400, FRAME, GAP, least), "no such separator");
        assert!(!s.slide(0, 400, FRAME, GAP, |_| (600, 0)), "no place satisfies both");
    }

    #[test]
    fn the_same_room_gives_back_the_same_lengths() {
        let mut s = two();
        for at in 300..900 {
            s.slide(0, at, FRAME, GAP, none);
            assert_eq!(widths(&s, FRAME), [at - 100, 1100 - at]);
        }
    }

    #[test]
    fn with_three_panes_only_the_neighbours_of_a_separator_change() {
        let mut s = Split::new(Axis::Row, &['a', 'b', 'c']).expect("panes");
        let before = widths(&s, FRAME);
        let at = s.separators(FRAME, GAP)[1].l;
        assert!(s.slide(1, at + 60, FRAME, GAP, none));
        let after = widths(&s, FRAME);
        assert_eq!((after[0], after[1], after[2]), (before[0], before[1] + 60, before[2] - 60));
    }

    #[test]
    fn proportions_survive_another_frame() {
        let mut s = two();
        s.slide(0, 850, FRAME, GAP, none);
        assert_eq!(widths(&s, FRAME), [750, 250]);
        assert_eq!(widths(&s, Rect::new(0, 0, 2008, 900)), [1500, 500]);
        assert_eq!(widths(&s, FRAME), [750, 250]);
    }

    #[test]
    fn panes_too_small_take_from_the_others_or_say_so() {
        let mut s = two();
        assert!(s.respect(FRAME, GAP, |p| if p == 'a' { (620, 0) } else { (100, 0) }));
        assert_eq!(widths(&s, FRAME), [620, 380]);
        assert!(!s.respect(FRAME, GAP, |_| (501, 0)));
        assert_eq!(s.least(GAP, |_| (501, 40)), (1010, 40));
        s.turn(Axis::Column);
        assert_eq!(s.least(GAP, |_| (501, 40)), (501, 88));
    }

    #[test]
    fn a_pane_taken_away_leaves_its_room_to_its_neighbours() {
        let mut s = Split::with_parts(Axis::Row, &[('a', 2), ('b', 2), ('c', 6)]).expect("panes");
        assert!(s.remove('b'));
        assert_eq!(s.parts().collect::<Vec<_>>(), [('a', 3000), ('c', 7000)]);
        assert!(s.remove('z'), "not there, nothing to do");
        assert!(!s.remove('a'), "a single pane is not a layout");
    }

    #[test]
    fn a_pane_added_takes_an_equal_share() {
        let mut s = two();
        assert!(s.add('c', 1));
        assert_eq!(s.panes().collect::<String>(), "acb");
        let parts: Vec<u32> = s.parts().map(|p| p.1).collect();
        assert!(parts.iter().all(|p| p.abs_diff(3333) <= 2), "{parts:?}");
        assert!(!s.add('c', 0), "already there");
        assert!(s.add('d', 9) && !s.add('e', 0), "four at most");
    }

    #[test]
    fn replacing_and_swapping_keep_the_sizes() {
        let mut s = Split::with_parts(Axis::Row, &[('a', 7), ('b', 3)]).expect("panes");
        assert!(s.replace('b', 'c') && !s.replace('c', 'a') && !s.replace('z', 'd'));
        assert!(s.swap('a', 'c') && !s.swap('a', 'z'));
        assert_eq!(s.parts().collect::<Vec<_>>(), [('c', 7000), ('a', 3000)]);
        assert_eq!((s.beside('c', true), s.beside('c', false), s.beside('z', true)), (Some('a'), Some('a'), None));
    }

    #[test]
    fn an_expanded_pane_has_the_whole_frame() {
        let mut s = two();
        s.expand(true);
        assert_eq!(s.place_of('a', FRAME, GAP), Some(FRAME));
        assert!(s.separators(FRAME, GAP).is_empty() && s.place_of('z', FRAME, GAP).is_none());
        s.expand(false);
        assert_eq!(widths(&s, FRAME), [500, 500]);
    }

    #[test]
    fn a_pane_moved_by_its_title_takes_the_group_along() {
        let mut s = two();
        let b = s.place_of('b', FRAME, GAP).expect("pane");
        assert_eq!(s.follow('b', b.offset(-30, 12), FRAME, GAP, none), FRAME.offset(-30, 12));
        assert_eq!(widths(&s, FRAME), [500, 500]);
    }

    #[test]
    fn a_pane_resized_by_its_border_moves_the_separator_or_the_group() {
        let mut s = two();
        let a = s.place_of('a', FRAME, GAP).expect("pane");
        // The edge between the two panes.
        assert_eq!(s.follow('a', Rect { r: a.r + 90, ..a }, FRAME, GAP, none), FRAME);
        assert_eq!(widths(&s, FRAME), [590, 410]);
        // The outer edge: the other pane does not change.
        let a = s.place_of('a', FRAME, GAP).expect("pane");
        let to = s.follow('a', Rect { l: a.l - 50, b: a.b + 20, ..a }, FRAME, GAP, none);
        assert_eq!(to, Rect { l: FRAME.l - 50, b: FRAME.b + 20, ..FRAME });
        assert_eq!(widths(&s, to), [640, 410]);
    }

    #[test]
    fn a_layout_is_written_and_read_back() {
        let mut s = Split::with_parts(Axis::Column, &[(2_usize, 3), (0, 7)]).expect("two panes");
        assert_eq!(s.to_text(), "column 2:3000 0:7000");
        assert_eq!(Split::read(&s.to_text()), Some(s.clone()));
        s.expand(true);
        assert_eq!(Split::read(&s.to_text()), Some(s));
    }

    #[test]
    fn a_damaged_layout_keeps_what_it_can() {
        let row = |p: &[(usize, u32)]| Split::with_parts(Axis::Row, p);
        assert_eq!(Split::read("row 0:5000 x:1 1:5000 -2:7 3:99999999"), row(&[(0, 5000), (1, 5000)]));
        assert_eq!(Split::read("row 0:0 1:0"), row(&[(0, 1), (1, 1)]));
        for bad in ["", "row", "row 0:5000", "row 0:1 0:1", "diagonal 0:1 1:1", "row 0:1 1:1 2:1 3:1 4:1", "row 0 1"] {
            assert_eq!(Split::read(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_layout_follows_the_tabs_that_are_there() {
        let s = Split::read("row 0:2000 2:3000 3:5000").expect("three panes");
        assert_eq!(s.without(1), Split::read("row 0:2000 1:3000 2:5000"));
        assert_eq!(s.without(0), Split::read("row 1:3000 2:5000"));
        assert_eq!(s.within(3), Split::read("row 0:2 2:3"));
        assert_eq!(s.within(2), None);
        assert_eq!(s.within(4).and_then(|s| s.without(0)?.without(1)), None);
    }
}
