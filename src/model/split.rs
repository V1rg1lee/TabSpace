//! Layout of a group that shows several tabs at once, without any call to Windows.
//!
//! The group keeps one frame. The visible tabs, its panes, share it: side by side, one above another, or both, a part of
//! the frame being shared again in the other direction. This is a tree: its leaves are the panes, and each line of it
//! divides its room between two neighbours or more, with a separator between them. Everything is computed from the frame
//! and from the part of each, so a group that moves, changes screen or is maximized keeps its proportions.
//!
//! The grid of four panes is a node of its own: its two lines share their boundaries, which a tree cannot say.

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

/// Side of a pane or of the whole group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Top, Self::Bottom];

    pub const fn axis(self) -> Axis {
        match self {
            Self::Left | Self::Right => Axis::Row,
            Self::Top | Self::Bottom => Axis::Column,
        }
    }
    /// On the left or on top.
    pub const fn is_first(self) -> bool {
        matches!(self, Self::Left | Self::Top)
    }
    pub const fn word(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.word() == word)
    }
    /// Distance from a point to this side of `r`, positive inside.
    pub const fn distance(self, r: Rect, (x, y): (i32, i32)) -> i32 {
        match self {
            Self::Left => x - r.l,
            Self::Right => r.r - x,
            Self::Top => y - r.t,
            Self::Bottom => r.b - y,
        }
    }
}

/// Where a tab is shown among the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot<T> {
    /// Along a whole side of the group.
    Side(Edge),
    /// Beside one pane, in a part of its room.
    Beside(T, Edge),
}

/// More would leave no pane usable on an ordinary screen.
pub const MOST: usize = 8;
/// The parts of a line make this together.
const WHOLE: u32 = 10_000;
/// Smallest part of a pane, whatever is written in a file.
const LEAST: u32 = 500;
/// Lines inside lines that a file may hold. What the user makes never goes so far: each one needs a pane more.
const DEEPEST: usize = MOST;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node<T> {
    Pane(T),
    /// Two or more, whose parts make [`WHOLE`]. None of them is a line along the same axis.
    Line {
        axis: Axis,
        parts: Vec<(Node<T>, u32)>,
    },
    /// Left and top shares, and the panes from the left to the right, then from the top to the bottom.
    Grid {
        shares: [u32; 2],
        panes: [T; 4],
    },
}

/// The panes of a group: two to [`MOST`], all different.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split<T> {
    root: Node<T>,
    /// One pane takes the whole frame for a while. The others keep their part.
    expanded: bool,
}

// --- One line ------------------------------------------------------------------------------------

/// Lengths of parts that fill `room` to the pixel.
fn lengths(parts: &[u32], room: i32) -> Vec<i32> {
    let (mut done, mut before) = (0u32, 0);
    let one = |&p: &u32| {
        done += p;
        let end = (i64::from(room) * i64::from(done) / i64::from(WHOLE)) as i32;
        end - std::mem::replace(&mut before, end)
    };
    parts.iter().map(one).collect()
}

/// Parts that give these lengths. Rounded up, so that the same room gives back the same lengths.
fn shares(lengths: &[i32]) -> Vec<u32> {
    let room = i64::from(lengths.iter().sum::<i32>().max(1));
    let (mut done, mut before) = (0i64, 0u32);
    let one = |&n: &i32| {
        done += i64::from(n);
        let end = ((done * i64::from(WHOLE) + room - 1) / room) as u32;
        end - std::mem::replace(&mut before, end)
    };
    lengths.iter().map(one).collect()
}

/// Gives each length at least its own minimum, taken from those that have some to spare. False if there is not enough.
fn respect(n: &mut [i32], least: &[i32]) -> bool {
    if least.iter().sum::<i32>() > n.iter().sum() {
        return false;
    }
    for i in 0..n.len() {
        while n[i] < least[i] {
            // The one that has the most to spare gives what it can.
            let spare = (0..n.len()).max_by_key(|&j| n[j] - least[j]).filter(|&j| n[j] > least[j]);
            let Some(j) = spare else { return false };
            let given = (least[i] - n[i]).min(n[j] - least[j]);
            (n[i], n[j]) = (n[i] + given, n[j] - given);
        }
    }
    true
}

/// Gives `first` to length `i`, and the rest of both to the next one, within their minimums. False if nothing changes.
fn slide(n: &mut [i32], i: usize, first: i32, least: &[i32]) -> bool {
    let both = n[i] + n[i + 1];
    if least[i] + least[i + 1] > both {
        return false;
    }
    let first = first.clamp(least[i], both - least[i + 1]);
    let moved = first != n[i];
    (n[i], n[i + 1]) = (first, both - first);
    moved
}

/// What the first and the last part of a line become when the line itself goes from `was` to `now`, both being a start and
/// a length: the others keep their length.
fn stretch(n: &mut [i32], was: (i32, i32), now: (i32, i32)) -> bool {
    let (first, last) = (was.0 - now.0, now.0 + now.1 - was.0 - was.1);
    let end = n.len() - 1;
    if n[0] + first < 1 || n[end] + last < 1 {
        return false;
    }
    n[0] += first;
    n[end] += last;
    true
}

/// Makes the parts add up to [`WHOLE`], none below [`LEAST`].
fn even_out(parts: &mut [u32]) {
    let sum: u64 = parts.iter().map(|&p| u64::from(p)).sum();
    if sum == 0 {
        return equal(parts);
    }
    for p in parts.iter_mut() {
        *p = ((u64::from(*p) * u64::from(WHOLE) / sum) as u32).max(LEAST);
    }
    // What the rounding and the smallest parts changed is taken from, or given to, the largest one.
    let sum: u32 = parts.iter().sum();
    if let Some(p) = parts.iter_mut().max_by_key(|p| **p) {
        *p = (*p + WHOLE).saturating_sub(sum).max(LEAST);
    }
}

fn equal(parts: &mut [u32]) {
    let n = parts.len() as u32;
    parts.fill(WHOLE / n);
    parts[0] += WHOLE % n;
}

fn two(share: u32) -> [u32; 2] {
    [share, WHOLE - share]
}

// --- The tree ------------------------------------------------------------------------------------

/// A separator: where it is, and the line it belongs to.
struct Seam {
    axis: Axis,
    place: Rect,
    /// Way from the root to its line, and its rank there.
    line: Vec<usize>,
    index: usize,
}

