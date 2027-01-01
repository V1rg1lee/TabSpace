//! The bar of a group: the side where it stands, the room it takes, and the place of everything in it.
//!
//! Pure computations, without any call to Windows.

use crate::model::geom::{Rect, bring_into, scale};
use crate::model::tabs::{Goes, Piece};
use crate::model::text::Direction;
use std::ops::Range;

/// Side of the windows where the bar of a group stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    /// Physical left/right (above/below for a column), given logical neighbours.
    pub(crate) fn visual_pair<T>(self, direction: Direction, before: T, after: T) -> (T, T) {
        if !self.vertical() && direction == Direction::Rtl { (after, before) } else { (before, after) }
    }

    /// Tabs one above the other.
    pub const fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

/// What a bar shows of its tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarSize {
    #[default]
    Normal,
    Compact,
    /// Icons without titles.
    Icons,
}

/// When a bar is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hiding {
    #[default]
    Never,
    /// A thin line, until the pointer comes on it.
    Always,
}

/// Thickness of the line left by a hidden bar, in logical pixels.
pub const LINE: i32 = 6;
/// Everywhere but on top, windows end with an invisible border that takes the pointer to resize them. It covers what is
/// just beside them.
const GRIP: i32 = 8;
/// Width of the column of icons.
const COLUMN: i32 = 44;

impl BarSize {
    /// Room taken beside the windows, in logical pixels. `column`: width of the columns with titles.
    pub const fn thickness(self, side: Side, column: i32) -> i32 {
        match (self, side.vertical()) {
            (Self::Normal | Self::Icons, false) => 36,
            (Self::Compact, false) => 28,
            (Self::Icons, true) => COLUMN,
            (_, true) => column,
        }
    }
    /// Height of a tab in a column.
    const fn row(self) -> i32 {
        match self {
            Self::Normal | Self::Icons => 36,
            Self::Compact => 28,
        }
    }
}

/// How the bar of a group stands and shows itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stance {
    pub side: Side,
    pub size: BarSize,
    pub hiding: Hiding,
    /// Width of the columns with titles, in logical pixels.
    pub column: i32,
}

impl Stance {
    /// Room kept free for the bar on a screen of density `dpi`. It does not change when a bar comes out: windows never move
    /// for that.
    pub const fn edge(self, dpi: u32) -> Edge {
        let v = match self.hiding {
            Hiding::Never => self.size.thickness(self.side, self.column),
            Hiding::Always if matches!(self.side, Side::Top) => LINE,
            Hiding::Always => GRIP + LINE,
        };
        Edge { side: self.side, thick: scale(v, dpi) }
    }
    /// The bar once it is out.
    pub const fn out(self, dpi: u32) -> Edge {
        let size = if self.side.vertical() { self.shown(true) } else { self.size };
        Edge { side: self.side, thick: scale(size.thickness(self.side, self.column), dpi) }
    }
    /// What it shows: a column of icons gets its titles once it is out.
    pub const fn shown(self, out: bool) -> BarSize {
        if out && self.side.vertical() && matches!(self.size, BarSize::Icons) { BarSize::Normal } else { self.size }
    }
}

/// Room of a bar along one side of a frame, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub side: Side,
    pub thick: i32,
}

impl Edge {
    /// Frame left to the windows in `cell` once the bar has its room.
    pub const fn inner(self, cell: Rect) -> Rect {
        let n = self.thick;
        match self.side {
            Side::Top => Rect { t: cell.t + n, ..cell },
            Side::Bottom => Rect { b: cell.b - n, ..cell },
            Side::Left => Rect { l: cell.l + n, ..cell },
            Side::Right => Rect { r: cell.r - n, ..cell },
        }
    }
    /// The frame and its bar.
    pub const fn outer(self, frame: Rect) -> Rect {
        Self { thick: -self.thick, ..self }.inner(frame)
    }
    /// The bar alone, `under` pixels of it slipped under the windows.
    pub const fn beside(self, frame: Rect, under: i32) -> Rect {
        let n = self.thick;
        match self.side {
            Side::Top => Rect { t: frame.t - n, b: frame.t + under, ..frame },
            Side::Bottom => Rect { t: frame.b - under, b: frame.b + n, ..frame },
            Side::Left => Rect { l: frame.l - n, r: frame.l + under, ..frame },
            Side::Right => Rect { l: frame.r - under, r: frame.r + n, ..frame },
        }
    }
    /// The bar inside the frame, over the windows.
    pub const fn inside(self, frame: Rect) -> Rect {
        Self { thick: 0, ..self }.beside(frame, self.thick)
    }
    /// Pushes the side of the frame back if there is no room left for the bar in the work area.
    pub fn fit(self, frame: Rect, work: Rect) -> Rect {
        let n = self.thick;
        let least = if self.side.vertical() { n } else { n * 2 };
        match self.side {
            Side::Top => {
                let t = frame.t.max(work.t + n);
                Rect { t, b: frame.b.max(t + least), ..frame }
            }
            Side::Bottom => {
                let b = frame.b.min(work.b - n);
                Rect { t: frame.t.min(b - least), b, ..frame }
            }
            Side::Left => {
                let l = frame.l.max(work.l + n);
                Rect { l, r: frame.r.max(l + least), ..frame }
            }
            Side::Right => {
                let r = frame.r.min(work.r - n);
                Rect { l: frame.l.min(r - least), r, ..frame }
            }
        }
    }
    /// Brings the frame back, whole, if its bar would leave the work area.
    pub fn slide(self, frame: Rect, work: Rect) -> Rect {
        let all = self.outer(frame);
        let (x, y) = match self.side {
            Side::Top | Side::Bottom => (0, (work.b - all.b).min(0).max(work.t - all.t)),
            Side::Left | Side::Right => ((work.r - all.r).min(0).max(work.l - all.l), 0),
        };
        if self.side == Side::Top { frame } else { frame.offset(x, y) }
    }
    /// Frame of the windows once `to` replaces this bar: together, the windows and their bar stay where they are. Too
    /// small for that, the windows keep their frame, and the bar goes around it.
    pub fn replaced_by(self, to: Self, frame: Rect, work: Rect) -> Rect {
        const LEAST: (i32, i32) = (320, 200);
        let r = to.inner(self.outer(frame));
        let enough = |now: i32, before: i32, least: i32| now >= least.min(before);
        let fits = enough(r.w(), frame.w(), LEAST.0) && enough(r.h(), frame.h(), LEAST.1);
        to.fit(if fits { r } else { frame }, work)
    }
    /// Frame of size `own` whose bar hangs from the pointer, now at `at`, by the part that was `pressed` on the bar of
    /// `frame`.
    pub fn hang(self, frame: Rect, pressed: (i32, i32), own: (i32, i32), at: (i32, i32), work: Rect) -> Rect {
        let part = |v: i32, len: i32, own: i32| {
            let part = i64::from(v) * i64::from(own) / i64::from(len.max(1));
            (part as i32).clamp(0, (own - 1).max(0))
        };
        let (x, y) = (part(pressed.0 - frame.l, frame.w(), own.0), part(pressed.1 - frame.t, frame.h(), own.1));
        let half = self.thick / 2;
        let grip = match self.side {
            Side::Top => (x, -half),
            Side::Bottom => (x, own.1 + half),
            Side::Left => (-half, y),
            Side::Right => (own.0 + half, y),
        };
        let (l, t) = (at.0 - grip.0, at.1 - grip.1);
        bring_into(Rect::new(l, t, l + own.0, t + own.1), self.inner(work))
    }
    /// Corner of `frame` where the tabs of its bar begin.
    pub const fn corner(self, frame: Rect, rtl: bool) -> (i32, i32) {
        let right = matches!(self.side, Side::Right) || rtl && !matches!(self.side, Side::Left);
        let x = if right { frame.r } else { frame.l };
        (x, if matches!(self.side, Side::Bottom) { frame.b } else { frame.t })
    }
    /// Frame of this size that has this corner there.
    pub const fn from_corner(self, (x, y): (i32, i32), (w, h): (i32, i32), rtl: bool) -> Rect {
        let (dx, dy) = self.corner(Rect { l: 0, t: 0, r: w, b: h }, rtl);
        Rect { l: x - dx, t: y - dy, r: x - dx + w, b: y - dy + h }
    }
    /// Place of this side of `r`.
    pub const fn of(self, r: Rect) -> i32 {
        match self.side {
            Side::Top => r.t,
            Side::Bottom => r.b,
            Side::Left => r.l,
            Side::Right => r.r,
        }
    }
}

