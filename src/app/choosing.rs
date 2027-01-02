//! What is done to one tab or to several chosen together: move, pin, close, sort, color; and going back through the tabs.
//!
//! There is one selection for the whole program. In the bars, it stays in one group.

#![forbid(unsafe_code)]

use super::*;
use crate::model::look::Tint;
use crate::model::selection::Pick;
use errand::Goal;
use space::Destination;

/// Time between two looks at the keys, while they are held to go back through the tabs.
const WALK_MS: u32 = 40;
/// Time given to applications to close, before looking for one that asks a question.
const ASKING_MS: u32 = 700;
/// Beyond this number, closing several windows is asked once more.
const MANY: usize = 3;
/// Distance between windows detached together.
const CASCADE: i32 = 48;

/// Tabs to close together. The pinned ones stay, unless they were chosen by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Which {
    Chosen,
    Others,
    Before,
    After,
    /// Those of the same application.
    Application,
}

/// Order of the tabs asked by the user. Pinned or not, each stays among those of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum By {
    Application,
    Name,
    /// The one used last first.
    Use,
}

impl App {
    // --- Selection -----------------------------------------------------------------------------

    /// A click with Ctrl or Shift on a tab.
    pub(super) fn choose(&mut self, w: Win, pick: Pick) {
        let Some(g) = self.group_of(w) else { return };
        let (gid, active) = (self.groups[g].id, self.groups[g].tabs.active());
        if self.selected.items().iter().any(|&o| self.group_of(o) != Some(g)) {
            self.unselect();
        }
        if self.front_group() != Some(g) {
            // What the keyboard does must concern the tabs that are seen as chosen.
            self.select(g, active);
        }
        let Some(g) = self.index(gid) else { return };
        self.selected.pick(pick, self.groups[g].tabs.items(), active, w);
        self.render(g);
    }

    pub(super) fn unselect(&mut self) {
        if self.selected.clear() {
            (0..self.groups.len()).for_each(|g| self.render(g));
        }
    }

    /// Tabs concerned by an action on `w`: all the chosen ones if it is one of them, in the order of the tabs.
    pub(super) fn chosen(&self, w: Win) -> Vec<Win> {
        if self.selected.len() < 2 || !self.selected.contains(w) {
            return vec![w];
        }
        let grouped = self.groups.iter().flat_map(|g| g.tabs.items()).copied();
        let loose = self.selected.items().iter().copied().filter(|&w| self.group_of(w).is_none());
        grouped.filter(|&w| self.selected.contains(w)).chain(loose).collect()
    }

    /// True if these are all the tabs of group `g`.
    pub(super) fn whole(&self, g: usize, wins: &[Win]) -> bool {
        self.groups[g].tabs.items().iter().all(|w| wins.contains(w))
    }

    // --- Moving --------------------------------------------------------------------------------