impl<T: Copy + PartialEq> Node<T> {
    /// A line of these, whose parts are made right. Lines along the same axis become one.
    fn line(axis: Axis, all: Vec<(Self, u32)>) -> Self {
        let mut parts: Vec<(Self, u32)> = Vec::with_capacity(all.len());
        for (node, n) in all {
            match node {
                Self::Line { axis: a, parts: inner } if a == axis => {
                    let of = |p: u32| ((u64::from(n) * u64::from(p)).div_ceil(u64::from(WHOLE))) as u32;
                    parts.extend(inner.into_iter().map(|(child, p)| (child, of(p))));
                }
                other => parts.push((other, n)),
            }
        }
        if parts.len() == 1 {
            return parts.remove(0).0;
        }
        let mut it = Self::Line { axis, parts };
        it.change(even_out);
        it
    }
    /// Changes the parts of a line, all together.
    fn change(&mut self, f: impl FnOnce(&mut [u32])) {
        if let Self::Line { parts, .. } = self {
            let mut n: Vec<u32> = parts.iter().map(|p| p.1).collect();
            f(&mut n);
            parts.iter_mut().zip(n).for_each(|(p, n)| p.1 = n);
        }
    }
    fn panes(&self, out: &mut Vec<(T, u32)>, part: u32) {
        match self {
            Self::Pane(p) => out.push((*p, part)),
            Self::Line { parts, .. } => parts.iter().for_each(|(n, part)| n.panes(out, *part)),
            Self::Grid { panes, .. } => out.extend(panes.iter().map(|&p| (p, WHOLE / 4))),
        }
    }
    fn panes_mut(&mut self, f: &mut impl FnMut(&mut T)) {
        match self {
            Self::Pane(p) => f(p),
            Self::Line { parts, .. } => parts.iter_mut().for_each(|(n, _)| n.panes_mut(f)),
            Self::Grid { panes, .. } => panes.iter_mut().for_each(f),
        }
    }
    fn map<U: Copy + PartialEq>(&self, f: &impl Fn(T) -> Option<U>) -> Option<Node<U>> {
        match self {
            Self::Pane(p) => f(*p).map(Node::Pane),
            Self::Line { axis, parts } => {
                let left: Vec<_> = parts.iter().filter_map(|(n, part)| Some((n.map(f)?, *part))).collect();
                (!left.is_empty()).then(|| Node::line(*axis, left))
            }
            Self::Grid { shares, panes } => {
                let left: Vec<U> = panes.iter().filter_map(|&p| f(p)).collect();
                if let [a, b, c, d] = left[..] {
                    return Some(Node::Grid { shares: *shares, panes: [a, b, c, d] });
                }
                // Three panes make no grid: they stand in a row.
                let row: Vec<_> = left.into_iter().map(|p| (Node::Pane(p), 1)).collect();
                (!row.is_empty()).then(|| Node::line(Axis::Row, row))
            }
        }
    }
    /// The same kind of division, whatever the panes and their sizes.
    fn alike<U>(&self, o: &Node<U>) -> bool {
        match (self, o) {
            (Self::Pane(_), Node::Pane(_)) | (Self::Grid { .. }, Node::Grid { .. }) => true,
            (Self::Line { axis, parts }, Node::Line { axis: other, parts: theirs }) => {
                axis == other && parts.len() == theirs.len() && parts.iter().zip(theirs).all(|(a, b)| a.0.alike(&b.0))
            }
            _ => false,
        }
    }
    /// Takes the sizes of a layout that is divided in the same way.
    fn resize_like<U>(&mut self, o: &Node<U>) {
        match (self, o) {
            (Self::Line { parts, .. }, Node::Line { parts: theirs, .. }) => {
                for (p, t) in parts.iter_mut().zip(theirs) {
                    p.1 = t.1;
                    p.0.resize_like(&t.0);
                }
            }
            (Self::Grid { shares, .. }, Node::Grid { shares: theirs, .. }) => *shares = *theirs,
            _ => {}
        }
    }
    fn equalize(&mut self) {
        self.change(equal);
        match self {
            Self::Line { parts, .. } => parts.iter_mut().for_each(|p| p.0.equalize()),
            Self::Grid { shares, .. } => *shares = [WHOLE / 2; 2],
            Self::Pane(_) => {}
        }
    }
    /// What was side by side is one above another, and the reverse.
    fn transpose(&mut self) {
        match self {
            Self::Pane(_) => {}
            Self::Line { axis, parts } => {
                *axis = axis.turned();
                parts.iter_mut().for_each(|p| p.0.transpose());
            }
            Self::Grid { shares, panes } => {
                shares.swap(0, 1);
                panes.swap(1, 2);
            }
        }
    }
    /// A grid as two columns, which a pane can be added to.
    fn loosen(&mut self) {
        if let Self::Grid { shares: [x, y], panes: [a, b, c, d] } = *self {
            let column = |up, down| {
                let [first, last] = two(y);
                Self::Line { axis: Axis::Column, parts: vec![(Self::Pane(up), first), (Self::Pane(down), last)] }
            };
            let [first, last] = two(x);
            *self = Self::Line { axis: Axis::Row, parts: vec![(column(a, c), first), (column(b, d), last)] };
        }
    }
    /// Puts `it` at the side `edge` of the pane `of`, in half of its room. False if `of` is not here.
    fn divide(&mut self, of: T, edge: Edge, it: T) -> bool {
        let axis = edge.axis();
        if let Self::Grid { panes, .. } = self {
            if !panes.contains(&of) {
                return false;
            }
            self.loosen();
        }
        match self {
            Self::Pane(p) if *p == of => {
                let pair = if edge.is_first() { [it, of] } else { [of, it] };
                *self = Self::line(axis, pair.map(|p| (Self::Pane(p), 1)).into());
                true
            }
            Self::Line { axis: own, parts } => {
                let Some(i) = parts.iter_mut().position(|(n, _)| n.divide(of, edge, it)) else { return false };
                // The pair joins the line when it goes the same way.
                if *own == axis && matches!(&parts[i].0, Self::Line { axis: a, .. } if *a == axis) {
                    let (own, all) = (*own, std::mem::take(parts));
                    *self = Self::line(own, all);
                }
                true
            }
            _ => false,
        }
    }
    /// Takes `it` out: its neighbours share its room. `None` if nothing is left.
    fn without(self, it: T) -> Option<Self> {
        match self {
            Self::Pane(p) => (p != it).then_some(Self::Pane(p)),
            Self::Grid { panes, .. } if panes.contains(&it) => {
                let left = panes.into_iter().filter(|&p| p != it).map(|p| (Self::Pane(p), 1)).collect();
                Some(Self::line(Axis::Row, left))
            }
            Self::Grid { .. } => Some(self),
            Self::Line { axis, parts } => {
                let (mut left, mut freed) = (Vec::with_capacity(parts.len()), None);
                for (i, (node, part)) in parts.into_iter().enumerate() {
                    match node.without(it) {
                        Some(n) => left.push((n, part)),
                        None => freed = Some((i, part)),
                    }
                }
                if let Some((i, part)) = freed {
                    match (i.checked_sub(1), i < left.len()) {
                        (Some(before), true) => {
                            left[before].1 += part / 2;
                            left[i].1 += part - part / 2;
                        }
                        (Some(before), false) => left[before].1 += part,
                        (None, _) => left[0].1 += part,
                    }
                }
                Some(Self::line(axis, left))
            }
        }
    }

    // --- Geometry ----------------------------------------------------------------------------