/// Width left to the button of the group. A short bar has none: a right click does the same.
fn menu_room(bar: Rect, dpi: u32) -> i32 {
    if bar.w() >= scale(360, dpi) { scale(36, dpi) } else { 0 }
}

/// Narrowest tab: its icon and some air.
const TAB_MIN: i32 = 44;
/// Below this width for all, the active tab keeps this one, so that its title stays readable.
const TAB_ACTIVE: i32 = 120;
/// Pinned tab in a row.
const TAB_PINNED: i32 = 40;
/// Head of a stack in a row, in a bar that has room and in one that has not.
const HEAD: (i32, i32) = (160, 84);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caption {
    Minimize,
    Maximize,
    Close,
}

/// Places of everything in a bar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BarLayout {
    /// Original row for mapping pointer pixels back to logical tab order.
    reflected: Option<Rect>,
    pub vertical: bool,
    /// Name of the group.
    pub name: Option<Rect>,
    /// Number of tabs, or heads of stacks, scrolled away before the first ordinary one shown. The pinned ones stay, if there
    /// is room.
    pub first: usize,
    /// Tabs shown, with their index.
    pub tabs: Vec<(usize, Rect)>,
    /// Heads of the stacks shown, with their place among the stacks.
    pub heads: Vec<(usize, Rect)>,
    /// Number of tabs and heads that have no room, on either side.
    pub rest: usize,
    /// Number of tabs that do not scroll.
    pub fixed: usize,
    /// Button that lists all the tabs, if some are not shown.
    pub more: Option<Rect>,
    pub plus: Rect,
    /// Button of the main actions of the group, if there is room.
    pub menu: Option<Rect>,
    pub caption: Vec<(Caption, Rect)>,
}

impl BarLayout {
    fn reflect(&mut self, bar: Rect) {
        let place = |r| Direction::Rtl.place(bar, r);
        self.reflected = Some(bar);
        self.name = self.name.map(place);
        self.more = self.more.map(place);
        self.plus = place(self.plus);
        self.menu = self.menu.map(place);
        for (_, r) in self.tabs.iter_mut().chain(&mut self.heads) {
            *r = place(*r);
        }
    }

