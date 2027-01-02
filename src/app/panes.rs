//! Several tabs of a group visible at once: their places, the separators between them, and their common movement.
//!
//! The frame of the group stays the authority. [`Split`] says how the visible tabs share it, and [`Group::slot`] gives the
//! place of every window: its own for a visible tab, the one of the active tab for the others, which wait behind. Without
//! a layout every place is the whole frame, and nothing here runs.
//!
//! What moves together is moved by a [`Carrier`], in one step for the screen.

use super::*;
use crate::model::geom::Margins;
use crate::model::split::{Axis, Edge, MOST, Split, Spot};
use crate::model::text;
use crate::platform::carrier::{Carrier, Told};
use crate::platform::gfx::mix;
use windows_sys::Win32::UI::WindowsAndMessaging::{IDC_SIZENS, IDC_SIZEWE, SetCursor, WM_SETCURSOR};

/// Width of a separator, in logical pixels.
const GAP: i32 = 8;
/// A pane is never narrower nor lower than this, in logical pixels, whatever its application accepts.
const SMALLEST: i32 = 160;
/// Movement below which a press on a separator is a click, in pixels.
const SLACK: i32 = 2;
/// A tab in hand is offered a place near a side of a pane: at most this part of it, and at least so many logical pixels.
const NEAR: (i32, i32) = (5, 36);
/// This close to a side of the group, in logical pixels, the place offered is along the whole side and not in one pane.
const ALONG: i32 = 40;
/// It must stay there this long: a tab that only goes through is on its way out of the group.
const REST_MS: u32 = 300;
/// The windows carried together reached their last places.
pub(super) const CARRIED: u32 = WM_APP + 6;

/// Who decides of a common movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lead {
    /// The pointer, through the bar or a separator: everything is carried, the bar as well.
    Pointer,
    /// Windows moves this one, held by its own title bar or border: the others are carried after it.
    Pane(Win),
}

/// Common movement in progress.
#[derive(Debug)]
pub(super) struct Carry {
    pub gid: u32,
    pub by: Lead,
    carrier: Carrier,
    /// Invisible borders, read before the movement.
    edges: Vec<(Win, Margins)>,
}

impl Carry {
    pub fn arrived(&self) -> bool {
        self.carrier.arrived()
    }
}

/// A visible tab taken by its own title bar or border, when the user took it. Every step of the movement is computed from
/// there: nothing drifts, and an application that rounds its size is not taken for one that is resized.
#[derive(Debug)]
pub(super) struct Grip {
    win: Win,
    at: Rect,
    pub frame: Rect,
    split: Split<Win>,
}

/// Place in a group where a tab of this group is held, to be shown with the others.
#[derive(Debug)]
pub(super) struct Zone {
    spot: Spot<Win>,
    since: Instant,
}

impl Zone {
    pub fn is_offered(&self) -> bool {
        self.since.elapsed() >= Duration::from_millis(REST_MS.into())
    }
    fn note(&self) -> &'static str {
        match self.spot {
            Spot::Side(Edge::Left) => tr!("panes.drop.left"),
            Spot::Side(Edge::Right) => tr!("panes.drop.right"),
            Spot::Side(Edge::Top) => tr!("panes.drop.top"),
            Spot::Side(Edge::Bottom) => tr!("panes.drop.bottom"),
            Spot::Beside(_, Edge::Left) => tr!("panes.drop.left-of-pane"),
            Spot::Beside(_, Edge::Right) => tr!("panes.drop.right-of-pane"),
            Spot::Beside(_, Edge::Top) => tr!("panes.drop.above-pane"),
            Spot::Beside(_, Edge::Bottom) => tr!("panes.drop.below-pane"),
        }
    }
}

/// Everything the drawing of a separator depends on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Face {
    size: (i32, i32, u32),
    theme: Theme,
    axis: Axis,
    /// Under the pointer, or held.
    lit: bool,
    tint: Option<Tint>,
}

/// Separator on the screen, removed with its value.
#[derive(Debug)]
pub(super) struct Divider {
    pub win: Win,
    face: Option<Face>,
    place: Rect,
    lit: bool,
}