    /// Rooms of the parts of a line in `frame`.
    fn rooms(axis: Axis, parts: &[u32], frame: Rect, gap: i32) -> Vec<Rect> {
        let (mut at, whole) = axis.span(frame);
        let room = (whole - gap * (parts.len() as i32 - 1)).max(0);
        let one = |n: i32| {
            let r = axis.cut(frame, at, n);
            at += n + gap;
            r
        };
        lengths(parts, room).into_iter().map(one).collect()
    }
    fn shares_of(parts: &[(Self, u32)]) -> Vec<u32> {
        parts.iter().map(|p| p.1).collect()
    }
    fn places(&self, frame: Rect, gap: i32, out: &mut Vec<(T, Rect)>) {
        match self {
            Self::Pane(p) => out.push((*p, frame)),
            Self::Line { axis, parts } => {
                let rooms = Self::rooms(*axis, &Self::shares_of(parts), frame, gap);
                parts.iter().zip(rooms).for_each(|(p, r)| p.0.places(r, gap, out));
            }
            Self::Grid { shares: [x, y], panes } => {
                let (across, down) =
                    (Self::rooms(Axis::Row, &two(*x), frame, gap), Self::rooms(Axis::Column, &two(*y), frame, gap));
                let place = |i: usize| Rect::new(across[i % 2].l, down[i / 2].t, across[i % 2].r, down[i / 2].b);
                out.extend(panes.iter().enumerate().map(|(i, &p)| (p, place(i))));
            }
        }
    }
    /// The separators of a line come before those of its parts.
    fn seams(&self, frame: Rect, gap: i32, way: &mut Vec<usize>, out: &mut Vec<Seam>) {
        match self {
            Self::Pane(_) => {}
            Self::Line { axis, parts } => {
                let rooms = Self::rooms(*axis, &Self::shares_of(parts), frame, gap);
                for (index, r) in rooms.iter().take(parts.len() - 1).enumerate() {
                    let (start, n) = axis.span(*r);
                    let place = axis.cut(frame, start + n, gap);
                    out.push(Seam { axis: *axis, place, line: way.clone(), index });
                }
                for (i, (p, r)) in parts.iter().zip(rooms).enumerate() {
                    way.push(i);
                    p.0.seams(r, gap, way, out);
                    way.pop();
                }
            }
            Self::Grid { .. } => {
                let mut p = Vec::with_capacity(4);
                self.places(frame, gap, &mut p);
                let a = p[0].1;
                let all = [
                    (Axis::Row, Rect::new(a.r, frame.t, a.r + gap, frame.b)),
                    (Axis::Column, Rect::new(frame.l, a.b, a.r, a.b + gap)),
                    (Axis::Column, Rect::new(a.r + gap, a.b, frame.r, a.b + gap)),
                ];
                let seam = |(index, (axis, place))| Seam { axis, place, line: way.clone(), index };
                out.extend(all.into_iter().enumerate().map(seam));
            }
        }
    }
    /// Smallest widths of the two columns of a grid, then smallest heights of its rows.
    fn tracks(panes: &[T; 4], least: &impl Fn(T) -> (i32, i32)) -> [[i32; 2]; 2] {
        let mut min = [[0; 2]; 2];
        for (i, &p) in panes.iter().enumerate() {
            let (w, h) = least(p);
            min[0][i % 2] = min[0][i % 2].max(w);
            min[1][i / 2] = min[1][i / 2].max(h);
        }
        min
    }
    fn least(&self, gap: i32, least: &impl Fn(T) -> (i32, i32)) -> (i32, i32) {
        match self {
            Self::Pane(p) => least(*p),
            Self::Grid { panes, .. } => {
                let [[l, r], [t, b]] = Self::tracks(panes, least);
                (l + gap + r, t + gap + b)
            }
            Self::Line { axis, parts } => {
                let gaps = gap * (parts.len() as i32 - 1);
                let start = match axis {
                    Axis::Row => (gaps, 0),
                    Axis::Column => (0, gaps),
                };
                parts.iter().map(|p| p.0.least(gap, least)).fold(start, |all, one| match axis {
                    Axis::Row => (all.0 + one.0, all.1.max(one.1)),
                    Axis::Column => (all.0.max(one.0), all.1 + one.1),
                })
            }
        }
    }
    /// Smallest lengths of the parts of a line, along it.
    fn leasts(axis: Axis, parts: &[(Self, u32)], gap: i32, least: &impl Fn(T) -> (i32, i32)) -> Vec<i32> {
        parts.iter().map(|p| axis.along(p.0.least(gap, least))).collect()
    }
    fn respect(&mut self, frame: Rect, gap: i32, least: &impl Fn(T) -> (i32, i32)) -> bool {
        match self {
            Self::Pane(_) => true,
            Self::Grid { shares: own, panes } => {
                let min = Self::tracks(panes, least);
                for (i, axis) in [Axis::Row, Axis::Column].into_iter().enumerate() {
                    let mut n = lengths(&two(own[i]), (axis.span(frame).1 - gap).max(0));
                    let before = n.clone();
                    if !respect(&mut n, &min[i]) {
                        return false;
                    }
                    if n != before {
                        own[i] = shares(&n)[0];
                    }
                }
                true
            }
            Self::Line { axis, parts } => {
                let axis = *axis;
                let room = (axis.span(frame).1 - gap * (parts.len() as i32 - 1)).max(0);
                let mut n = lengths(&Self::shares_of(parts), room);
                let before = n.clone();
                if !respect(&mut n, &Self::leasts(axis, parts, gap, least)) {
                    return false;
                }
                if n != before {
                    parts.iter_mut().zip(shares(&n)).for_each(|(p, n)| p.1 = n);
                }
                let rooms = Self::rooms(axis, &Self::shares_of(parts), frame, gap);
                parts.iter_mut().zip(rooms).all(|(p, r)| p.0.respect(r, gap, least))
            }
        }
    }
    /// Moves separator `index` of the line found at the end of `way`.
    fn slide(
        &mut self,
        way: &[usize],
        index: usize,
        at: i32,
        frame: Rect,
        gap: i32,
        least: &impl Fn(T) -> (i32, i32),
    ) -> bool {
        match self {
            Self::Pane(_) => false,
            Self::Grid { shares: own, panes } => {
                let (i, axis) = if index == 0 { (0, Axis::Row) } else { (1, Axis::Column) };
                let min = Self::tracks(panes, least)[i];
                let (start, whole) = axis.span(frame);
                let mut n = lengths(&two(own[i]), (whole - gap).max(0));
                let moved = slide(&mut n, 0, at - start, &min);
                if moved {
                    own[i] = shares(&n)[0];
                }
                moved
            }
            Self::Line { axis, parts } => {
                let axis = *axis;
                let rooms = Self::rooms(axis, &Self::shares_of(parts), frame, gap);
                if let [next, rest @ ..] = way {
                    return parts[*next].0.slide(rest, index, at, rooms[*next], gap, least);
                }
                let mut n: Vec<i32> = rooms.iter().map(|r| axis.span(*r).1).collect();
                let moved =
                    slide(&mut n, index, at - axis.span(rooms[index]).0, &Self::leasts(axis, parts, gap, least));
                if moved {
                    parts.iter_mut().zip(shares(&n)).for_each(|(p, n)| p.1 = n);
                }
                moved
            }
        }
    }
    /// The frame goes from `was` to `now`: the panes along a side that moved take the difference, the others keep their
    /// sizes.
    fn stretch(&mut self, was: Rect, now: Rect, gap: i32) {
        match self {
            Self::Pane(_) => {}
            Self::Grid { shares: own, .. } => {
                for (i, axis) in [Axis::Row, Axis::Column].into_iter().enumerate() {
                    let mut n = lengths(&two(own[i]), (axis.span(was).1 - gap).max(0));
                    if axis.span(was) != axis.span(now) && stretch(&mut n, axis.span(was), axis.span(now)) {
                        own[i] = shares(&n)[0];
                    }
                }
            }
            Self::Line { axis, parts } => {
                let axis = *axis;
                let before = Self::rooms(axis, &Self::shares_of(parts), was, gap);
                let mut n: Vec<i32> = before.iter().map(|r| axis.span(*r).1).collect();
                if axis.span(was) != axis.span(now) && stretch(&mut n, axis.span(was), axis.span(now)) {
                    parts.iter_mut().zip(shares(&n)).for_each(|(p, n)| p.1 = n);
                }
                let after = Self::rooms(axis, &Self::shares_of(parts), now, gap);
                let rooms = before.into_iter().zip(after);
                parts.iter_mut().zip(rooms).for_each(|(p, (was, now))| p.0.stretch(was, now, gap));
            }
        }
    }
    /// Separator that the side `edge` of pane `it` touches, as a line and a rank in it. `None`: a side of the group.
    fn touched(&self, it: T, edge: Edge, way: &mut Vec<usize>) -> Option<(Vec<usize>, usize)> {
        match self {
            Self::Pane(_) => None,
            Self::Grid { panes, .. } => {
                let i = panes.iter().position(|&p| p == it)?;
                let (rank, index) = if edge.axis() == Axis::Row { (i % 2, 0) } else { (i / 2, 1) };
                (rank == usize::from(edge.is_first())).then(|| (way.clone(), index))
            }
            Self::Line { axis, parts } => {
                let holds = |n: &Self| {
                    let mut all = Vec::new();
                    n.panes(&mut all, 0);
                    all.iter().any(|p| p.0 == it)
                };
                let i = parts.iter().position(|p| holds(&p.0))?;
                way.push(i);
                let inside = parts[i].0.touched(it, edge, way);
                way.pop();
                inside.or_else(|| {
                    let index =
                        if edge.is_first() { i.checked_sub(1)? } else { Some(i).filter(|i| i + 1 < parts.len())? };
                    (*axis == edge.axis()).then(|| (way.clone(), index))
                })
            }
        }
    }
}