    /// Place of tab `i`, if it is shown.
    pub fn tab(&self, i: usize) -> Option<Rect> {
        self.tabs.iter().find(|t| t.0 == i).map(|t| t.1)
    }
    pub fn tab_at(&self, x: i32, y: i32) -> Option<usize> {
        self.tabs.iter().find(|t| t.1.contains(x, y)).map(|t| t.0)
    }
    pub fn head_at(&self, x: i32, y: i32) -> Option<usize> {
        self.heads.iter().find(|t| t.1.contains(x, y)).map(|t| t.0)
    }
    /// Number of tabs and heads on screen among those that scroll.
    pub fn scrolled(&self) -> usize {
        self.tabs.len() + self.heads.len() - self.fixed
    }
    /// From the head of a stack to the last of its tabs shown. `range`: its tabs.
    pub fn span(&self, k: usize, range: &Range<usize>) -> Option<Rect> {
        let head = self.heads.iter().filter(|h| h.0 == k).map(|h| h.1);
        let all = head.chain(self.tabs.iter().filter(|t| range.contains(&t.0)).map(|t| t.1));
        all.reduce(|a, b| Rect::new(a.l.min(b.l), a.t.min(b.t), a.r.max(b.r), a.b.max(b.b)))
    }
    fn before(&self, r: Rect, (x, y): (i32, i32)) -> bool {
        if self.vertical {
            return (r.t + r.b) / 2 < y;
        }
        let (r, x) = match self.reflected {
            // Right edges are exclusive, so a pixel maps one short of the reflected edge.
            Some(bar) => (Direction::Rtl.place(bar, r), bar.l + (bar.r - 1 - x)),
            None => (r, x),
        };
        (r.l + r.r) / 2 < x
    }
    /// How far a point is in `r` along the bar, in the direction of reading, in hundredths.
    fn part(&self, r: Rect, (x, y): (i32, i32)) -> i32 {
        let (done, all) = if self.vertical {
            (y - r.t, r.h())
        } else if self.reflected.is_some() {
            (r.r - 1 - x, r.w())
        } else {
            (x - r.l, r.w())
        };
        done * 100 / all.max(1)
    }
    /// Index where a tab dropped at a point would go, from 0 to the number of tabs, and the stack it would join. `stacks`:
    /// the tabs of each, and whether it is folded. `held`: tabs being dragged, which count for nothing.
    pub fn spot_at(&self, at: (i32, i32), stacks: &[(Range<usize>, bool)], held: &[usize]) -> (usize, Option<usize>) {
        let free = |r: &Range<usize>| r.clone().filter(|i| !held.contains(i));
        // Tabs and heads in the order of the bar: where a drop before it goes, its stack, whether it is a head, its place.
        let stack_of = |i: usize| stacks.iter().position(|s| s.0.contains(&i));
        let tabs = self.tabs.iter().filter(|t| !held.contains(&t.0)).map(|&(i, r)| (i, stack_of(i), false, r));
        let heads = self.heads.iter().filter_map(|&(k, r)| Some((stacks.get(k)?.0.start, Some(k), true, r)));
        // A head whose tabs are all being dragged goes with them.
        let mut all: Vec<_> =
            tabs.chain(heads.filter(|h| free(&stacks[h.1.unwrap_or(0)].0).next().is_some())).collect();
        all.sort_by_key(|o| (o.0, !o.2));
        if let Some(&(start, Some(k), _, r)) = all.iter().find(|o| o.2 && o.3.contains(at.0, at.1)) {
            let (range, folded) = &stacks[k];
            return match self.part(r, at) {
                0..=24 => (start, None),
                _ if *folded => (range.end, Some(k)),
                _ => (free(range).next().unwrap_or(start), Some(k)),
            };
        }
        let next = all.iter().position(|o| !self.before(o.3, at));
        let previous = all[..next.unwrap_or(all.len())].last();
        let gap = match (next, previous) {
            (Some(n), _) => all[n].0,
            (None, Some((_, Some(k), true, _))) => stacks[*k].0.end,
            (None, p) => p.map_or(0, |p| p.0 + 1),
        };
        let into = match (next.map(|n| all[n]), previous) {
            // Before a tab of a stack, whose head is thus behind.
            (Some((_, k @ Some(_), false, _)), _) => k,
            // At the end of a stack, its last tab is still aimed at.
            (_, Some(&(_, k @ Some(_), false, r))) if r.contains(at.0, at.1) && self.part(r, at) <= 75 => k,
            _ => None,
        };
        // After the last tab shown of a folded stack come those it hides.
        let gap = into.filter(|&k| stacks[k].1).map_or(gap, |k| stacks[k].0.end);
        (gap, into)
    }
    /// Number of tabs, apart from those of `held`, that stay before a pointer dragging `held`, and where they go. Over
    /// themselves, they stay in the stack they are in.
    pub fn slot_for(
        &self,
        at: (i32, i32),
        stacks: &[(Range<usize>, bool)],
        held: &[usize],
    ) -> (usize, Goes, Option<usize>) {
        let (gap, into) = self.spot_at(at, stacks, held);
        let before = (0..gap).filter(|i| !held.contains(i)).count();
        let head = self.head_at(at.0, at.1).and_then(|k| stacks.get(k));
        let own = self.tab_at(at.0, at.1).is_some_and(|i| held.contains(&i))
            || head.is_some_and(|s| s.0.clone().all(|i| held.contains(&i)));
        (before, if own { Goes::Same } else { Goes::Out }, into.filter(|_| !own))
    }
    /// Place of the mark of gap `i`, along the bar.
    pub fn gap(&self, i: usize) -> i32 {
        let ends = |r: Rect| {
            if self.vertical {
                (r.t, r.b)
            } else if self.reflected.is_some() {
                (r.r, r.l)
            } else {
                (r.l, r.r)
            }
        };
        let start = self.tab(i).map(|r| ends(r).0);
        // After the last one shown: a stack may hide those that follow.
        let before = self.tabs.iter().rfind(|t| t.0 < i).map(|t| ends(t.1).1);
        start.or(before).or_else(|| self.tabs.last().map(|t| ends(t.1).1)).unwrap_or_default()
    }
}

/// What a bar has to show.
#[derive(Debug, Clone, Copy)]
pub struct Contents<'a> {
    pub count: usize,
    /// Number of pinned tabs, which are the first ones.
    pub pinned: usize,
    pub active: usize,
    /// Number of tabs scrolled away.
    pub first: usize,
    /// Width of the name of the group.
    pub name: Option<i32>,
    pub vertical: bool,
    pub size: BarSize,
    /// What follows the pinned tabs, if there are stacks. Empty: every tab.
    pub pieces: &'a [Piece],
    /// Width that the head of each stack asks for.
    pub heads: &'a [i32],
}