impl Drop for Divider {
    fn drop(&mut self) {
        // SAFETY: window created by `sync_dividers` on this thread, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
pub(super) unsafe extern "system" fn divider_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let win = Win::from_hwnd(h);
    match m {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_SETCURSOR => {
            let across = win.rect().is_some_and(|r| r.w() < r.h());
            // SAFETY: cursors of Windows, which are never freed.
            unsafe { SetCursor(LoadCursorW(ptr::null_mut(), if across { IDC_SIZEWE } else { IDC_SIZENS })) };
            return 1;
        }
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_RBUTTONUP => {
            dispatch(Event::Divider(m, win, win::message_cursor()));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

impl Group {
    pub(super) fn gap(&self) -> i32 {
        scale(GAP, self.monitor().dpi)
    }
    /// Tabs on the screen, the active one first.
    pub(super) fn shown(&self) -> Vec<Win> {
        let active = self.tabs.active();
        let others = self.split.iter().filter(|s| !s.is_expanded()).flat_map(Split::panes);
        std::iter::once(active).chain(others.filter(|&w| w != active)).collect()
    }
    pub(super) fn shows(&self, w: Win) -> bool {
        w == self.tabs.active() || self.split.as_ref().is_some_and(|s| !s.is_expanded() && s.holds(w))
    }
    /// Lowest of the visible tabs.
    pub(super) fn lowest(&self) -> Win {
        self.shown().last().copied().unwrap_or(self.tabs.active())
    }
    /// Place of a window of the group, visible or waiting behind, if the group was at `frame`.
    pub(super) fn slot_in(&self, w: Win, frame: Rect) -> Rect {
        let Some(s) = &self.split else { return frame };
        let gap = scale(GAP, Monitor::at_rect(frame).dpi);
        s.place_of(w, frame, gap).or_else(|| s.place_of(self.tabs.active(), frame, gap)).unwrap_or(frame)
    }
    pub(super) fn slot(&self, w: Win) -> Rect {
        self.slot_in(w, self.frame)
    }
    /// The bar and the separators, to be carried with the windows. Of another size, they need another drawing: `refresh`
    /// does both.
    fn own_places(&self) -> Vec<(Win, Rect)> {
        let bar = self.bar_place(self.frame);
        let drawn = self.canvas.as_ref().is_some_and(|c| (c.w, c.h) == (bar.w(), bar.h()));
        let seps = self.split.as_ref().map(|s| s.separators(self.frame, self.gap())).unwrap_or_default();
        let same = |(d, r): &(&Divider, Rect)| (d.place.w(), d.place.h()) == (r.w(), r.h());
        let seps = self.dividers.iter().zip(seps).filter(same).map(|(d, r)| (d.win, r));
        (self.bar_shown && drawn).then_some((self.bar, bar)).into_iter().chain(seps).collect()
    }
    /// Makes `w` active. A tab that was not visible takes the pane of the one that was active.
    pub(super) fn activate(&mut self, w: Win) -> bool {
        let before = self.tabs.active();
        let changed = self.tabs.activate(w);
        if changed {
            self.protect_activation();
        }
        if changed && let Some(s) = self.split.as_mut() {
            s.replace(before, w);
        }
        changed
    }
    /// The layout no longer holds windows that left, and the active tab has a pane. True if the layout changed.
    pub(super) fn mend(&mut self) -> bool {
        let Some(s) = self.split.as_mut() else { return false };
        let gone: Vec<Win> = s.panes().filter(|&w| self.tabs.position(w).is_none()).collect();
        if !gone.is_empty() {
            self.look.remember(s);
        }
        for &w in &gone {
            // Its neighbour is the one the eye goes to.
            let next = s.beside(w, false).filter(|n| self.tabs.position(*n).is_some());
            if !s.holds(self.tabs.active())
                && let Some(n) = next
            {
                self.tabs.activate(n);
            }
            if !s.remove(w) {
                self.split = None;
                return true;
            }
        }
        let (active, first) = (self.tabs.active(), s.panes().next());
        if let Some(first) = first.filter(|_| !s.holds(active)) {
            s.replace(first, active);
        }
        !gone.is_empty()
    }
}

/// `n`, read on a screen of density `from`, for one of density `to`.
fn dense(n: i32, from: u32, to: u32) -> i32 {
    let from = i64::from(from.max(1));
    ((2 * i64::from(n) * i64::from(to) + from).div_euclid(2 * from)) as i32
}

/// What the user is told when tabs cannot be shown together.
type Refused = String;

/// Said when a command about panes finds none.
pub(super) fn one() -> &'static str {
    tr!("panes.one-tab")
}

/// A covered tab may finish an old resize after the group has settled.
/// Allow the same one-pixel DWM rounding as the placement check.
fn protrudes(frame: Rect, window: Rect) -> bool {
    !Rect::new(frame.l - 1, frame.t - 1, frame.r + 1, frame.b + 1).covers(window)
}

impl App {
    /// Smallest size that a window accepts: the only one it has, for a window of fixed size.
    fn least_of(&self, w: Win) -> (i32, i32) {
        let own = w.visible_rect().filter(|_| self.reg.rigid(w));
        own.map_or_else(|| self.reg.least(w), |v| (v.w(), v.h()))
    }

    pub(super) fn snap_minimum(&self, g: usize) -> (i32, i32) {
        let gr = &self.groups[g];
        let Some(split) = gr.split.as_ref().filter(|s| !s.is_expanded()) else {
            return self.least_of(gr.tabs.active());
        };
        let leasts = self.leasts(g, split);
        split.least(gr.gap(), |w| leasts.iter().find(|x| x.0 == w).map_or((0, 0), |x| x.1))
    }

    /// Smallest size of a pane for each visible tab of `s`.
    fn leasts(&self, g: usize, s: &Split<Win>) -> Vec<(Win, (i32, i32))> {
        let n = scale(SMALLEST, self.groups[g].monitor().dpi);
        s.panes()
            .map(|w| {
                let (x, y) = self.least_of(w);
                (w, (x.max(n), y.max(n)))
            })
            .collect()
    }

    /// Place of a window of group `g`, visible or not. A hidden tab too large for the pane it waits behind waits behind the
    /// whole group, where nothing of it shows either.
    pub(super) fn place_for(&self, g: usize, w: Win) -> Rect {
        let gr = &self.groups[g];
        if !gr.shows(w) && self.keeps_sizes(g) {
            return self.own_place(g, w);
        }
        let slot = gr.slot(w);
        if gr.split.is_none() || gr.shows(w) {
            return slot;
        }
        let (x, y) = self.least_of(w);
        if x > slot.w() || y > slot.h() { gr.frame } else { slot }
    }

    /// True if `w` waits outside the screens while another tab is shown, as the user asked.
    pub(super) fn rests_out(&self, g: usize, w: Win) -> bool {
        let gr = &self.groups[g];
        // Maximized windows cast no shadow on their screen.
        let plain = gr.maximized.is_none() && !gr.fullscreen && !gr.minimized && !gr.away && !self.ending;
        self.waits_outside() && plain && !gr.shows(w) && !self.reg.is_closing(w)
    }

    /// Where a window of the group must be now: its place, or outside the screens.
    pub(super) fn resting_place(&self, g: usize, w: Win) -> Rect {
        let slot = self.place_for(g, w);
        if !self.rests_out(g, w) {
            return slot;
        }
        // One of fixed size may be larger than the group.
        let (x, y) = self.least_of(w);
        let whole = Rect::new(slot.l, slot.t, slot.l + x.max(slot.w()), slot.t + y.max(slot.h()));
        let (l, t) = parking_spot(whole, self.groups[g].monitor().full, &Monitor::all());
        Rect::new(l, t, l + slot.w(), t + slot.h())
    }

    /// Recheck a displaced pane or a background tab that has become visible outside the group.
    pub(super) fn strayed(&self, g: usize, w: Win) -> bool {
        let gr = &self.groups[g];
        let quiet = !gr.settling && !gr.away && !gr.minimized && !gr.fullscreen && !self.is_busy(g);
        let maximized = || w.zoomed() && gr.maximized.and_then(|m| m.owner) != Some(w);
        if !quiet {
            return false;
        }
        if maximized() {
            return true;
        }
        if gr.parked.is_some() || self.reg.rigid(w) || w.minimized() || w.hung() {
            return false;
        }
        if self.rests_out(g, w) {
            return self.reg.waits_out(w) && w.visible_rect().is_some_and(|v| !v.close_to(self.resting_place(g, w), 1));
        }
        w.visible_rect().is_some_and(|v| if gr.shows(w) { !v.close_to(gr.slot(w), 1) } else { protrudes(gr.frame, v) })
    }

    /// The user takes the active tab by its title bar or its border.
    pub(super) fn take_grip(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        let win = gr.tabs.active();
        gr.grip = gr.split.clone().zip(win.visible_rect()).map(|(split, at)| Grip { win, at, frame: gr.frame, split });
    }

    /// The tab that has just become active may need more room than its pane has. The others give it some, or it takes the
    /// whole group for a while.
    pub(super) fn fit_active(&mut self, g: usize) {
        self.reshape(g);
        let gr = &self.groups[g];
        let Some(s) = gr.split.as_ref().filter(|s| !s.is_expanded()) else { return };
        let (slot, (x, y)) = (gr.slot(gr.tabs.active()), self.least_of(gr.tabs.active()));
        if x > slot.w() || y > slot.h() {
            let s = s.clone();
            self.give_room(g, s);
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
    }

    /// Gives every pane of `s` the size that its application accepts. If the screen is too small for that, the active one
    /// is shown alone, and the user is told.
    fn give_room(&mut self, g: usize, mut s: Split<Win>) {
        let room = self.make_room(g, &mut s);
        let gr = &mut self.groups[g];
        match room {
            Ok(frame) => (gr.split, gr.frame) = (Some(s), frame),
            Err(why) => {
                s.expand(true);
                gr.split = Some(s);
                self.uncover(g);
                self.notify(&why);
            }
        }
    }

    // --- Layouts -------------------------------------------------------------------------------

    /// Gives group `g` this layout, or says why it cannot have it: then nothing changes.
    fn compose(&mut self, g: usize, mut s: Split<Win>) -> Result<(), Refused> {
        let gr = &self.groups[g];
        if gr.fullscreen || self.is_busy(g) {
            return Err(tr!("panes.busy").into());
        }
        for w in s.panes().filter(|w| gr.split.as_ref().is_none_or(|old| !old.holds(*w))).collect::<Vec<_>>() {
            let name = self.reg.get(w).map(|m| stem(&m.exe).to_owned()).unwrap_or_default();
            if w.hung() {
                return Err(tr!("panes.no-answer", name = name));
            }
            if !w.resizable() || self.reg.rigid(w) {
                return Err(tr!("panes.fixed-size", name = name));
            }
            self.reg.measure(w);
        }
        let frame = self.make_room(g, &mut s)?;
        let gr = &mut self.groups[g];
        if let Some(old) = &gr.split
            && !old.is_like(&s)
        {
            gr.look.remember(old);
        }
        if !s.holds(gr.tabs.active())
            && let Some(first) = s.panes().next()
        {
            gr.tabs.activate(first);
        }
        gr.split = Some(s);
        gr.frame = frame;
        gr.settled = frame;
        gr.tries = 0;
        // No pane can be maximized in the sense of Windows: the group as a whole fills the screen.
        if let Some(o) = gr.maximized.as_mut().and_then(|m| m.owner.take()) {
            gr.unzooming = Some(o);
            self.reg.unzoom(o);
        }
        self.rearranged(g);
        Ok(())
    }

    /// Finds sizes that all the applications of `s` accept. The group grows if it has to and if the screen has room.
    fn make_room(&self, g: usize, s: &mut Split<Win>) -> Result<Rect, Refused> {
        let gr = &self.groups[g];
        let leasts = self.leasts(g, s);
        let least = |w| leasts.iter().find(|l| l.0 == w).map_or((0, 0), |l| l.1);
        let (gap, frame, m) = (gr.gap(), gr.frame, gr.monitor());
        let (w, h) = s.least(gap, least);
        let mut to = frame;
        if w > frame.w() || h > frame.h() {
            let edge = gr.stance.edge(m.dpi);
            let most = edge.inner(m.work);
            if gr.maximized.is_some() || w > most.w() || h > most.h() {
                let names: Vec<&str> = s.panes().filter_map(|w| self.reg.get(w)).map(|m| stem(&m.exe)).collect();
                return Err(tr!(
                    "panes.no-room",
                    applications = text::list(&names),
                    width = w,
                    height = h,
                    screen_width = most.w(),
                    screen_height = most.h(),
                ));
            }
            let grown = Rect::new(frame.l, frame.t, frame.l + frame.w().max(w), frame.t + frame.h().max(h));
            to = edge.slide(grown, m.work);
        }
        s.respect(to, gap, least);
        Ok(to)
    }

    /// The layout of a group changed: every window goes to its place.
    fn rearranged(&mut self, g: usize) {
        self.groups[g].drawn = None;
        self.align(g);
        self.raise_panes(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
        self.save_session();
    }

    /// Tab to show beside the others when the user names none: the last one used that is not visible.
    pub(super) fn candidate(&self, g: usize) -> Option<Win> {
        let gr = &self.groups[g];
        gr.tabs.recent().iter().copied().find(|&w| !gr.shows(w) && !self.reg.rigid(w) && !w.hung())
    }

    /// Shows tab `w` beside the visible ones, along `axis`: the user wants to see it, whatever is shown now. The active
    /// tab alone is taken for the first pane, and its companion is then the last tab used before it.
    pub(super) fn show_beside(&mut self, g: usize, axis: Axis, w: Option<Win>) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let active = gr.tabs.active();
        let wanted = w.filter(|&w| !gr.shows(w)).or_else(|| if gr.split.is_none() { self.candidate(g) } else { None });
        let made = match (gr.split.clone(), wanted) {
            (None, None) => Err(tr!("panes.no-other").into()),
            (None, Some(w)) => Split::new(axis, &[active, w]).map(|s| gr.look.recall(s)).ok_or_else(String::new),
            (Some(mut s), None) => {
                // Everything asked for is visible: only the direction may change.
                s.expand(false);
                s.turn(axis);
                Ok(s)
            }
            // Lines inside lines, or a grid, stay as they are: the tab takes a part of the pane in use.
            (Some(s), Some(w)) if !s.is_flat() => {
                let edge = if axis == Axis::Row { Edge::Right } else { Edge::Bottom };
                s.placed(w, Spot::Beside(active, edge)).ok_or_else(|| tr!("panes.at-most", most = MOST))
            }
            (Some(mut s), Some(w)) => {
                s.turn(axis);
                let at = s.position(active).map_or(s.len(), |i| i + 1);
                if s.add(w, at) { Ok(gr.look.recall(s)) } else { Err(tr!("panes.at-most", most = MOST)) }
            }
        };
        let done = made.and_then(|s| self.compose(g, s));
        self.arranged(g, done)
    }

    /// Shows these tabs and no other, along `axis`.
    pub(super) fn show_together(&mut self, g: usize, axis: Axis, wins: &[Win]) -> Result<(), Refused> {
        // In the order of the bar, whatever the order they were chosen in.
        let tabs = self.groups[g].tabs.items().iter().copied();
        let wins: Vec<Win> = tabs.filter(|w| wins.contains(w)).collect();
        let made = Split::new(axis, &wins)
            .map(|s| self.groups[g].look.recall(s))
            .ok_or_else(|| tr!("panes.between", most = MOST));
        let done = made.and_then(|s| self.compose(g, s));
        self.arranged(g, done)
    }

    /// The user arranged group `g`, unless it was refused: what was remembered of its layout is over.
    fn arranged(&mut self, g: usize, done: Result<(), Refused>) -> Result<(), Refused> {
        if done.is_ok() {
            let gid = Some(self.groups[g].id);
            self.waiting.iter_mut().filter(|a| a.gid == gid).for_each(Awaited::forget_split);
        } else {
            self.diary.note("split view refused");
        }
        done
    }

    /// One more pane, in the direction of the others.
    pub(super) fn add_pane(&mut self, g: usize, w: Option<Win>) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let axis = match &gr.split {
            // The longest side of the pane in use is the one to divide.
            Some(s) if !s.is_flat() => {
                let r = gr.slot(gr.tabs.active());
                if r.w() >= r.h() { Axis::Row } else { Axis::Column }
            }
            s => s.as_ref().map_or_else(Axis::default, Split::axis),
        };
        let Some(w) = w.or_else(|| self.candidate(g)) else {
            return Err(tr!("panes.all-visible").into());
        };
        self.show_beside(g, axis, Some(w))
    }

    /// Changes the layout of a group that has one. `change` says if anything moved.
    fn alter(&mut self, g: usize, change: impl FnOnce(&mut Split<Win>, Win) -> bool) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let Some(mut s) = gr.split.clone() else { return Err(one().into()) };
        if !change(&mut s, gr.tabs.active()) {
            return Ok(());
        }
        let done = self.compose(g, s);
        self.arranged(g, done)
    }

    /// Divides the pane in use: a tab takes the half of it on this side. `w` if it is hidden, else the last tab used that
    /// is.
    pub(super) fn split_pane(&mut self, g: usize, edge: Edge, w: Option<Win>) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let active = gr.tabs.active();
        let Some(w) = w.filter(|&w| !gr.shows(w)).or_else(|| self.candidate(g)) else {
            return Err(tr!("panes.all-visible").into());
        };
        let made = match &gr.split {
            None => Split::new(edge.axis(), &if edge.is_first() { [w, active] } else { [active, w] }),
            // Behind an expanded pane, a tab has its place already.
            Some(s) if s.holds(w) => s.clone().placed(w, Spot::Beside(active, edge)),
            Some(s) => s.placed(w, Spot::Beside(active, edge)),
        };
        let done = made.ok_or_else(|| tr!("panes.at-most", most = MOST)).and_then(|s| self.compose(g, s));
        self.arranged(g, done)
    }

    /// The pane in use changes places with the one on this side of it. Without one, it goes along that side of the group.
    pub(super) fn move_pane(&mut self, g: usize, edge: Edge) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let old = gr.shown().into_iter().map(|w| (w, gr.slot(w))).collect();
        self.alter(g, |s, active| {
            if s.is_expanded() {
                return false;
            }
            if let Some(o) = s.towards(active, edge) {
                return s.swap(active, o);
            }
            let Some(moved) = s.placed(active, Spot::Side(edge)).filter(|moved| moved != s) else { return false };
            *s = moved;
            true
        })?;
        self.animate_swap(g, old);
        Ok(())
    }