impl<T: Copy + PartialEq> Split<T> {
    /// Equal panes. `None` unless there are two to [`MOST`] different ones.
    pub fn new(axis: Axis, panes: &[T]) -> Option<Self> {
        Self::with_parts(axis, &panes.iter().map(|&p| (p, 1)).collect::<Vec<_>>())
    }
    /// Panes of one line, whose parts are given in any unit.
    pub fn with_parts(axis: Axis, panes: &[(T, u32)]) -> Option<Self> {
        Self::of(Node::Line { axis, parts: panes.iter().map(|&(p, n)| (Node::Pane(p), n)).collect() })
    }
    /// Two rows of two.
    pub fn grid(panes: &[T]) -> Option<Self> {
        Self::of(Node::Grid { shares: [WHOLE / 2; 2], panes: panes.try_into().ok()? })
    }
    /// Checks what a layout must be, and makes its parts right.
    fn of(mut root: Node<T>) -> Option<Self> {
        let mut all = Vec::new();
        root.panes(&mut all, 0);
        let twice = all.iter().enumerate().any(|(i, p)| all[..i].iter().any(|o| o.0 == p.0));
        if twice || !(2..=MOST).contains(&all.len()) {
            return None;
        }
        root.change(even_out);
        Some(Self { root, expanded: false })
    }