impl Contents<'_> {
    /// Lays a bar out in `bar`.
    pub fn layout(self, bar: Rect, dpi: u32) -> BarLayout {
        self.layout_for(bar, dpi, Direction::Ltr)
    }

    pub(crate) fn layout_for(self, bar: Rect, dpi: u32, direction: Direction) -> BarLayout {
        if self.vertical {
            return self.column(bar, dpi);
        }
        let mut layout = self.row(bar, dpi);
        if direction == Direction::Rtl {
            layout.reflect(bar);
        }
        layout
    }

    /// Reserve the caption before allocating tab widths. A narrow icon column stacks the buttons.
    pub fn group_layout(self, bar: Rect, dpi: u32, close: bool) -> BarLayout {
        self.group_layout_for(bar, dpi, close, Direction::Ltr)
    }
    pub fn group_layout_for(mut self, bar: Rect, dpi: u32, close: bool, dir: Direction) -> BarLayout {
        let s = |v| scale(v, dpi);
        let count = if close { 3 } else { 2 };
        let stack = self.vertical && bar.w() < count * s(30);
        let mut body = bar;
        let mut caption = Vec::new();
        // Keep the name editable and leave a full icon and the overflow button beside it.
        let name_room = self.name.unwrap_or(0).min(s(52));
        let minimum = s(188);
        let width = if self.vertical {
            (bar.w() / count).min(s(42))
        } else {
            ((bar.w() - minimum - name_room) / count).min(s(46))
        };
        let height = if self.vertical { s(30) } else { bar.h() };
        if self.vertical {
            body.t += if stack { count * height } else { height };
            if bar.b - body.t < s(152) {
                return self.layout_for(bar, dpi, dir);
            }
        } else {
            if width < s(24) {
                return self.layout_for(bar, dpi, dir);
            }
            body.r -= count * width;
            body = dir.place(bar, body);
            self.name = self.name.map(|w| w.min(body.w() - minimum));
        }
        for (i, key) in
            [Caption::Minimize, Caption::Maximize, Caption::Close].into_iter().take(count as usize).enumerate()
        {
            let i = i as i32;
            let r = if stack {
                let t = bar.t + (count - 1 - i) * height;
                Rect { t, b: t + height, ..bar }
            } else {
                let l = bar.r - (count - i) * width;
                Rect::new(l, bar.t, l + width, bar.t + height)
            };
            caption.push((key, dir.place(bar, r)));
        }
        let mut layout = self.layout_for(body, dpi, dir);
        layout.caption = caption;
        layout
    }

    fn row(self, bar: Rect, dpi: u32) -> BarLayout {
        let s = |v| scale(v, dpi);
        let start = bar.l + s(6);
        let name = self.name.map(|w| Rect::new(start, bar.t, start + w, bar.b));
        let left = name.map_or(bar.l, |n| n.r);
        // The "+" button, then a handle always free to move the group.
        let menu = menu_room(bar, dpi);
        let end = bar.r - s(6) - s(40) - menu - s(48);
        // The pinned tabs stay in place while the others scroll, unless they would leave them no room.
        let taken = self.pinned as i32 * s(TAB_PINNED);
        let least = if self.count > self.pinned { s(TAB_ACTIVE) + s(36) } else { 0 };
        let fixed = if end - left - s(6) - taken >= least { self.pinned } else { 0 };
        let at = |i: usize| left + s(6) + i as i32 * s(TAB_PINNED);
        let mut tabs: Vec<(usize, Rect)> = (0..fixed).map(|i| (i, Rect::new(at(i), bar.t, at(i + 1), bar.b))).collect();
        let left = left + fixed as i32 * s(TAB_PINNED);
        let (count, active) = (self.count - fixed, self.active.checked_sub(fixed));
        let from = left + s(6);
        let free = (end - from).max(s(TAB_MIN));
        if !self.pieces.is_empty() {
            let mut pieces: Vec<Piece> = (fixed..self.pinned).map(Piece::Tab).collect();
            pieces.extend(self.pieces);
            let (first, widths, more) = self.stacked(&pieces, free, dpi);
            let (mut x, mut heads) = (from, Vec::new());
            for (piece, w) in pieces[first..].iter().zip(&widths) {
                let r = Rect::new(x, bar.t, x + w, bar.b);
                match *piece {
                    Piece::Tab(i) => tabs.push((i, r)),
                    Piece::Head(k) => heads.push((k, r)),
                }
                x += w;
            }
            let more = more.then(|| Rect::new(x, bar.t, x + s(36), bar.b));
            let after = more.map_or(x, |m| m.r);
            return BarLayout {
                name,
                first,
                tabs,
                heads,
                rest: pieces.len() - widths.len(),
                fixed,
                more,
                plus: Rect::new(after, bar.t, after + s(40), bar.b),
                menu: (menu > 0).then(|| Rect::new(after + s(40), bar.t, after + s(40) + menu, bar.b)),
                ..BarLayout::default()
            };
        }
        let n = count.max(1) as i32;
        let place = |widths: &[i32]| -> Vec<Rect> {
            let mut x = from;
            let next = |w: &i32| {
                x += w;
                Rect::new(x - w, bar.t, x, bar.b)
            };
            widths.iter().map(next).collect()
        };
        let even = || {
            let free = end - left - s(6);
            let width = (free / n).clamp(s(TAB_MIN), s(240));
            place(&vec![width; count])
        };
        let icons = self.size == BarSize::Icons;
        let (first, rest, more) = if icons && n * s(TAB_MIN) <= free {
            (0, place(&vec![s(TAB_MIN); count]), false)
        } else if !icons && free / n >= s(TAB_ACTIVE) {
            (0, even(), false)
        } else if !icons && (n - 1) * s(TAB_MIN) + s(TAB_ACTIVE) <= free {
            // Room for all: the active one keeps a readable width, the others share the rest.
            let other = if n > 1 { ((free - s(TAB_ACTIVE)) / (n - 1)).min(s(TAB_ACTIVE)) } else { 0 };
            let widths: Vec<i32> = (0..count).map(|i| if Some(i) == active { s(TAB_ACTIVE) } else { other }).collect();
            (0, place(&widths), false)
        } else if count <= 1 || n * s(TAB_MIN) <= free {
            (0, even(), false)
        } else {
            let room = free - s(36);
            let widest = if icons { s(TAB_MIN) } else { s(TAB_ACTIVE) };
            let shown = (((room - widest) / s(TAB_MIN) + 1).max(1) as usize).min(count);
            let first = self.first.min(count - shown);
            let seen = !icons && active.is_some_and(|a| (first..first + shown).contains(&a)) && shown > 1;
            let other = if seen || icons { s(TAB_MIN).min(room.max(1)) } else { (room / shown as i32).max(1) };
            let wide = room - s(TAB_MIN) * (shown as i32 - 1);
            let widths: Vec<i32> =
                (first..first + shown).map(|i| if seen && Some(i) == active { wide } else { other }).collect();
            (first, place(&widths), true)
        };
        tabs.extend(rest.into_iter().enumerate().map(|(i, r)| (fixed + first + i, r)));
        let after = tabs.last().map_or(from, |t| t.1.r);
        let more = more.then(|| Rect::new(after, bar.t, after + s(36), bar.b));
        let after = more.map_or(after, |m| m.r);
        BarLayout {
            caption: Vec::new(),
            reflected: None,
            vertical: false,
            name,
            first,
            rest: self.count - tabs.len(),
            tabs,
            heads: Vec::new(),
            fixed,
            more,
            plus: Rect::new(after, bar.t, after + s(40), bar.b),
            menu: (menu > 0).then(|| Rect::new(after + s(40), bar.t, after + s(40) + menu, bar.b)),
        }
    }

    /// Widths of the tabs and of the heads shown in `free` pixels: how many are scrolled away, those that follow, and whether
    /// some have no room. Same rules as without any stack: even tabs, then the active one wider, then as many as fit.
    fn stacked(self, pieces: &[Piece], free: i32, dpi: u32) -> (usize, Vec<i32>, bool) {
        let s = |v| scale(v, dpi);
        let icons = self.size == BarSize::Icons;
        let head = |k: usize, most: i32| self.heads.get(k).map_or(s(TAB_MIN), |w| (*w).clamp(s(TAB_MIN), s(most)));
        let n = pieces.iter().filter(|p| matches!(p, Piece::Tab(_))).count() as i32;
        let heads = |most| pieces.iter().map(|p| if let Piece::Head(k) = p { head(*k, most) } else { 0 }).sum::<i32>();
        let sized = |most: i32, active: i32, other: i32| -> Vec<i32> {
            let width = |p: &Piece| match *p {
                Piece::Head(k) => head(k, most),
                Piece::Tab(i) => {
                    if i == self.active {
                        active
                    } else {
                        other
                    }
                }
            };
            pieces.iter().map(width).collect()
        };
        for most in [HEAD.0, HEAD.1] {
            let left = free - heads(most);
            if icons && n * s(TAB_MIN) <= left {
                return (0, sized(most, s(TAB_MIN), s(TAB_MIN)), false);
            }
            if !icons && left >= n * s(TAB_ACTIVE) {
                let even = (left / n.max(1)).min(s(240));
                return (0, sized(most, even, even), false);
            }
            if !icons && most == HEAD.1 && (n - 1) * s(TAB_MIN) + s(TAB_ACTIVE) <= left {
                let other = if n > 1 { ((left - s(TAB_ACTIVE)) / (n - 1)).min(s(TAB_ACTIVE)) } else { 0 };
                return (0, sized(most, s(TAB_ACTIVE), other), false);
            }
        }
        let room = (free - s(36)).max(1);
        let active = if icons { s(TAB_MIN) } else { s(TAB_ACTIVE) };
        let all = sized(HEAD.1, active, s(TAB_MIN));
        let fit = |from: usize| {
            let mut used = 0;
            let fits = |w: &&i32| {
                used += **w;
                used <= room
            };
            all[from..].iter().take_while(fits).count().max(1)
        };
        // As far as it scrolls: the last one is shown, and nothing empty after it.
        let last = (0..all.len()).find(|&f| f + fit(f) >= all.len()).unwrap_or(0);
        let first = self.first.min(last);
        let mut widths = all[first..first + fit(first)].to_vec();
        if let [one] = &mut widths[..] {
            *one = (*one).min(room);
        }
        (first, widths, true)
    }

    fn column(self, bar: Rect, dpi: u32) -> BarLayout {
        let s = |v| scale(v, dpi);
        let (start, row) = (bar.t + s(6), s(self.size.row()));
        let line = |t: i32, h: i32| Rect::new(bar.l, t, bar.r, t + h);
        let name = self.name.map(|_| line(start, s(30)));
        let from = name.map_or(start, |n| n.b);
        // The "+" button, then a handle always free to move the group.
        let free = bar.b - s(6) - s(36) - s(36) - from;
        let room = (free / row).max(1) as usize;
        let count = if self.pieces.is_empty() { self.count } else { self.pinned + self.pieces.len() };
        let (first, fixed, shown) = if count <= room {
            (0, self.pinned, count)
        } else {
            // One line for the button that lists them all.
            let room = ((free - s(28)) / row).max(1) as usize;
            // At least two lines scroll.
            let fixed = if self.pinned + 2 <= room { self.pinned } else { 0 };
            let shown = room.min(count);
            (self.first.min(count - shown), fixed, shown)
        };
        let index = |k: usize| if k < fixed { k } else { k + first };
        let (mut tabs, mut heads) = (Vec::new(), Vec::new());
        for k in 0..shown {
            let (i, r) = (index(k), line(from + k as i32 * row, row));
            match i.checked_sub(self.pinned).and_then(|p| self.pieces.get(p)) {
                Some(Piece::Head(k)) => heads.push((*k, r)),
                Some(Piece::Tab(i)) => tabs.push((*i, r)),
                None => tabs.push((i, r)),
            }
        }
        let after = from + shown as i32 * row;
        let more = (shown < count).then(|| line(after, s(28)));
        let after = more.map_or(after, |m| m.b);
        // Two buttons on one line, except in a column of icons.
        let (last, middle, split) = (line(after, s(36)), (bar.l + bar.r) / 2, bar.w() >= s(88));
        BarLayout {
            caption: Vec::new(),
            reflected: None,
            vertical: true,
            name,
            first,
            tabs,
            heads,
            rest: count - shown,
            fixed,
            more,
            plus: if split { Rect { r: middle, ..last } } else { last },
            menu: split.then_some(Rect { l: middle, ..last }),
        }
    }
}