    /// Gives the keyboard to the pane on this side of the one in use.
    pub(super) fn focus_side(&mut self, g: usize, edge: Edge) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let Some(s) = &gr.split else { return Err(one().into()) };
        let Some(next) = s.towards(gr.tabs.active(), edge).filter(|_| !s.is_expanded()) else {
            return Err(tr!("panes.none-there").into());
        };
        self.select(g, next);
        Ok(())
    }

    /// The tab of a pane goes back among the hidden ones. With two panes, the other one takes the whole group.
    pub(super) fn remove_pane(&mut self, g: usize, w: Win) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let Some(mut s) = gr.split.clone().filter(|s| s.holds(w)) else {
            return Err(tr!("panes.not-visible").into());
        };
        let next = if gr.tabs.active() == w { s.beside(w, false) } else { None };
        self.groups[g].look.remember(&s);
        if s.remove(w) {
            self.groups[g].split = Some(self.groups[g].look.recall(s));
        } else {
            self.groups[g].split = None;
        }
        match next {
            Some(n) => self.select(g, n),
            None => self.uncover(g),
        }
        self.rearranged(g);
        self.arranged(g, Ok(()))
    }

    /// Back to one visible tab: the active one.
    pub(super) fn close_split(&mut self, g: usize) -> Result<(), Refused> {
        let Some(old) = self.groups[g].split.take() else {
            return Err(one().into());
        };
        self.groups[g].look.remember(&old);
        self.rearranged(g);
        self.uncover(g);
        self.arranged(g, Ok(()))
    }

    pub(super) fn grid_panes(&mut self, g: usize, chosen: &[Win]) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let mut wins = Vec::new();
        if chosen.len() == 4 {
            wins.extend(gr.tabs.items().iter().copied().filter(|w| chosen.contains(w)));
        } else {
            wins.extend(gr.split.iter().flat_map(Split::panes));
            for &w in chosen.iter().chain([gr.tabs.active()].iter()).chain(gr.tabs.items()) {
                if wins.len() < 4 && !wins.contains(&w) && gr.tabs.position(w).is_some() {
                    wins.push(w);
                }
            }
        }
        let mut s = Split::grid(&wins).ok_or_else(|| tr!("panes.grid-needs-four").to_owned())?;
        if let Some(old) = &gr.split
            && old.is_grid()
        {
            s.restore_parts(&old.proportions());
        } else {
            s = gr.look.recall(s);
        }
        let done = self.compose(g, s);
        self.arranged(g, done)
    }

    pub(super) fn preset_panes(&mut self, g: usize, share: u32) -> Result<(), Refused> {
        self.alter(g, |s, _| s.preset(share))
    }

    /// The active pane changes places with the next one, and stays active.
    pub(super) fn swap_panes(&mut self, g: usize) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let old = gr.shown().into_iter().map(|w| (w, gr.slot(w))).collect();
        self.alter(g, |s, active| s.beside(active, true).is_some_and(|o| s.swap(active, o)))?;
        self.animate_swap(g, old);
        Ok(())
    }
    pub(super) fn equalize(&mut self, g: usize) -> Result<(), Refused> {
        self.alter(g, |s, _| {
            s.equalize();
            true
        })
    }
    pub(super) fn rotate(&mut self, g: usize) -> Result<(), Refused> {
        self.alter(g, |s, _| s.turn(s.axis().turned()))
    }
    /// The active pane takes the whole group for a while, or gives the room back.
    pub(super) fn expand_pane(&mut self, g: usize, on: bool) -> Result<(), Refused> {
        self.alter(g, |s, _| {
            s.is_expanded() != on && {
                s.expand(on);
                true
            }
        })?;
        if on {
            self.uncover(g);
        }
        Ok(())
    }
    /// Gives the keyboard to the pane after the active one, or before it.
    pub(super) fn focus_pane(&mut self, g: usize, forward: bool) -> Result<(), Refused> {
        let gr = &self.groups[g];
        let next = gr.split.as_ref().and_then(|s| s.beside(gr.tabs.active(), forward));
        self.select(g, next.ok_or(one())?);
        Ok(())
    }

    /// Layout of a remembered group, for windows that are all there. What cannot be shown is left hidden.
    pub(super) fn give_layout(&mut self, g: usize, s: Split<Win>) -> bool {
        match self.compose(g, s) {
            Ok(()) => true,
            Err(_) => {
                self.diary.note("a remembered split view was not restored");
                false
            }
        }
    }

    /// Applications showed that they refuse the size of their place: the others make room for them.
    pub(super) fn yield_to(&mut self, g: usize, off: &[(Win, Rect, Rect)]) {
        for (w, v, slot) in off {
            let more = |now: i32, asked: i32| (now > asked + 1).then_some(now);
            self.reg.refused_less(*w, (more(v.w(), slot.w()), more(v.h(), slot.h())));
        }
        if let Some(s) = self.groups[g].split.clone().filter(|s| !s.is_expanded()) {
            self.give_room(g, s);
        }
    }

    // --- A tab dropped inside its group -----------------------------------------------------------

    /// Place near the pointer for tab `w` of group `g`, if nothing else covers the group there.
    fn spot_at(&self, g: usize, w: Win, at: (i32, i32)) -> Option<Spot<Win>> {
        let (gr, (x, y)) = (&self.groups[g], at);
        if gr.tabs.len() < 2 || !gr.frame.contains(x, y) {
            return None;
        }
        let shown = self.dock.as_ref().map(dock::Preview::win);
        let own = |&w: &Win| self.group_of(w) == Some(g) || gr.dividers.iter().any(|d| d.win == w);
        win::top_at(x, y, shown.as_slice()).filter(own)?;
        let dpi = gr.monitor().dpi;
        // Nearest side, if it is near enough: a part of the length across it, or a distance.
        let near = |r: Rect, most: &dyn Fn(i32) -> i32| {
            let one = |e: Edge| {
                let d = e.distance(r, at);
                (d < most(e.axis().along((r.w(), r.h())))).then_some((d, e))
            };
            Edge::ALL.into_iter().filter_map(one).min_by_key(|s| s.0).map(|s| s.1)
        };
        let part = |size: i32| (size / NEAR.0).max(scale(NEAR.1, dpi));
        let Some(s) = self.parted.as_ref().filter(|s| !s.is_expanded()) else {
            return near(gr.frame, &part).map(Spot::Side);
        };
        if let Some(e) = near(gr.frame, &|_| scale(ALONG, dpi)) {
            return Some(Spot::Side(e));
        }
        let (of, r) = s.places(gr.frame, gr.gap()).into_iter().find(|p| p.1.contains(x, y))?;
        near(r, &part).filter(|_| of != w).map(|e| Spot::Beside(of, e))
    }

    /// Layout with `w` at this place. It starts from the one of the moment when the button was pressed: the press alone may
    /// have given a pane to `w`, in the place of another tab.
    fn layout_with(&self, g: usize, w: Win, spot: Spot<Win>) -> Option<Split<Win>> {
        let gr = &self.groups[g];
        let there = |w: Win| gr.tabs.position(w).is_some().then_some(w);
        if let Some(s) = self.parted.as_ref().and_then(|s| s.map(there)) {
            return s.placed(w, spot);
        }
        let active = gr.tabs.active();
        let other = if active == w { self.candidate(g)? } else { active };
        let (Spot::Side(e) | Spot::Beside(_, e)) = spot;
        Split::new(e.axis(), &if e.is_first() { [w, other] } else { [other, w] }).map(|s| gr.look.recall(s))
    }

    /// Follows the tab in hand over its own group. Gives what a release would do, once it is offered.
    pub(super) fn aim_zone(&mut self, g: usize, w: Win, at: (i32, i32)) -> Option<&'static str> {
        let found = self.spot_at(g, w, at).and_then(|spot| Some((spot, self.layout_with(g, w, spot)?)));
        let Some((spot, s)) = found else {
            self.leave_zone(g);
            return None;
        };
        if self.zone.as_ref().is_none_or(|z| z.spot != spot) {
            self.zone = Some(Zone { spot, since: Instant::now() });
            // A little more than the time asked for: a timer may come early.
            self.arm_shared(Shared::Zone, REST_MS + 20);
        }
        let note = self.zone.as_ref().filter(|z| z.is_offered())?.note();
        let gr = &self.groups[g];
        self.preview_pane(g, s.place_of(w, gr.frame, gr.gap()));
        Some(note)
    }

    /// The tab in hand went back to its bar, or away.
    pub(super) fn leave_zone(&mut self, g: usize) {
        self.zone = None;
        self.preview_pane(g, None);
    }

    /// The tab in hand stayed there long enough.
    pub(super) fn zone_rested(&mut self) {
        if self.zone.is_some() && self.drag.is_some() {
            self.on_captured(WM_MOUSEMOVE, win::cursor());
        }
    }

    pub(super) fn drop_in_zone(&mut self, gid: u32, w: Win, zone: Option<Zone>) {
        let Some((g, z)) = self.index(gid).zip(zone) else { return };
        let Some(s) = self.layout_with(g, w, z.spot) else { return };
        let done = self.compose(g, s);
        if let Err(why) = self.arranged(g, done) {
            self.say(&why);
        }
    }

    // --- Order ---------------------------------------------------------------------------------

    /// Puts the other visible tabs just under the active one, above the windows of other applications.
    pub(super) fn raise_panes(&mut self, g: usize) {
        let gr = &self.groups[g];
        if gr.split.is_none() || gr.minimized || !gr.bar_shown {
            return;
        }
        let ours = |w: &Win| *w == gr.bar || gr.dividers.iter().any(|d| d.win == *w);
        let mut last = gr.tabs.active();
        for w in gr.shown().into_iter().skip(1).filter(|w| !w.minimized()) {
            let next = win::above(w).find(|a| a.visible() && !ours(a));
            if next != Some(last) {
                w.stack_below(last);
            }
            last = w;
        }
        self.refresh(g);
    }

    // --- Movement ------------------------------------------------------------------------------

    /// True while the pointer moves the group or one of its separators: positions read meanwhile decide nothing.
    pub(super) fn is_led(&self, g: usize) -> bool {
        self.carry.as_ref().is_some_and(|c| c.gid == self.groups[g].id && c.by == Lead::Pointer)
    }

    /// Asks the visible windows to be where the group says, all in one step.
    pub(super) fn carry_on(&mut self, g: usize, by: Lead) {
        let gr = &self.groups[g];
        if self.carry.as_ref().is_none_or(|c| c.gid != gr.id || c.by != by) {
            self.carry = Some(Carry {
                gid: gr.id,
                by,
                carrier: Carrier::start(Told { win: self.control, message: CARRIED }),
                edges: gr.shown().into_iter().map(|w| (w, w.margins())).collect(),
            });
        }
        let Some(c) = &self.carry else { return };
        let mut places: Vec<(Win, Rect)> = c
            .edges
            .iter()
            .filter(|(w, _)| Lead::Pane(*w) != by && gr.shows(*w) && !self.reg.rigid(*w))
            .map(|&(w, e)| (w, e.around(gr.slot(w))))
            .collect();
        if by == Lead::Pointer {
            places.extend(gr.own_places());
        }
        self.stats.moves.requests += places.len() as u64;
        c.carrier.aim(places);
    }

    /// The common movement of group `g` is over: its windows get their last places. Gives those that were asked.
    pub(super) fn end_movement(&mut self, g: usize) -> Vec<Win> {
        let gid = self.groups[g].id;
        let Some(c) = self.carry.take_if(|c| c.gid == gid) else { return Vec::new() };
        let gr = &self.groups[g];
        let mut last: Vec<(Win, Rect)> = c
            .edges
            .iter()
            .filter(|(w, _)| gr.shows(*w) && !w.zoomed() && !self.reg.going_down(*w) && !self.reg.rigid(*w))
            .map(|&(w, _)| (w, w.margins().around(gr.slot(w))))
            .collect();
        let asked = last.iter().map(|l| l.0).collect();
        if c.by == Lead::Pointer {
            last.extend(gr.own_places());
        }
        c.carrier.aim(last);
        asked
    }

    /// The pointer let the group go: its frame is known, and every window takes its own place in it.
    pub(super) fn settle_panes(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        let m = gr.monitor();
        if gr.maximized.is_none() {
            gr.frame = gr.stance.edge(m.dpi).fit(gr.frame, m.work);
        }
        gr.settled = gr.frame;
        gr.docked = gr.docked.filter(|d| d.cell.close_to(gr.frame, 2));
        gr.tries = 0;
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
        self.save_session();
    }

    /// The carried windows are in place, or an application that did not answer has just obeyed an old request.
    pub(super) fn on_arrived(&mut self) {
        for g in 0..self.groups.len() {
            if self.groups[g].landing.is_some() {
                self.land(g);
            } else if self.groups[g].split.is_some() && !self.groups[g].interactive {
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
        }
    }

    /// The group is dragged by its bar: `wanted` is its place under the pointer. Gives the frame it really takes, which is
    /// another size on a screen of another density.
    pub(super) fn drag_panes(&mut self, g: usize, pressed: (i32, i32), at: (i32, i32), wanted: Rect) -> Rect {
        let gr = &mut self.groups[g];
        let (old, new) = (Monitor::at_rect(gr.frame).dpi, Monitor::at_rect(wanted));
        let mut to = wanted;
        if old != new.dpi {
            let size = (dense(wanted.w(), old, new.dpi), dense(wanted.h(), old, new.dpi));
            let from = wanted.offset(pressed.0 - at.0, pressed.1 - at.1);
            to = gr.stance.edge(new.dpi).hang(from, pressed, size, at, new.work);
        }
        gr.frame = to;
        self.carry_on(g, Lead::Pointer);
        self.refresh(g);
        to
    }

    /// The active pane, moved or resized by Windows, is at `v`: gives the frame of the group.
    pub(super) fn frame_after(&mut self, g: usize, v: Rect) -> Rect {
        let gr = &self.groups[g];
        let active = gr.tabs.active();
        let Some(split) = &gr.split else { return v };
        let slot = gr.slot(active);
        if gr.grip.is_none() && v == slot {
            return gr.frame;
        }
        if !gr.interactive && active.arranged() {
            // Snapped by Windows: the whole group takes the cell.
            return v;
        }
        let (mut s, frame, at) = match gr.grip.as_ref().filter(|p| p.win == active) {
            Some(p) => (p.split.clone(), p.frame, p.at),
            None => (split.clone(), gr.frame, slot),
        };
        let gap = scale(GAP, Monitor::at_rect(frame).dpi);
        let slot = s.place_of(active, frame, gap).unwrap_or(frame);
        let (was, now) = (Monitor::at_rect(at).dpi, Monitor::at_rect(v).dpi);
        let fit = |n: i32| dense(n, was, now);
        let near = |a: i32, b: i32| (a - b).abs() <= 4;
        if was != now && near(v.w(), fit(at.w())) && near(v.h(), fit(at.h())) {
            // It took the density of another screen: so does the whole group.
            let (dx, dy) = (fit(slot.l - frame.l), fit(slot.t - frame.t));
            let (l, t) = (v.l - dx, v.t - dy);
            self.groups[g].split = Some(s);
            return Rect::new(l, t, l + fit(frame.w()), t + fit(frame.h()));
        }
        let leasts = self.leasts(g, &s);
        let least = |w| leasts.iter().find(|l| l.0 == w).map_or((0, 0), |l| l.1);
        // What changed, applied to the pane itself: some applications round their size.
        let v = Rect::new(slot.l + v.l - at.l, slot.t + v.t - at.t, slot.r + v.r - at.r, slot.b + v.b - at.b);
        let to = s.follow(active, v, frame, gap, least);
        self.groups[g].split = Some(s);
        to
    }

    /// `pane VERB 0x1234 …`: orders of another run of the program about the group of this window.
    pub(super) fn pane_command(&mut self, verb: &str, w: Win, words: &[&str]) {
        let Some(g) = self.group_of(w) else { return };
        let axis = words.first().and_then(|a| Axis::parse(a));
        let edge = words.first().and_then(|a| Edge::parse(a)).unwrap_or(Edge::Right);
        let done = match verb {
            "show" => self.show_beside(g, axis.unwrap_or_default(), Some(w)),
            "add" => self.add_pane(g, Some(w)),
            "remove" => self.remove_pane(g, w),
            "close" => self.close_split(g),
            "swap" => self.swap_panes(g),
            "split" => self.split_pane(g, edge, Some(w)),
            "move" => self.move_pane(g, edge),
            "focus" => self.focus_side(g, edge),
            "equalize" => self.equalize(g),
            "rotate" => self.rotate(g),
            "expand" => self.expand_pane(g, true),
            "restore" => self.expand_pane(g, false),
            "next" => self.focus_pane(g, true),
            "previous" => self.focus_pane(g, false),
            _ => return,
        };
        if let Err(why) = done {
            self.notify(&why);
        }
    }

    pub(super) fn dump_split(&self, g: usize, s: &mut String) {
        let gr = &self.groups[g];
        let Some(split) = &gr.split else { return };
        let parts: Vec<String> = split.parts().map(|(w, n)| format!("{}:{n}", w.0)).collect();
        let bars: Vec<String> = gr.dividers.iter().map(|d| d.win.0.to_string()).collect();
        let _ = writeln!(
            s,
            "split axis={} expanded={} gap={} panes={} dividers={} shape={}",
            split.axis().word(),
            split.is_expanded(),
            gr.gap(),
            parts.join(","),
            bars.join(","),
            split.proportions().to_text().replace(' ', ",")
        );
    }

    /// The visible tabs, for a screen reader.
    pub(super) fn spoken_split(&self, g: usize) -> Option<String> {
        let Some(s) = &self.groups[g].split else { return None };
        if s.is_expanded() {
            return Some(tr!("panes.spoken.expanded").into());
        }
        let at = s.position(self.groups[g].tabs.active()).map_or(0, |i| i + 1);
        if s.is_grid() {
            return Some(ui_tr!("panes.spoken.grid", place = at));
        }
        if !s.is_flat() {
            return Some(ui_tr!("panes.spoken.mixed", count = s.len(), place = at));
        }
        Some(match s.axis() {
            Axis::Row => ui_tr!("panes.spoken.row", count = s.len(), place = at),
            Axis::Column => ui_tr!("panes.spoken.column", count = s.len(), place = at),
        })
    }

    // --- Separators ------------------------------------------------------------------------------

    /// Creates, removes, draws and places the separators of a group.
    pub(super) fn sync_dividers(&mut self, g: usize) {
        let gr = &self.groups[g];
        if gr.split.is_none() && gr.dividers.is_empty() {
            return;
        }
        let (gap, dpi, active) = (gr.gap(), gr.monitor().dpi, gr.tabs.active());
        let shown = gr.bar_shown && !gr.minimized && !gr.fullscreen;
        let split = gr.split.as_ref().filter(|_| shown);
        let places = split.map(|s| s.separators(gr.frame, gap)).unwrap_or_default();
        let axes: Vec<_> = (0..places.len()).map(|i| split.map_or(Axis::Row, |s| s.separator_axis(i))).collect();
        let tint = gr.look.tint.or_else(|| self.tint_of(active));
        let held = match self.drag {
            Some(Drag::Separator { gid, index, .. }) if gid == gr.id => Some(index),
            _ => None,
        };
        let (led, theme, on_top) = (self.is_led(g), self.bar_theme(g), gr.look.on_top);
        let gr = &mut self.groups[g];
        gr.dividers.truncate(places.len());
        while gr.dividers.len() < places.len() {
            let win = create_window("TabSpaceSplit", WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
            if on_top {
                win.set_topmost(true);
            }
            gr.dividers.push(Divider { win, face: None, place: Rect::default(), lit: false });
        }
        let over: Vec<Win> = win::above(active).take(places.len()).collect();
        for (i, (d, r)) in gr.dividers.iter_mut().zip(places).enumerate() {
            let face = Face { size: (r.w(), r.h(), dpi), theme, axis: axes[i], lit: d.lit || held == Some(i), tint };
            let new = d.face.is_none();
            if d.face != Some(face) {
                draw(d.win, face, (r.l, r.t));
                d.face = Some(face);
            }
            d.place = r;
            // Carried with the windows, it already has its place.
            if !led && d.win.rect() != Some(r) || !over.contains(&d.win) {
                d.win.place_own(r, ZOrder::Above(active));
            }
            if new {
                // SAFETY: window of this thread.
                unsafe { ShowWindow(d.win.hwnd(), SW_SHOWNOACTIVATE) };
            }
        }
    }

    pub(super) fn on_divider(&mut self, m: u32, win: Win, at: (i32, i32)) -> Option<Menu> {
        let place = |g: &Group| g.dividers.iter().position(|d| d.win == win);
        let (g, index) = self.groups.iter().enumerate().find_map(|(g, gr)| Some((g, place(gr)?)))?;
        let gid = self.groups[g].id;
        match m {
            WM_LBUTTONDOWN if self.pressed_twice(win) => {
                // The panes had these minimum sizes already: there is nothing to refuse.
                _ = self.equalize(g);
            }
            WM_LBUTTONDOWN if !self.is_busy(g) => {
                let gr = &self.groups[g];
                let panes: Vec<Win> = gr.split.iter().flat_map(Split::panes).collect();
                panes.into_iter().for_each(|w| self.reg.measure(w));
                self.slid = self.groups[g].split.clone();
                self.start_drag(Drag::Separator { gid, index, x: at.0, y: at.1 });
            }
            WM_RBUTTONUP => return Some(Menu::Tab(gid, self.groups[g].tabs.active())),
            WM_MOUSEMOVE | WM_MOUSELEAVE => {
                let lit = m == WM_MOUSEMOVE;
                if mem::replace(&mut self.groups[g].dividers[index].lit, lit) != lit {
                    if lit {
                        bar::track_leave(win);
                    }
                    self.sync_dividers(g);
                }
            }
            _ => {}
        }
        None
    }

    /// The pointer moves with a separator in hand.
    pub(super) fn drag_separator(&mut self, at: (i32, i32)) {
        let Some(Drag::Separator { gid, index, x, y }) = self.drag else { return };
        let Some((g, mut s)) = self.index(gid).zip(self.slid.clone()) else {
            self.stop_drag();
            return;
        };
        let gr = &self.groups[g];
        // A window left, or came: the separator in hand is not the same any more.
        if gr.split.as_ref().is_none_or(|now| !now.panes().eq(s.panes())) {
            return self.cancel_drag();
        }
        let moved = if s.separator_axis(index) == Axis::Row { at.0 - x } else { at.1 - y };
        if !gr.interactive && moved.abs() <= SLACK {
            return;
        }
        let (frame, gap) = (gr.frame, gr.gap());
        let leasts = self.leasts(g, &s);
        let least = |w| leasts.iter().find(|l| l.0 == w).map_or((0, 0), |l| l.1);
        let start = s
            .separators(frame, gap)
            .get(index)
            .map_or(0, |r| if s.separator_axis(index) == Axis::Row { r.l } else { r.t });
        s.slide(index, start + moved, frame, gap, least);
        let gr = &mut self.groups[g];
        (gr.interactive, gr.settling) = (true, false);
        if gr.split.as_ref() != Some(&s) {
            gr.split = Some(s);
            self.carry_on(g, Lead::Pointer);
        }
        self.sync_dividers(g);
    }

    /// The separator was let go, or taken away: `home` is the layout to come back to, if any.
    pub(super) fn drop_separator(&mut self, gid: u32, home: Option<Split<Win>>) {
        let Some(g) = self.index(gid) else { return };
        if let Some(s) = home {
            self.groups[g].split = Some(s);
        }
        self.slid = None;
        self.end_movement(g);
        if mem::replace(&mut self.groups[g].interactive, false) {
            self.rearranged(g);
        } else {
            self.sync_dividers(g);
        }
    }
}

/// Keep the separator neutral at rest. The centered handle carries the group color.
fn draw(win: Win, f: Face, at: (i32, i32)) {
    let (w, h, dpi) = f.size;
    let s = |v| scale(v, dpi);
    let th = f.theme;
    let mut c = Canvas::new(w, h, dpi);
    let whole = Rect::new(0, 0, w, h);
    let accent = th.group_mark(f.tint, None, th.bar, th.accent);
    let background = if f.lit { mix(th.bar, accent, 60) } else { th.bar };
    c.fill(whole, 0, 0, background);
    let (mid, long, thick) = ((w / 2, h / 2), s(18), (s(3) / 2).max(1));
    let handle = match f.axis {
        Axis::Row => Rect::new(mid.0 - thick, mid.1 - long, mid.0 + thick, mid.1 + long),
        Axis::Column => Rect::new(mid.0 - long, mid.1 - thick, mid.0 + long, mid.1 + thick),
    };
    let ink = th.group_mark(f.tint, None, background, if f.lit { th.accent } else { th.dim });
    c.fill(handle, thick, thick, ink);
    c.present(win, Some(at), whole, 0, 0);
}

#[cfg(test)]
mod tests {
    use super::{Rect, dense, protrudes};

    #[test]
    fn late_background_resize_exposes_the_old_right_and_bottom_edges() {
        let smaller = Rect::new(30, 65, 1332, 554);
        for dx in [0, -1920] {
            let frame = smaller.offset(dx, 0);
            assert!(protrudes(frame, Rect::new(30, 65, 1640, 1016).offset(dx, 0)));
            assert!(protrudes(frame, frame.offset(-2, 0)));
            assert!(protrudes(frame, frame.offset(0, -2)));
            assert!(!protrudes(frame, frame.offset(1, -1)));
            assert!(!protrudes(frame, Rect::new(frame.l, frame.t, frame.r - 80, frame.b)));
        }
    }

    /// From one screen to the other and back, as often as one likes: at most one pixel, once.
    #[test]
    fn a_size_does_not_wear_away_between_two_densities() {
        for (a, b) in [(120, 96), (96, 120), (144, 96), (168, 120), (192, 96), (216, 144)] {
            for n in 0..2000 {
                let mut now = n;
                for _ in 0..20 {
                    now = dense(dense(now, a, b), b, a);
                    assert!((now - n).abs() <= 1, "{n} becomes {now} between {a} and {b} dpi");
                }
            }
        }
        assert_eq!(dense(783, 120, 96), 626);
        assert_eq!(dense(-10, 120, 96), -8);
    }
}