    pub fn is_grid(&self) -> bool {
        matches!(self.root, Node::Grid { .. })
    }
    /// A single line of panes: nothing is divided twice.
    pub fn is_flat(&self) -> bool {
        matches!(&self.root, Node::Line { parts, .. } if parts.iter().all(|p| matches!(p.0, Node::Pane(_))))
    }
    /// True if the sizes of one make sense in the other. In a single line, the direction does not matter.
    pub fn is_like<U: Copy + PartialEq>(&self, o: &Split<U>) -> bool {
        if self.is_flat() && o.is_flat() { self.len() == o.len() } else { self.root.alike(&o.root) }
    }
    /// Direction of the first division.
    pub fn axis(&self) -> Axis {
        match &self.root {
            Node::Line { axis, .. } => *axis,
            _ => Axis::Row,
        }
    }
    /// The panes from the left to the right and from the top to the bottom, one line after the other.
    pub fn panes(&self) -> std::vec::IntoIter<T> {
        self.parts().map(|p| p.0).collect::<Vec<_>>().into_iter()
    }
    /// Each pane with its part of its own line, out of 10 000.
    pub fn parts(&self) -> std::vec::IntoIter<(T, u32)> {
        let mut all = Vec::new();
        self.root.panes(&mut all, WHOLE);
        all.into_iter()
    }
    pub fn len(&self) -> usize {
        self.parts().len()
    }
    /// Never true: a layout without panes does not exist.
    pub fn is_empty(&self) -> bool {
        false
    }
    pub fn position(&self, it: T) -> Option<usize> {
        self.panes().position(|p| p == it)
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

    /// The same layout for the ranks of the panes: what is remembered of it.
    pub fn proportions(&self) -> Split<usize> {
        let all: Vec<T> = self.panes().collect();
        // Every pane has a rank: nothing is dropped.
        let root = self.root.map(&|p| all.iter().position(|&o| o == p)).unwrap_or(Node::Pane(0));
        Split { root, expanded: false }
    }
    pub fn restore_parts(&mut self, saved: &Split<usize>) {
        if self.is_like(saved) {
            self.root.resize_like(&saved.root);
        }
    }
    /// Gives this part to the first of two panes.
    pub fn preset(&mut self, first: u32) -> bool {
        if self.len() != 2 || !(LEAST..=WHOLE - LEAST).contains(&first) {
            return false;
        }
        self.expanded = false;
        self.root.change(|n| n.copy_from_slice(&two(first)));
        true
    }

    /// The same layout for other names of the panes. A pane without one is dropped, and the others share its room:
    /// `None` if fewer than two are left.
    pub fn map<U: Copy + PartialEq>(&self, f: impl Fn(T) -> Option<U>) -> Option<Split<U>> {
        let mut s = Split::of(self.root.map(&f)?)?;
        s.expanded = self.expanded;
        Some(s)
    }

    // --- Changes -----------------------------------------------------------------------------

    /// Makes `axis` the direction of the first division. A grid becomes a single line.
    pub fn turn(&mut self, axis: Axis) -> bool {
        if let Node::Grid { panes, .. } = &self.root {
            self.root = Node::line(axis, panes.iter().map(|&p| (Node::Pane(p), 1)).collect());
            return true;
        }
        let other = self.axis() != axis;
        if other {
            self.root.transpose();
        }
        other
    }
    pub fn equalize(&mut self) {
        self.root.equalize();
    }
    /// `new` takes the pane of `old`. False if `old` has none, or if `new` already has one.
    pub fn replace(&mut self, old: T, new: T) -> bool {
        if self.holds(new) || !self.holds(old) {
            return false;
        }
        self.root.panes_mut(&mut |p| {
            if *p == old {
                *p = new;
            }
        });
        true
    }
    /// Exchanges two tabs. The panes keep their sizes.
    pub fn swap(&mut self, a: T, b: T) -> bool {
        if a == b || !self.holds(a) || !self.holds(b) {
            return false;
        }
        self.root.panes_mut(&mut |p| {
            if *p == a {
                *p = b;
            } else if *p == b {
                *p = a;
            }
        });
        true
    }
    /// Pane before or after `from`, going round.
    pub fn beside(&self, from: T, forward: bool) -> Option<T> {
        let all: Vec<T> = self.panes().collect();
        let (i, n) = (all.iter().position(|&p| p == from)?, all.len());
        Some(all[if forward { i + 1 } else { i + n - 1 } % n])
    }
    /// Nearest pane on this side of `from`, the one that faces it the most.
    pub fn towards(&self, from: T, edge: Edge) -> Option<T> {
        const FRAME: Rect = Rect::new(0, 0, WHOLE as i32, WHOLE as i32);
        let all = self.places(FRAME, 0);
        let own = all.iter().find(|p| p.0 == from)?.1;
        let facing = |r: Rect| {
            let ((a, n), (b, m)) = (edge.axis().turned().span(own), edge.axis().turned().span(r));
            (a + n).min(b + m) - a.max(b)
        };
        let gone = |r: Rect| {
            let ((a, n), (b, m)) = (edge.axis().span(own), edge.axis().span(r));
            if edge.is_first() { a - (b + m) } else { b - (a + n) }
        };
        all.into_iter()
            .filter(|&(p, r)| p != from && facing(r) > 0 && gone(r) >= 0)
            .min_by_key(|&(_, r)| (gone(r), -facing(r)))
            .map(|p| p.0)
    }
    /// Gives `it` a pane of the first line, before the pane that has the rank `at`, with an equal share: the others shrink
    /// together. False if there is no room.
    pub fn add(&mut self, it: T, at: usize) -> bool {
        let n = self.len();
        if self.holds(it) || n >= MOST {
            return false;
        }
        self.root.loosen();
        let Node::Line { axis, parts } = &mut self.root else { return false };
        // Rank of each part's first pane.
        let mut before = 0;
        let place = parts.iter().position(|(node, _)| {
            let mut inside = Vec::new();
            node.panes(&mut inside, 0);
            before += inside.len();
            before > at
        });
        let (axis, mut all) = (*axis, std::mem::take(parts));
        let share = WHOLE / all.len() as u32;
        all.insert(place.unwrap_or(all.len()), (Node::Pane(it), share));
        self.root = Node::line(axis, all);
        self.expanded = false;
        true
    }
    /// The layout with `it` at this place, where it goes from its present one if it has one. `None` if it cannot.
    #[must_use]
    pub fn placed(&self, it: T, spot: Spot<T>) -> Option<Self> {
        let mut s = self.clone();
        s.expanded = false;
        let edge = match spot {
            Spot::Side(e) | Spot::Beside(_, e) => e,
        };
        if matches!(spot, Spot::Beside(of, _) if of == it || !self.holds(of)) {
            return None;
        }
        let pair = |o: T| Self::new(edge.axis(), &if edge.is_first() { [it, o] } else { [o, it] });
        if s.holds(it) {
            if s.len() == 2 {
                let made = pair(s.panes().find(|&p| p != it)?)?;
                return Some(if made.is_same(&s) { s } else { made });
            }
            s.root = s.root.without(it)?;
        } else if s.len() >= MOST {
            return None;
        }
        match spot {
            Spot::Beside(of, _) => _ = s.root.divide(of, edge, it),
            // At an end of the first line, an equal share. Across it, half of the group.
            Spot::Side(_) if s.axis() == edge.axis() && !s.is_grid() => {
                _ = s.add(it, if edge.is_first() { 0 } else { MOST })
            }
            Spot::Side(_) => {
                let (new, old) = ((Node::Pane(it), 1), (s.root, 1));
                s.root = Node::line(edge.axis(), if edge.is_first() { vec![new, old] } else { vec![old, new] });
            }
        }
        // Dropped where it was: the sizes do not change.
        Some(if s.is_same(self) { Self { expanded: false, ..self.clone() } } else { s })
    }
    /// The same panes, divided in the same way, whatever their sizes.
    fn is_same(&self, o: &Self) -> bool {
        self.root.alike(&o.root) && self.panes().eq(o.panes())
    }
    /// Takes the pane of `it` away: its neighbours share its room. False if a single pane would be left: there is no
    /// layout any more.
    #[must_use]
    pub fn remove(&mut self, it: T) -> bool {
        if !self.holds(it) {
            return true;
        }
        if self.len() == 2 {
            return false;
        }
        if let Some(root) = self.root.clone().without(it) {
            self.root = root;
        }
        true
    }

    // --- Geometry ----------------------------------------------------------------------------

    /// Places of the panes in `frame`, in order, as if none was expanded.
    pub fn places(&self, frame: Rect, gap: i32) -> Vec<(T, Rect)> {
        let mut out = Vec::new();
        self.root.places(frame, gap, &mut out);
        out
    }
    /// Place of `it` as it is shown: the whole frame for an expanded one.
    pub fn place_of(&self, it: T, frame: Rect, gap: i32) -> Option<Rect> {
        if self.expanded {
            return self.holds(it).then_some(frame);
        }
        self.places(frame, gap).into_iter().find(|p| p.0 == it).map(|p| p.1)
    }
    fn seams(&self, frame: Rect, gap: i32) -> Vec<Seam> {
        let mut out = Vec::new();
        if !self.expanded {
            self.root.seams(frame, gap, &mut Vec::new(), &mut out);
        }
        out
    }
    /// Separators: those of the first line, then those of its parts. None while a pane is expanded.
    pub fn separators(&self, frame: Rect, gap: i32) -> Vec<Rect> {
        self.seams(frame, gap).into_iter().map(|s| s.place).collect()
    }
    /// Direction in which separator `index` moves.
    pub fn separator_axis(&self, index: usize) -> Axis {
        self.seams(Rect::default(), 0).get(index).map_or_else(|| self.axis(), |s| s.axis)
    }

    /// Size that the frame needs for each pane to have at least its own, given in `least`.
    pub fn least(&self, gap: i32, least: impl Fn(T) -> (i32, i32)) -> (i32, i32) {
        self.root.least(gap, &least)
    }
    /// Gives each pane at least its own size, taken from those that have some to spare. False if the frame is too small.
    pub fn respect(&mut self, frame: Rect, gap: i32, least: impl Fn(T) -> (i32, i32)) -> bool {
        let mut root = self.root.clone();
        let done = root.respect(frame, gap, &least);
        if done {
            self.root = root;
        }
        done
    }
    /// Moves separator `i` so that it starts at `at`, on the screen. It stops where what is on one of its two sides reaches
    /// its smallest size. The rest does not change.
    pub fn slide(&mut self, i: usize, at: i32, frame: Rect, gap: i32, least: impl Fn(T) -> (i32, i32)) -> bool {
        let Some(s) = self.seams(frame, gap).into_iter().nth(i) else { return false };
        self.root.slide(&s.line, s.index, at, frame, gap, &least)
    }

    /// The user moved or resized the pane of `it` itself, to `now`. Gives the new frame: an edge shared with a
    /// neighbour moves the separator, the others move the edge of the group.
    pub fn follow(&mut self, it: T, now: Rect, frame: Rect, gap: i32, least: impl Fn(T) -> (i32, i32)) -> Rect {
        let Some(was) = self.place_of(it, frame, gap) else { return frame };
        if (now.w(), now.h()) == (was.w(), was.h()) {
            return frame.offset(now.l - was.l, now.t - was.t);
        }
        if self.expanded {
            return now;
        }
        let (mut to, mut seams) = (frame, Vec::new());
        for edge in Edge::ALL {
            let (at, side) = match edge {
                Edge::Left => (now.l, &mut to.l),
                Edge::Right => (now.r, &mut to.r),
                Edge::Top => (now.t, &mut to.t),
                Edge::Bottom => (now.b, &mut to.b),
            };
            match self.root.touched(it, edge, &mut Vec::new()) {
                Some((line, index)) => seams.push((line, index, if edge.is_first() { at - gap } else { at })),
                None => *side = at,
            }
        }
        self.root.stretch(frame, to, gap);
        for (line, index, at) in seams {
            self.root.slide(&line, index, at, to, gap, &least);
        }
        to
    }
}

// --- As text -------------------------------------------------------------------------------------

/// In a file, a pane is the place of its tab in the group, from 0.
///
/// A single line and a grid are written as they always were. Anything else starts with `tree`, which the versions before
/// 0.7 do not know: they open the group with one visible tab.
impl Split<usize> {
    /// Such as `row 0:5000 2:5000`, `grid:5000:5000 0:2500 …`, or `tree row 0:5000 column:5000( 1:5000 2:5000 )`. With
    /// `expanded` at the end if one pane takes the whole group for a while.
    pub fn to_text(&self) -> String {
        let mut s = match &self.root {
            Node::Grid { shares: [x, y], .. } => format!("grid:{x}:{y}"),
            _ if self.is_flat() => self.axis().word().to_owned(),
            _ => format!("tree {}", self.axis().word()),
        };
        match &self.root {
            Node::Line { parts, .. } => parts.iter().for_each(|(n, part)| n.write(*part, &mut s)),
            _ => self.parts().for_each(|(i, part)| _ = write!(s, " {i}:{part}")),
        }
        s + if self.expanded { " expanded" } else { "" }
    }
    /// Reads a layout. A damaged pane loses only itself.
    pub fn read(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace().peekable();
        words.next_if_eq(&"tree");
        // The lines that are open, the outer one first: what each is, its part in the one around, and what it holds.
        let mut open = vec![(Shape::read(words.next()?)?, 0, Vec::new())];
        let mut expanded = false;
        for w in words {
            if w == "expanded" {
                expanded = true;
            } else if w == ")" {
                if open.len() > 1
                    && let Some((shape, part, inside)) = open.pop()
                    && let Some(node) = shape.build(inside)
                    && let Some(around) = open.last_mut()
                {
                    around.2.push((node, part));
                }
            } else if let Some(head) = w.strip_suffix('(') {
                let (shape, part) = head.rsplit_once(':')?;
                if open.len() >= DEEPEST {
                    return None;
                }
                open.push((Shape::read(shape)?, part.parse().ok().filter(|p| *p <= WHOLE)?, Vec::new()));
            } else {
                let pane = w.split_once(':').and_then(|(i, part)| Some((i.parse().ok()?, part.parse().ok()?)));
                if let (Some((i, part)), Some(line)) = (pane.filter(|p: &(usize, u32)| p.1 <= WHOLE), open.last_mut()) {
                    line.2.push((Node::Pane(i), part));
                }
            }
        }
        let (shape, _, inside) = open.into_iter().next()?;
        let mut s = Self::of(shape.build(inside)?)?;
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

/// A division as it is written, without what it holds.
enum Shape {
    Line(Axis),
    Grid([u32; 2]),
}

impl Shape {
    fn read(word: &str) -> Option<Self> {
        let Some(spec) = word.strip_prefix("grid:") else { return Axis::parse(word).map(Self::Line) };
        let (x, y) = spec.split_once(':')?;
        let shares = [x.parse().ok()?, y.parse().ok()?];
        shares.iter().all(|n| (1..WHOLE).contains(n)).then_some(Self::Grid(shares))
    }
    fn build(self, inside: Vec<(Node<usize>, u32)>) -> Option<Node<usize>> {
        let (axis, shares) = match self {
            Self::Line(axis) => (axis, None),
            Self::Grid(shares) => (Axis::Row, Some(shares)),
        };
        if let (Some(shares), [(Node::Pane(a), _), (Node::Pane(b), _), (Node::Pane(c), _), (Node::Pane(d), _)]) =
            (shares, &inside[..])
        {
            return Some(Node::Grid { shares, panes: [*a, *b, *c, *d] });
        }
        (!inside.is_empty()).then(|| Node::line(axis, inside))
    }
}

impl Node<usize> {
    fn write(&self, part: u32, s: &mut String) {
        let (head, inside) = match self {
            Self::Pane(i) => {
                _ = write!(s, " {i}:{part}");
                return;
            }
            Self::Line { axis, parts } => (axis.word().to_owned(), parts.clone()),
            Self::Grid { shares: [x, y], panes } => {
                (format!("grid:{x}:{y}"), panes.iter().map(|&p| (Self::Pane(p), WHOLE / 4)).collect())
            }
        };
        _ = write!(s, " {head}:{part}(");
        inside.iter().for_each(|(n, part)| n.write(*part, s));
        s.push_str(" )");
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
    fn only_different_panes_make_a_layout_and_not_too_many() {
        assert!(Split::new(Axis::Row, &['a']).is_none());
        assert!(Split::new(Axis::Row, &['a', 'a']).is_none());
        let many: Vec<usize> = (0..=MOST).collect();
        assert!(Split::new(Axis::Row, &many[..MOST]).is_some());
        assert!(Split::new(Axis::Row, &many).is_none());
    }

    #[test]
    fn panes_and_separators_fill_the_frame_to_the_pixel() {
        for axis in [Axis::Row, Axis::Column] {
            for n in 2..=MOST {
                let names = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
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
        assert!("defgh".chars().all(|p| s.add(p, 9)) && !s.add('i', 0), "no room left");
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
        for bad in [
            "",
            "row",
            "row 0:5000",
            "row 0:1 0:1",
            "diagonal 0:1 1:1",
            "row 0:1 1:1 2:1 3:1 4:1 5:1 6:1 7:1 8:1",
            "row 0 1",
        ] {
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

    // --- Lines inside lines --------------------------------------------------------------------

    /// `a` on the left, `b` above `c` on the right.
    fn nested() -> Split<char> {
        two().placed('c', Spot::Beside('b', Edge::Bottom)).expect("room for a third pane")
    }
    fn place(s: &Split<char>, p: char) -> Rect {
        s.place_of(p, FRAME, GAP).expect("a pane")
    }
    fn area(r: Rect) -> i32 {
        r.w() * r.h()
    }

    #[test]
    fn a_pane_is_divided_without_touching_the_others() {
        let (before, s) = (two(), nested());
        assert_eq!(s.panes().collect::<String>(), "abc");
        assert_eq!(place(&s, 'a'), place(&before, 'a'));
        let (b, c, was) = (place(&s, 'b'), place(&s, 'c'), place(&before, 'b'));
        assert_eq!((b.l, b.r, b.t, c.b), (was.l, was.r, was.t, was.b));
        assert_eq!((c.t - b.b, b.h(), c.h()), (GAP, 296, 296));
        assert!(!s.is_flat() && !s.is_grid() && s.axis() == Axis::Row);
        // Along its own line, the new pane takes half of the room of its neighbour, and the line stays single.
        let s = two().placed('c', Spot::Beside('a', Edge::Left)).expect("room");
        assert!(s.is_flat());
        assert_eq!(s.parts().collect::<Vec<_>>(), [('c', 2500), ('a', 2500), ('b', 5000)]);
    }

    #[test]
    fn a_pane_along_a_whole_side_of_the_group() {
        let s = two().placed('c', Spot::Side(Edge::Bottom)).expect("room");
        let (a, c) = (place(&s, 'a'), place(&s, 'c'));
        assert_eq!((c.l, c.r, c.b, a.b + GAP), (FRAME.l, FRAME.r, FRAME.b, c.t));
        assert_eq!(s.axis(), Axis::Column);
        let s = s.placed('d', Spot::Side(Edge::Left)).expect("room");
        assert_eq!(s.panes().collect::<String>(), "dabc");
        assert_eq!((place(&s, 'd').t, place(&s, 'd').b), (FRAME.t, FRAME.b));
        // In the direction of the first line, as it was before there were lines inside lines.
        assert_eq!(two().placed('c', Spot::Side(Edge::Right)), {
            let mut s = two();
            s.add('c', 2);
            Some(s)
        });
    }

    #[test]
    fn a_pane_moves_inside_its_layout_and_stays_when_dropped_at_its_place() {
        let mut s = nested();
        s.slide(0, 500, FRAME, GAP, none);
        assert_eq!(s.placed('c', Spot::Beside('b', Edge::Bottom)), Some(s.clone()), "already there: same sizes");
        let moved = s.placed('c', Spot::Beside('a', Edge::Top)).expect("room");
        assert_eq!(moved.panes().collect::<String>(), "cab");
        assert_eq!(place(&moved, 'b'), Rect { t: FRAME.t, b: FRAME.b, ..place(&s, 'b') }, "b has its column alone");
        assert_eq!(s.placed('a', Spot::Beside('a', Edge::Top)), None);
        assert_eq!(s.placed('z', Spot::Beside('y', Edge::Top)), None);
        assert_eq!(
            two().placed('a', Spot::Beside('b', Edge::Right)).map(|s| s.panes().collect()),
            Some("ba".to_owned())
        );
        assert_eq!(two().placed('a', Spot::Side(Edge::Left)), Some(two()));
    }

    #[test]
    fn a_pane_removed_from_an_inner_line_gives_its_room_back() {
        let mut s = nested();
        let (a, c) = (place(&s, 'a'), place(&s, 'c'));
        assert!(s.remove('b'));
        assert_eq!(s, two().map(|p| Some(if p == 'b' { 'c' } else { p })).expect("two panes"));
        assert_eq!((place(&s, 'a'), place(&s, 'c')), (a, Rect { t: FRAME.t, ..c }));
        // A line left alone in the other direction joins the one around: `a | (b / (c | d))` without `b` is a single row.
        let mut s = nested().placed('d', Spot::Beside('c', Edge::Right)).expect("room");
        assert!(s.remove('b') && s.is_flat());
        assert_eq!(s.parts().collect::<Vec<_>>(), [('a', 5000), ('c', 2500), ('d', 2500)]);
    }

    #[test]
    fn a_pane_added_to_a_grid_opens_it() {
        let g = Split::grid(&['a', 'b', 'c', 'd']).expect("four panes");
        let s = g.placed('e', Spot::Beside('d', Edge::Right)).expect("room");
        assert!(!s.is_grid() && s.len() == 5);
        for p in ['a', 'b', 'c'] {
            assert_eq!(place(&s, p), place(&g, p));
        }
        let s = g.placed('e', Spot::Side(Edge::Left)).expect("room");
        assert_eq!(s.len(), 5);
        assert_eq!(Split::read(&s.proportions().to_text()), Some(s.proportions()), "a grid inside a line");
    }

    #[test]
    fn an_inner_separator_moves_only_what_it_separates() {
        let mut s = nested();
        let seams = s.separators(FRAME, GAP);
        assert_eq!((seams.len(), s.separator_axis(0), s.separator_axis(1)), (2, Axis::Row, Axis::Column));
        assert_eq!((seams[1].l, seams[1].r), (place(&s, 'b').l, FRAME.r));
        let a = place(&s, 'a');
        assert!(s.slide(1, seams[1].t + 70, FRAME, GAP, none));
        assert_eq!((place(&s, 'a'), place(&s, 'b').h(), place(&s, 'c').h()), (a, 366, 226));
        // The outer one stops where the widest of the inner panes cannot be narrower.
        assert!(s.slide(0, 5000, FRAME, GAP, |p| if p == 'c' { (420, 0) } else { (100, 0) }));
        assert_eq!((place(&s, 'b').w(), place(&s, 'c').w()), (420, 420));
        assert!(!s.slide(2, 0, FRAME, GAP, none), "no such separator");
    }

    #[test]
    fn inner_panes_get_the_size_that_they_need() {
        let least = |p| if p == 'c' { (600, 450) } else { (200, 100) };
        let mut s = nested();
        assert_eq!(s.least(GAP, least), (808, 558));
        assert!(s.respect(FRAME, GAP, least));
        let c = place(&s, 'c');
        assert!(c.w() >= 600 && c.h() >= 450, "{c:?}");
        let before = s.clone();
        assert!(!s.respect(Rect::new(0, 0, 807, 600), GAP, least) && s == before, "refused, nothing changes");
    }

    #[test]
    fn an_inner_pane_resized_by_its_border_moves_what_it_touches() {
        let mut s = nested();
        let c = place(&s, 'c');
        // On the left the outer separator, at the top the inner one: the group does not move.
        assert_eq!(s.follow('c', Rect { l: c.l - 40, t: c.t - 30, ..c }, FRAME, GAP, none), FRAME);
        assert_eq!(place(&s, 'c'), Rect { l: c.l - 40, t: c.t - 30, ..c });
        assert_eq!((place(&s, 'b').l, place(&s, 'b').b), (c.l - 40, c.t - 30 - GAP));
        // At the bottom and on the right, the sides of the group: `a` only grows with the height.
        let (a, c) = (place(&s, 'a'), place(&s, 'c'));
        let to = s.follow('c', Rect { r: c.r + 60, b: c.b + 20, ..c }, FRAME, GAP, none);
        assert_eq!(to, Rect { r: FRAME.r + 60, b: FRAME.b + 20, ..FRAME });
        assert_eq!(s.place_of('a', to, GAP), Some(Rect { b: a.b + 20, ..a }));
        assert_eq!(s.place_of('c', to, GAP), Some(Rect { r: c.r + 60, b: c.b + 20, ..c }));
    }

    #[test]
    fn the_keyboard_goes_to_the_pane_on_that_side() {
        let s = nested();
        assert_eq!((s.towards('a', Edge::Right), s.towards('b', Edge::Left)), (Some('b'), Some('a')));
        assert_eq!((s.towards('b', Edge::Bottom), s.towards('c', Edge::Top)), (Some('c'), Some('b')));
        assert_eq!((s.towards('c', Edge::Left), s.towards('a', Edge::Top)), (Some('a'), None));
        assert_eq!(s.towards('z', Edge::Top), None);
    }

    #[test]
    fn turning_a_layout_with_inner_lines_turns_them_too() {
        let mut s = nested();
        assert!(s.turn(Axis::Column) && !s.turn(Axis::Column));
        assert_eq!((place(&s, 'a').w(), place(&s, 'b').t, place(&s, 'c').t), (FRAME.w(), 354, 354));
        assert!(s.turn(Axis::Row));
        assert_eq!(s, nested());
    }

    #[test]
    fn a_layout_with_inner_lines_is_written_and_read_back() {
        let mut s = nested().proportions();
        assert_eq!(s.to_text(), "tree row 0:5000 column:5000( 1:5000 2:5000 )");
        assert_eq!(Split::read(&s.to_text()), Some(s.clone()));
        s.expand(true);
        assert_eq!(Split::read(&s.to_text()), Some(s.clone()));
        // A tab that is not there: the line that it leaves alone disappears.
        assert_eq!(s.without(2).map(|s| s.to_text()), Some("row 0:5000 1:5000 expanded".to_owned()));
        assert_eq!(s.within(2), s.without(2));
    }

    #[test]
    fn a_damaged_tree_keeps_what_it_can_and_never_goes_too_deep() {
        let read = |t: &str| Split::read(t).map(|s| s.to_text());
        assert_eq!(read("tree row 0:5000 column:5000( 1:5000 x:1 )"), Some("row 0:5000 1:5000".into()));
        assert_eq!(read("tree row 0:5000 column:5000( ) 1:5000"), Some("row 0:5000 1:5000".into()));
        assert_eq!(read("tree row 0:5000 ) 1:5000"), Some("row 0:5000 1:5000".into()));
        // A line of the same direction as the one around is the same line.
        assert_eq!(read("tree row 0:5000 row:5000( 1:5000 2:5000 )"), Some("row 0:5000 1:2500 2:2500".into()));
        for bad in [
            "tree",
            "tree row",
            "tree row 0:1 column:1( 0:1 1:1 )",
            "tree row 0:1 diagonal:1( 1:1 2:1 )",
            "tree row 0:1 column:99999( 1:1 2:1 )",
        ] {
            assert_eq!(read(bad), None, "{bad}");
        }
        let deep = format!("tree row 0:1 {} 1:1", "column:1( row:1( ".repeat(5000));
        assert_eq!(read(&deep), None);
    }

    /// Hundreds of layouts made as a user would, tab after tab, in any order.
    #[test]
    fn any_layout_fills_its_frame_and_survives_everything() {
        let mut seed = 0x2545_f491_u32;
        let mut random = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as usize % n
        };
        for _ in 0..400 {
            let mut s = Split::new(if random(2) == 0 { Axis::Row } else { Axis::Column }, &[0, 1]).expect("two panes");
            for _ in 0..12 {
                let (it, of, edge) = (random(MOST), random(MOST), Edge::ALL[random(4)]);
                let spot = if random(4) == 0 { Spot::Side(edge) } else { Spot::Beside(of, edge) };
                match random(6) {
                    0 if s.len() > 2 => assert!(s.remove(it)),
                    1 => _ = s.swap(it, of),
                    2 => _ = s.turn(edge.axis()),
                    3 => {
                        let n = s.separators(FRAME, GAP).len();
                        s.slide(random(n), random(1200) as i32, FRAME, GAP, |_| (100, 60));
                    }
                    _ => s = s.placed(it, spot).unwrap_or(s),
                }
                let all: Vec<usize> = s.panes().collect();
                assert!((2..=MOST).contains(&all.len()) && all.iter().enumerate().all(|(i, p)| !all[..i].contains(p)));
                let frame = Rect::new(-1283, 7, -1283 + 1500 + random(40) as i32, 1100 + random(40) as i32);
                let (places, seams) = (s.places(frame, GAP), s.separators(frame, GAP));
                let rooms: Vec<Rect> = places.iter().map(|p| p.1).chain(seams.iter().copied()).collect();
                let text = s.to_text();
                assert!(rooms.iter().all(|r| frame.covers(*r) && r.w() > 0 && r.h() > 0), "{text}: {rooms:?}");
                assert_eq!(rooms.iter().map(|r| area(*r)).sum::<i32>(), area(frame), "{text}: holes or covers");
                let back = Split::read(&text).expect("written by this program");
                // A part under the smallest one that a file may hold grows a little when it is read.
                let near = back.parts().zip(s.parts()).all(|(a, b)| a.1.abs_diff(b.1) <= LEAST / 2);
                assert!(back.is_same(&s) && near, "{text}: {}", back.to_text());
                let mut fitted = s.clone();
                let (w, h) = s.least(GAP, |_| (150, 90));
                let room = Rect::new(0, 0, w, h);
                assert!(fitted.respect(room, GAP, |_| (150, 90)), "{text} in {room:?}");
                assert!(fitted.places(room, GAP).iter().all(|p| p.1.w() >= 149 && p.1.h() >= 89), "{text}");
            }
        }
    }
}