/// Number of tabs to scroll away so that ordinary tab `active` is among the `shown` ones, moving as little as possible.
pub fn reveal(first: usize, shown: usize, active: usize) -> usize {
    first.clamp((active + 1).saturating_sub(shown), active)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDES: [Side; 4] = [Side::Top, Side::Bottom, Side::Left, Side::Right];

    fn plain(count: usize, active: usize, first: usize, name: Option<i32>) -> Contents<'static> {
        Contents {
            count,
            pinned: 0,
            active,
            first,
            name,
            vertical: false,
            size: BarSize::Normal,
            pieces: &[],
            heads: &[],
        }
    }
    #[test]
    fn caption_keeps_tabs_and_buttons_separate() {
        for dpi in [96, 120, 144, 192] {
            let s = |v| scale(v, dpi);
            for close in [true, false] {
                for dir in [Direction::Ltr, Direction::Rtl] {
                    for (w, h, vertical) in [(320, 36, false), (960, 36, false), (44, 500, true), (180, 600, true)] {
                        let c = Contents { vertical, pinned: 2, ..plain(10, 4, 0, Some(s(78))) };
                        let b = Rect::new(0, 0, s(w), s(h));
                        let l = c.group_layout_for(b, dpi, close, dir);
                        assert!(l.name.is_some());
                        assert_eq!(l.caption.len(), if close { 3 } else { 2 });
                        assert_eq!(l.caption.iter().any(|(key, _)| *key == Caption::Close), close);
                        for (i, &(_, r)) in l.caption.iter().enumerate() {
                            assert!(b.covers(r));
                            for p in l
                                .tabs
                                .iter()
                                .map(|t| t.1)
                                .chain(l.name)
                                .chain(l.more)
                                .chain([l.plus])
                                .chain(l.menu)
                                .chain(l.caption[..i].iter().map(|a| a.1))
                            {
                                assert!(p.r <= r.l || p.l >= r.r || p.b <= r.t || p.t >= r.b);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn physical_tab_commands_follow_the_visible_order_only_in_rows() {
        for side in SIDES {
            assert_eq!(side.visual_pair(Direction::Ltr, "before", "after"), ("before", "after"));
            let expected = if side.vertical() { ("before", "after") } else { ("after", "before") };
            assert_eq!(side.visual_pair(Direction::Rtl, "before", "after"), expected);
        }
    }

    #[test]
    fn reflected_rows_keep_hits_and_drop_slots_in_logical_order() {
        for dpi in [96, 120, 144, 192] {
            for width in [371, 812, 1471] {
                let bar = Rect::new(-83, 4, width - 83, 64);
                let content = Contents { pinned: 2, ..plain(24, 7, 3, Some(56)) };
                let a = content.layout(bar, dpi);
                let b = content.layout_for(bar, dpi, Direction::Rtl);
                let flip = |r| Direction::Rtl.place(bar, r);
                assert_eq!((b.name, b.more, b.plus), (a.name.map(flip), a.more.map(flip), flip(a.plus)));
                assert_eq!((b.menu, b.menu.is_some()), (a.menu.map(flip), width >= scale(360, dpi)));
                assert_eq!((a.first, a.fixed), (b.first, b.fixed));
                for &(i, r) in &a.tabs {
                    assert_eq!(b.tab(i), Some(flip(r)));
                    assert_eq!(flip(flip(r)), r);
                }
                for i in 0..=content.count {
                    assert_eq!(a.gap(i) + b.gap(i), bar.l + bar.r);
                }
                for x in bar.l..bar.r {
                    let y = bar.l + bar.r - 1 - x;
                    assert_eq!(a.tab_at(x, 12), b.tab_at(y, 12));
                    assert_eq!(a.spot_at((x, 12), &[], &[]).0, b.spot_at((y, 12), &[], &[]).0);
                    assert_eq!(a.slot_for((x, 12), &[], &[1, 6]).0, b.slot_for((y, 12), &[], &[1, 6]).0);
                }
                let column = Contents { vertical: true, ..content };
                assert_eq!(column.layout(bar, dpi), column.layout_for(bar, dpi, Direction::Rtl));
            }
        }
    }

    fn rects(l: &BarLayout) -> Vec<Rect> {
        l.tabs.iter().map(|t| t.1).collect()
    }

    #[test]
    fn changing_the_side_of_a_bar_keeps_the_whole_in_place() {
        let work = Rect::new(0, 0, 1920, 1040);
        let edge = |side| Edge { side, thick: if side == Side::Top || side == Side::Bottom { 36 } else { 200 } };
        let frame = Rect::new(400, 300, 1200, 800);
        for a in SIDES {
            for b in SIDES {
                let r = edge(a).replaced_by(edge(b), frame, work);
                assert_eq!(edge(b).outer(r), edge(a).outer(frame), "{a:?} to {b:?}");
                assert_eq!(edge(b).replaced_by(edge(a), r, work), frame);
                let full = edge(a).inner(work);
                assert_eq!(edge(a).replaced_by(edge(b), full, work), edge(b).inner(work), "maximized");
            }
        }
        let small = Rect::new(500, 300, 800, 480);
        let r = edge(Side::Top).replaced_by(edge(Side::Left), small, work);
        assert_eq!(r, small, "no room inside: the bar goes outside");
    }

    #[test]
    fn a_group_pulled_away_hangs_by_the_same_part_of_its_bar() {
        let work = Rect::new(0, 0, 1920, 1040);
        for side in SIDES {
            let edge = Edge { side, thick: 40 };
            let full = edge.inner(work);
            let bar = edge.beside(full, 0);
            let pressed = ((bar.l + bar.r) / 2, (bar.t + bar.b) / 2);
            let r = edge.hang(full, pressed, (800, 400), (900, 500), work);
            assert_eq!((r.w(), r.h()), (800, 400));
            assert!(edge.beside(r, 0).contains(900, 500), "{side:?}: {r:?}");
            assert!(work.covers(edge.outer(edge.hang(full, pressed, (800, 500), (0, 0), work))), "{side:?}");
        }
    }

    #[test]
    fn a_frame_that_grew_comes_back_with_its_bar() {
        let work = Rect::new(0, 0, 1000, 700);
        let edge = |side| Edge { side, thick: 40 };
        let grown = Rect::new(500, 300, 990, 690);
        assert_eq!(edge(Side::Right).slide(grown, work), Rect::new(470, 300, 960, 690));
        assert_eq!(edge(Side::Bottom).slide(grown, work), Rect::new(500, 270, 990, 660));
        assert_eq!(edge(Side::Top).slide(grown, work), grown);
    }

    #[test]
    fn every_tab_can_be_reached_whatever_their_number_and_the_room() {
        for dpi in [96, 120, 144, 192] {
            for length in [200, 420, 800, 1920, 3440] {
                for (vertical, size) in [
                    (false, BarSize::Normal),
                    (false, BarSize::Icons),
                    (true, BarSize::Normal),
                    (true, BarSize::Compact),
                    (true, BarSize::Icons),
                ] {
                    let bar = if vertical { Rect::new(0, 0, 200, length) } else { Rect::new(0, 0, length, 36) };
                    for count in (1..=12).chain([25, 50, 60]) {
                        for (name, pinned) in
                            [(None, 0), (Some(90), 0), (None, 1), (Some(90), count / 3), (None, count)]
                        {
                            let mut seen = vec![false; count];
                            for first in 0..count {
                                let c = Contents { pinned, vertical, size, ..plain(count, count / 2, first, name) };
                                let l = c.layout(bar, dpi);
                                let what = format!("{c:?} in {length} at {dpi} dpi");
                                assert_eq!(l.more.is_some(), l.tabs.len() < count, "{what}");
                                let along = |r: Rect| if vertical { (r.t, r.b) } else { (r.l, r.r) };
                                let mut at = l.tabs.windows(2);
                                assert!(at.all(|p| p[0].0 < p[1].0 && along(p[0].1).1 == along(p[1].1).0), "{what}");
                                assert!(l.tabs.iter().all(|t| t.1.w() > 0 && t.1.h() > 0), "{what}");
                                l.tabs.iter().for_each(|t| seen[t.0] = true);
                                let (i, r) = l.tabs[0];
                                assert_eq!(l.tab_at(r.l, r.t), Some(i));
                            }
                            assert!(seen.iter().all(|&s| s), "{count} tabs, {pinned} pinned, in {length} at {dpi} dpi");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn few_tabs_share_the_room_left_by_the_buttons_and_the_handle() {
        let l = plain(3, 0, 0, None).layout(Rect::new(0, 0, 800, 36), 96);
        assert_eq!(rects(&l), [6, 227, 448].map(|x| Rect::new(x, 0, x + 221, 36)));
        assert_eq!((l.plus, l.menu), (Rect::new(669, 0, 709, 36), Some(Rect::new(709, 0, 745, 36))));
        // A short bar keeps its room for the tabs. A right click opens the same menu.
        assert_eq!(plain(3, 0, 0, None).layout(Rect::new(0, 0, 340, 36), 96).menu, None);
        let column = |w| Contents { vertical: true, ..plain(3, 0, 0, None) }.layout(Rect::new(0, 0, w, 600), 96);
        assert_eq!((column(44).menu, column(200).menu), (None, Some(Rect::new(100, 114, 200, 150))));
    }

    #[test]
    fn pinned_tabs_are_narrow_and_do_not_scroll() {
        let bar = Rect::new(0, 0, 700, 36);
        for first in 0..30 {
            let l = Contents { pinned: 3, ..plain(30, 20, first, None) }.layout(bar, 96);
            assert_eq!(
                (l.fixed, l.tab(0), l.tab(2)),
                (3, Some(Rect::new(6, 0, 46, 36)), Some(Rect::new(86, 0, 126, 36)))
            );
            assert!(l.tab(3 + l.first).is_some());
        }
        // Far too many of them: they scroll like the others.
        assert_eq!(Contents { pinned: 25, ..plain(30, 0, 0, None) }.layout(bar, 96).fixed, 0);
    }

    #[test]
    fn a_dropped_tab_goes_to_the_nearest_gap() {
        let l = plain(3, 0, 0, None).layout(Rect::new(0, 0, 1000, 36), 96);
        let r = rects(&l);
        let gap = |x| l.spot_at((x, 5), &[], &[]).0;
        assert_eq!([gap(r[0].l), gap(r[0].r - 1), gap(r[1].l + 1), gap(999)], [0, 1, 1, 3]);
        assert_eq!((l.gap(0), l.gap(1), l.gap(3)), (r[0].l, r[1].l, r[2].r));
        let l = Contents { vertical: true, ..plain(3, 0, 0, None) }.layout(Rect::new(0, 0, 200, 600), 96);
        assert_eq!(
            [l.spot_at((5, 0), &[], &[]).0, l.spot_at((5, 41), &[], &[]).0, l.spot_at((5, 599), &[], &[]).0],
            [0, 1, 3]
        );
        assert_eq!((l.gap(1), l.gap(3)), (42, 114));
    }

    #[test]
    fn a_tab_dragged_along_the_bar_settles_at_once() {
        // Many tabs: the dragged one, active, is wider than the others. The place chosen must not change when the
        // tabs are laid out again under a pointer that does not move.
        for (count, width) in [(3, 1000), (12, 800), (5, 420)] {
            let bar = Rect::new(0, 0, width, 36);
            for from in 0..count {
                for x in (0..width).step_by(7) {
                    let slot = |i: usize| plain(count, i, 0, None).layout(bar, 96).slot_for((x, 5), &[], &[i]).0;
                    let to = slot(from);
                    assert!(to < count, "{to} of {count}");
                    assert_eq!(slot(to), to, "{count} {from} {x}");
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
    fn a_window_at_the_edge_leaves_room_for_the_bar_and_keeps_the_other_side() {
        let work = Rect::new(-1428, -1180, 492, -148);
        let edge = |side| Edge { side, thick: 36 };
        assert_eq!(edge(Side::Top).fit(work, work), Rect { t: -1144, ..work });
        assert_eq!(edge(Side::Bottom).fit(work, work), Rect { b: -184, ..work });
        assert_eq!(edge(Side::Left).fit(work, work), Rect { l: -1392, ..work });
        assert_eq!(edge(Side::Right).fit(work, work), Rect { r: 456, ..work });
        let inside = Rect::new(-900, -900, -400, -500);
        for side in SIDES {
            let e = edge(side);
            assert_eq!(e.fit(work, work), e.inner(work), "maximized");
            assert_eq!(e.fit(inside, work), inside);
            assert_eq!(e.outer(e.inner(inside)), inside);
            let bar = e.beside(e.inner(inside), 0);
            assert!(inside.covers(bar) && bar.w().min(bar.h()) == 36, "{side:?}: {bar:?}");
            assert!(inside.covers(e.inside(inside)) && !e.inner(inside).covers(e.inside(inside)));
            // Too small for the bar and a window: it grows, on the side that has room.
            let least = e.fit(Rect::new(work.l, work.t, work.l + 10, work.t + 10), work);
            assert!(least.w() > 0 && least.h() > 0, "{side:?}: {least:?}");
        }
    }

    #[test]
    fn a_frame_of_another_size_keeps_the_corner_where_the_tabs_begin() {
        let r = Rect::new(100, 200, 900, 700);
        for (side, rtl, want) in [
            (Side::Top, false, Rect::new(100, 200, 400, 300)),
            (Side::Top, true, Rect::new(600, 200, 900, 300)),
            (Side::Bottom, false, Rect::new(100, 600, 400, 700)),
            (Side::Bottom, true, Rect::new(600, 600, 900, 700)),
            (Side::Left, true, Rect::new(100, 200, 400, 300)),
            (Side::Right, false, Rect::new(600, 200, 900, 300)),
        ] {
            let edge = Edge { side, thick: 36 };
            assert_eq!(edge.from_corner(edge.corner(r, rtl), (300, 100), rtl), want, "{side:?} {rtl}");
            assert_eq!(edge.from_corner(edge.corner(r, rtl), (r.w(), r.h()), rtl), r, "{side:?} {rtl}");
        }
    }
    #[test]
    fn a_bar_that_comes_out_never_changes_the_room_of_the_windows() {
        for side in SIDES {
            for size in [BarSize::Normal, BarSize::Compact, BarSize::Icons] {
                let hidden = Stance { side, size, hiding: Hiding::Always, column: 200 };
                // The invisible border of the windows would cover the line, except on top.
                let line = if side == Side::Top { LINE } else { GRIP + LINE };
                assert_eq!(hidden.edge(96).thick, line);
                assert!(hidden.out(96).thick > LINE);
                let shown = Stance { hiding: Hiding::Never, ..hidden };
                let grows = side.vertical() && size == BarSize::Icons;
                assert_eq!(shown.out(96).thick > shown.edge(96).thick, grows, "{side:?} {size:?}");
            }
        }
    }

    /// 1 pinned tab, a stack of 3 (1 to 3), a tab, a folded stack of 2 (5 and 6) and a tab.
    fn two_stacks() -> Vec<Piece> {
        use Piece::{Head, Tab};
        vec![Head(0), Tab(1), Tab(2), Tab(3), Tab(4), Head(1), Tab(7)]
    }
    const RANGES: [(Range<usize>, bool); 2] = [(1..4, false), (5..7, true)];

    #[test]
    fn tabs_and_heads_never_overlap_and_all_of_them_can_be_reached() {
        let pieces = two_stacks();
        for (vertical, size) in
            [(false, BarSize::Normal), (false, BarSize::Icons), (true, BarSize::Normal), (true, BarSize::Icons)]
        {
            for room in (180..1500).step_by(70) {
                let bar = if vertical { Rect::new(0, 0, 200, room) } else { Rect::new(0, 0, room, 36) };
                let c =
                    Contents { pinned: 1, vertical, size, pieces: &pieces, heads: &[90, 300], ..plain(8, 4, 0, None) };
                let mut seen = Vec::new();
                for first in 0..8 {
                    let l = Contents { first, ..c }.layout(bar, 96);
                    let mut all: Vec<Rect> =
                        l.tabs.iter().chain(&l.heads).map(|t| t.1).chain(l.more).chain([l.plus]).collect();
                    all.sort_by_key(|r| (r.t, r.l));
                    assert!(all.windows(2).all(|w| w[0].r <= w[1].l || w[0].b <= w[1].t), "{room} {first} {l:?}");
                    assert!(all.iter().all(|r| r.w() > 0 && r.h() > 0));
                    assert_eq!(l.tabs.len() + l.heads.len() + l.rest, 8, "{room} {first}");
                    assert_eq!(l.rest > 0, l.more.is_some());
                    seen.extend(l.tabs.iter().map(|t| t.0).chain(l.heads.iter().map(|h| h.0 + 100)));
                }
                seen.sort_unstable();
                seen.dedup();
                assert_eq!(seen, [0, 1, 2, 3, 4, 7, 100, 101], "{room} {vertical} {size:?}");
            }
        }
    }

    #[test]
    fn a_drop_goes_in_a_stack_over_it_and_out_of_it_beside() {
        let pieces = two_stacks();
        for dir in [Direction::Ltr, Direction::Rtl] {
            let c = Contents { pinned: 1, pieces: &pieces, heads: &[90, 90], ..plain(8, 4, 0, None) };
            let l = c.layout_for(Rect::new(0, 0, 1600, 36), 96, dir);
            // A point of a place, in hundredths of it in the direction of reading.
            let at = |r: Rect, part: i32| {
                let x = r.w() * part / 100;
                (if dir == Direction::Rtl { r.r - 1 - x } else { r.l + x }, 10)
            };
            let tab = |i: usize, part: i32| at(l.tab(i).expect("shown"), part);
            let head = |k: usize, part: i32| at(l.heads[k].1, part);
            let spot = |p| l.spot_at(p, &RANGES, &[]);
            assert_eq!(spot(head(0, 10)), (1, None), "before the stack");
            assert_eq!(spot(head(0, 60)), (1, Some(0)));
            assert_eq!(spot(tab(1, 20)), (1, Some(0)));
            assert_eq!(spot(tab(2, 80)), (3, Some(0)));
            assert_eq!(spot(tab(3, 60)), (4, Some(0)), "its end");
            assert_eq!(spot(tab(3, 90)), (4, None), "just after it");
            assert_eq!(spot(tab(4, 20)), (4, None));
            assert_eq!(spot(tab(4, 80)), (5, None));
            assert_eq!(spot(head(1, 60)), (7, Some(1)), "behind those it hides");
            assert_eq!(spot(tab(7, 20)), (7, None));
            assert_eq!(spot(tab(7, 90)), (8, None));
            // Dragging the tab 4, which has its own place until then.
            let slot = |p| l.slot_for(p, &RANGES, &[4]);
            assert_eq!(slot(tab(4, 30)), (4, Goes::Same, None));
            assert_eq!(slot(tab(3, 60)), (4, Goes::Out, Some(0)));
            assert_eq!(slot(tab(3, 20)), (3, Goes::Out, Some(0)));
            assert_eq!(slot(head(1, 10)), (4, Goes::Out, None));
            // The whole stack: over its own head, it stays where it is.
            assert_eq!(l.slot_for(head(0, 60), &RANGES, &[1, 2, 3]), (1, Goes::Same, None));
            assert_eq!(
                l.gap(7),
                if dir == Direction::Rtl { l.tab(7).expect("shown").r } else { l.tab(7).expect("shown").l }
            );
        }
    }
}