    /// Gives a group another frame.
    pub(super) fn put(&mut self, g: usize, frame: Rect) {
        let gr = &mut self.groups[g];
        let m = Monitor::at_rect(frame);
        gr.frame = gr.stance.edge(m.dpi).fit(bring_into(frame, m.work), m.work);
        gr.settled = gr.frame;
        gr.docked = None;
        if let Some(o) = gr.maximized.take().and_then(|x| x.owner).filter(|o| o.zoomed()) {
            gr.unzooming = Some(o);
        }
        gr.tries = 0;
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Makes a new group of these tabs of one group, which must not be all of them.
    pub(super) fn split_off(&mut self, wins: &[Win], lead: Win, frame: Rect) -> Option<u32> {
        let g = self.group_of(lead)?;
        if wins.len() < 2 || self.whole(g, wins) {
            return None;
        }
        // It looks like the one it comes from, but its name and its color say what that one is.
        let look = Look { tint: None, picture: None, ..self.groups[g].look.clone() };
        self.regroup(wins, Some(lead), groups::InitialFrame::Placed(frame, false), look)
    }

    /// Several tabs let go away from any bar: a new group under the pointer, or the whole group if they are all there.
    pub(super) fn pull_away(&mut self, gid: u32, wins: &[Win], lead: Win, at: (i32, i32)) {
        let Some(g) = self.index(gid) else { return };
        let (gr, m) = (&self.groups[g], Monitor::at_point(at.0, at.1));
        let own = gr.maximized.map_or(gr.frame, |x| x.before);
        let edge = gr.stance.edge(m.dpi);
        let first = edge.beside(own, 0);
        let start = (first.l + scale(60, m.dpi), first.t + scale(18, m.dpi));
        let to = edge.hang(own, start, (own.w(), own.h()), at, m.work);
        if self.whole(g, wins) {
            self.put(g, to);
        } else {
            self.split_off(wins, lead, to);
        }
    }

    /// New group with the chosen tabs, a little apart from the one they leave.
    pub(super) fn split(&mut self, wins: &[Win]) {
        let Some(g) = wins.first().and_then(|&w| self.group_of(w)) else { return };
        let gr = &self.groups[g];
        let frame = gr.maximized.map_or(gr.frame, |x| x.before);
        let frame = bring_into(frame.offset(CASCADE, CASCADE), gr.monitor().work);
        self.split_off(wins, self.lead_of(wins), frame);
    }

    /// Tab to show among `wins`: the one in use if it is there.
    fn lead_of(&self, wins: &[Win]) -> Win {
        let active = |w: &&Win| self.group_of(**w).is_some_and(|g| self.groups[g].tabs.active() == **w);
        *wins.iter().find(active).unwrap_or(&wins[0])
    }

    /// Takes tabs of one group to another Space, together.
    pub(super) fn send_tabs(&mut self, wins: &[Win], to: Destination) {
        let Some(g) = wins.first().and_then(|&w| self.group_of(w)) else { return };
        if self.whole(g, wins) {
            return self.send_to_space(g, to);
        }
        if let [w] = *wins {
            let on = if self.groups[g].space == 0 { self.here() } else { self.groups[g].space };
            return self.bring(w, on, to, Goal::Alone);
        }
        if self.is_busy(g) || !self.spaces_ok {
            return;
        }
        let frame = self.groups[g].maximized.map_or(self.groups[g].frame, |x| x.before);
        let gid = self.split_off(wins, self.lead_of(wins), frame);
        if let Some(g) = gid.and_then(|gid| self.index(gid)) {
            self.send_to_space(g, to);
        }
    }

    /// Makes these tabs independent windows again, each a little apart from the previous one.
    pub(super) fn detach_all(&mut self, wins: &[Win]) {
        if self.overview.is_some() {
            // Mission Control keeps the keyboard, and some of them may be on another Space.
            return self.at_once(|app| wins.iter().for_each(|&w| app.part(w, Why::Detached)));
        }
        if let [w] = *wins {
            return self.detach(w);
        }
        let mut last = None;
        self.at_once(|app| {
            for (i, &w) in wins.iter().enumerate() {
                // The last one left was let go with its group.
                let Some(g) = app.group_of(w) else { continue };
                let (frame, m) = (app.groups[g].frame, app.groups[g].monitor());
                let size = app.own_size(w, m, frame);
                app.leave(w, Why::Detached);
                if w.zoomed() || w.minimized() {
                    w.unminimize();
                }
                let step = CASCADE * (i as i32 + 1);
                let (l, t) = (frame.l + step, frame.t + step);
                w.place(bring_into(Rect::new(l, t, l + size.0, t + size.1), m.work), ZOrder::Keep);
                last = Some(w);
            }
        });
        if let Some(w) = last {
            w.activate();
        }
    }

    // --- Pinned tabs, order, colors ------------------------------------------------------------

    pub(super) fn pin(&mut self, wins: &[Win], on: bool) {
        // The first one to let go ends in front of the others: from the last one, they keep their order.
        let order: Vec<Win> = if on { wins.to_vec() } else { wins.iter().rev().copied().collect() };
        for w in order {
            if let Some(g) = self.group_of(w).filter(|&g| self.groups[g].tabs.is_pinned(w) != on) {
                self.groups[g].tabs.pin(w, on);
            }
        }
        // Only those that changed are drawn again.
        (0..self.groups.len()).for_each(|g| self.render(g));
        self.save_session();
    }

    pub(super) fn sort(&mut self, g: usize, by: By, reversed: bool) {
        let gr = &self.groups[g];
        let key = |w: &Win| {
            let m = self.reg.get(*w);
            let (app, name) =
                m.map_or((String::new(), String::new()), |m| (stem(&m.exe).to_lowercase(), m.called().to_lowercase()));
            match by {
                By::Application => (0, app, name),
                By::Name => (0, name, app),
                By::Use => (gr.tabs.recent().iter().position(|r| r == w).unwrap_or(0), String::new(), String::new()),
            }
        };
        let mut order = gr.tabs.items().to_vec();
        order.sort_by_cached_key(key);
        if reversed {
            order.reverse();
        }
        if self.groups[g].tabs.set_order(&order) {
            self.render(g);
            self.save_session();
        }
    }

    pub(super) fn tint_tabs(&mut self, wins: &[Win], tint: Option<Tint>) {
        for &w in wins {
            if let Some(m) = self.reg.get(w).map(Member::marks) {
                self.reg.mark(w, &Marks { tint, ..m });
            }
        }
        (0..self.groups.len()).for_each(|g| self.render(g));
        self.save_session();
    }

    // --- Closing -------------------------------------------------------------------------------

    /// Tabs that `which` means, seen from the tab `w`.
    pub(super) fn meant(&self, which: Which, w: Win) -> Vec<Win> {
        if which == Which::Chosen {
            return self.chosen(w);
        }
        let Some(tabs) = self.group_of(w).map(|g| &self.groups[g].tabs) else { return Vec::new() };
        let at = tabs.position(w).unwrap_or(0);
        let app = |w: Win| self.reg.get(w).map(|m| m.exe.to_lowercase());
        let wanted = |(i, o): (usize, &Win)| match which {
            Which::Chosen => false,
            Which::Others => i != at,
            Which::Before => i < at,
            Which::After => i > at,
            Which::Application => app(*o) == app(w),
        };
        let meant = tabs.items().iter().enumerate().filter(|x| wanted(*x)).map(|x| *x.1);
        meant.filter(|&o| !tabs.is_pinned(o)).collect()
    }

    /// Asks windows to close, after one more question if there are many of them.
    pub(super) fn close_all(&mut self, wins: Vec<Win>) -> Option<Menu> {
        self.to_close = wins;
        if self.to_close.len() > MANY {
            return Some(Menu::Confirm);
        }
        self.close_now();
        None
    }

    /// Each application is asked as by its own close button: it may refuse, or offer to save. None is ever forced.
    pub(super) fn close_now(&mut self) {
        let mut asked = mem::take(&mut self.to_close);
        // One that already waits for an answer would only be asked twice.
        asked.retain(|&w| w.enabled() && self.close_window(w, Asked::Together));
        self.unselect();
        if !asked.is_empty() {
            self.to_close = asked;
            self.arm_shared(Shared::Asking, ASKING_MS);
        }
    }

    /// Several windows were asked to close: brings to the front the first one that is still there because it asks
    /// something. Looks only once.
    pub(super) fn show_question(&mut self) {
        let asked = mem::take(&mut self.to_close);
        let left: Vec<Win> =
            asked.into_iter().filter(|&w| self.reg.get(w).is_some() && w.visible() && !w.hung()).collect();
        let Some(&w) = left.iter().find(|w| !w.enabled()).or(left.first()) else { return };
        self.diary.note(&format!("{} window(s) still open after a request to close", left.len()));
        if let Some(g) = self.group_of(w) {
            self.select(g, w);
        }
    }

    // --- Going back through the tabs -----------------------------------------------------------

    /// One press: the tab used before this one. Pressed again with the keys still held: an older one.
    pub(super) fn recent_tab(&mut self, g: usize) {
        let w = self.groups[g].tabs.walk();
        self.select(g, w);
        self.arm_shared(Shared::Walk, WALK_MS);
    }

    /// The order of use changes only once the keys are released.
    pub(super) fn end_walk(&mut self) {
        if self.settings.shortcut(Id::LastTab).is_some_and(win::still_held) {
            return self.arm_shared(Shared::Walk, WALK_MS);
        }
        self.groups.iter_mut().for_each(|g| g.tabs.end_walk());
    }

    // --- Look ----------------------------------------------------------------------------------

    pub(super) fn change_look(&mut self, g: usize, change: impl FnOnce(&mut Look)) {
        let before = self.groups[g].look.clone();
        change(&mut self.groups[g].look);
        if self.groups[g].look == before {
            return;
        }
        if self.groups[g].look.on_top != before.on_top {
            self.level(g);
        }
        self.restance(g);
        self.render(g);
        self.save_session();
    }

    /// The bar takes the side and the size that its look and the settings give it. The group as a whole does not move:
    /// its windows gain or give back the difference.
    pub(super) fn restance(&mut self, g: usize) {
        let stance = self.settings.stance(&self.groups[g].look);
        let gr = &mut self.groups[g];
        if gr.group_close != self.settings.group_close {
            gr.group_close = self.settings.group_close;
            gr.drawn = None;
            gr.hover = None;
        }
        let old = mem::replace(&mut gr.stance, stance);
        if old == stance {
            return;
        }
        (gr.out, gr.hover, gr.first, gr.drawn) = (false, None, 0, None);
        let change = |frame: Rect| {
            let m = Monitor::at_rect(frame);
            old.edge(m.dpi).replaced_by(stance.edge(m.dpi), frame, m.work)
        };
        gr.frame = change(gr.frame);
        gr.settled = gr.frame;
        if let Some(x) = gr.maximized.as_mut() {
            x.before = change(x.before);
        }
        if let Some(d) = gr.docked.as_mut() {
            (d.cell, d.before) = (change(d.cell), change(d.before));
        }
        gr.tries = 0;
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Puts the windows of a group above those of the other applications, or back among them, as its look says. The journal
    /// first learns which ones were not: whatever happens, they do not stay there.
    pub(super) fn level(&mut self, g: usize) {
        let gr = &self.groups[g];
        // The one in use last: it stays above the others.
        let mut wins = gr.tabs.items().to_vec();
        wins.sort_by_key(|&w| w == gr.tabs.active());
        let (on, bar) = (gr.look.on_top, gr.bar);
        if on {
            let mut new = false;
            for e in self.journal.entries.iter_mut().filter(|e| wins.contains(&e.win)) {
                new |= !e.raised && !e.win.topmost();
                e.raised |= !e.win.topmost();
            }
            if new && self.journal.save(&journal_path()).is_err() {
                self.journal.entries.iter_mut().filter(|e| wins.contains(&e.win)).for_each(|e| e.raised = false);
                self.groups[g].look.on_top = false;
                return self.notify(tr!("groups.topmost-refused"));
            }
            for w in wins.into_iter().filter(|w| !w.topmost()) {
                w.set_topmost(true);
            }
            bar.set_topmost(true);
            self.groups[g].dividers.iter().for_each(|d| d.win.set_topmost(true));
        } else {
            let mut any = false;
            for w in wins {
                any |= self.lower(w);
            }
            if !any {
                return;
            }
            bar.set_topmost(false);
            self.groups[g].dividers.iter().for_each(|d| d.win.set_topmost(false));
        }
        self.refresh(g);
    }

    /// Takes back among the ordinary windows one that TabSpace had put above them. True if it had.
    pub(super) fn lower(&mut self, w: Win) -> bool {
        let Some(e) = self.journal.entries.iter_mut().find(|e| e.win == w && e.raised) else { return false };
        e.raised = false;
        w.set_topmost(false);
        self.save_journal();
        true
    }
}
