//! Placement: the active window, the bar and the other tabs share one frame.

use super::panes::Lead;
use super::*;

/// Requests to a window that is maximized again and again, about one second apart.
const MOST_TRIES: u8 = 20;

/// DWM may still report the previous window placement after foreground and
/// even after a successful verification. Never extend this interval on a move.
#[derive(Debug, Clone, Copy)]
pub(super) struct Activation {
    win: Win,
    since: Instant,
    arranged: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Response {
    Follow,
    Wait,
    Verify,
}

/// A maximize or restore may briefly put another member in front.
#[derive(Debug)]
pub(super) struct ZoomFocus {
    tab: Win,
    since: Instant,
    retried: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum FocusDecision {
    Follow,
    Ignore,
    Refocus,
}

impl ZoomFocus {
    fn decide(&mut self, now: Instant, active: Win, event: Win, front: Win, user_input: bool) -> FocusDecision {
        if active != self.tab || now.duration_since(self.since) >= STALE || event == active {
            return FocusDecision::Follow;
        }
        // Never take focus back from another application on a late notification.
        if event != front {
            return FocusDecision::Ignore;
        }
        if user_input {
            return FocusDecision::Follow;
        }
        // Duplicate notifications can arrive before SetForegroundWindow takes effect.
        // Verification will accept the actual foreground when the original deadline expires.
        if self.retried {
            return FocusDecision::Ignore;
        }
        self.retried = true;
        FocusDecision::Refocus
    }
}

fn native_owner(max: Option<Maximized>, w: Win) -> bool {
    max.and_then(|m| m.owner) == Some(w)
}

#[test]
fn only_the_native_owner_is_expected_to_be_zoomed() {
    let normal = Rect::new(50, 80, 900, 760);
    let state = Some(Maximized { before: normal, owner: Some(Win(1)) });
    for tab in [Win(1), Win(2), Win(3), Win(1)] {
        assert_eq!(native_owner(state, tab), tab == Win(1));
        assert!(!native_owner(Some(Maximized { before: normal, owner: None }), tab));
    }
}
impl Activation {
    fn response(self, now: Instant, slot: Rect, reported: Rect, verifying: bool, native_change: bool) -> Response {
        if native_change || now.duration_since(self.since) >= STALE * 2 {
            Response::Follow
        } else if verifying || reported.close_to(slot, 1) {
            Response::Wait
        } else {
            Response::Verify
        }
    }
}
impl Group {
    pub(super) fn remember_zoom_focus(&mut self) {
        self.zoom_focus = Some(ZoomFocus { tab: self.tabs.active(), since: Instant::now(), retried: false });
    }

    pub(super) fn keep_zoom_focus(&mut self, event: Win) -> bool {
        let Some(guard) = &mut self.zoom_focus else { return false };
        let active = self.tabs.active();
        if guard.tab != active || guard.since.elapsed() >= STALE || self.minimized || self.away {
            self.zoom_focus = None;
            return false;
        }
        if event == active || self.tabs.position(event).is_none() {
            return false;
        }
        let front = win::foreground();
        let held = crate::platform::keyboard::held_now();
        // Leave dialogs, pane clicks and native task switching alone.
        let input = front != event || win::mouse_held() || held.alt || held.win;
        match guard.decide(Instant::now(), active, event, root_owner(front), input) {
            FocusDecision::Ignore => true,
            FocusDecision::Refocus if !active.minimized() && !active.hung() && active.activate() => true,
            _ => {
                self.zoom_focus = None;
                false
            }
        }
    }

    pub(super) fn protect_activation(&mut self) {
        self.zoom_focus = None;
        let win = self.tabs.active();
        self.activation = Some(Activation { win, since: Instant::now(), arranged: win.arranged() });
        self.tries = 0;
    }
}

impl App {
    /// Keep the current slot, not a second copy of the frame: a split or a
    /// custom snap may have been applied since the tab was selected.
    fn activation_owns_frame(&mut self, g: usize, v: Rect) -> bool {
        let gr = &self.groups[g];
        let Some(a) = gr.activation.filter(|_| !gr.adapting) else { return false };
        let active = gr.tabs.active();
        if a.since.elapsed() >= STALE * 2
            || active != a.win
            || gr.interactive
            || gr.landing.is_some()
            || gr.parked.is_some()
        {
            self.groups[g].activation = None;
            return false;
        }
        let owner = native_owner(gr.maximized, active);
        // Keep native maximize/restore and Windows snap transitions authoritative.
        let changed = active.zoomed() != owner || (!a.arranged && active.arranged()) || win::windows_key_down();
        match a.response(Instant::now(), gr.slot(active), v, gr.settling, changed) {
            Response::Follow => {
                self.groups[g].activation = None;
                false
            }
            Response::Wait => true,
            Response::Verify => {
                if !self.reg.rigid(active) {
                    self.arm(g, Timer::Verify, SETTLE_MS);
                }
                true
            }
        }
    }

    // --- Placement ---------------------------------------------------------------------------

    pub(super) fn select(&mut self, g: usize, w: Win) {
        self.groups[g].zoom_focus = None;
        if self.groups[g].away {
            // The user follows the group to its Space.
            self.reveal(w);
        }
        let before = self.groups[g].tabs.active();
        let switched = self.groups[g].activate(w);
        if switched || win::foreground() != w {
            self.pending = Some((w, Instant::now()));
        }
        self.fit_active(g);
        let (gr, slot) = (&self.groups[g], self.groups[g].slot(w));
        let out = gr.parked.is_some_and(|lead| lead != w) || self.reg.waits_out(w);
        if gr.minimized || w.minimized() {
            self.reg.bring_home(w);
            w.unminimize();
        } else if out || !self.reg.rigid(w) && w.visible_rect() != Some(slot) {
            w.place(self.reg.sized(w, slot), ZOrder::Keep);
            self.reg.set_home(w, None);
        }
        // Another tab than the chosen ones: they were chosen for nothing.
        if !self.selected.contains(w) {
            self.unselect();
        }
        let done = w.activate();
        self.groups[g].bar.allow_activation(false);
        if !done && win::foreground() != w {
            // Windows reserves the foreground for the program the user has just used. If it
            // refuses, the bar must not announce a tab that is not shown.
            self.pending = None;
            self.groups[g].activate(before);
        }
        if switched {
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
        self.refresh(g);
    }

    pub(super) fn step(&mut self, g: usize, s: Step) {
        let next = self.groups[g].tabs.neighbour(s, self.settings.ends);
        if next != root_owner(win::foreground()) {
            self.select(g, next);
        }
    }

    /// Start of a drag: the inactive windows, all covered by the active one, leave the screen.
    ///
    /// Each application moves its own window when it reads its messages, so no request can keep several of
    /// them together during a drag (see docs/BENCHMARKS.md). Off-screen, none can be seen trailing.
    pub(super) fn park(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        let lead = gr.tabs.active();
        if gr.parked.is_some() || gr.minimized || gr.fullscreen || gr.away {
            return;
        }
        gr.parked = Some(lead);
        // A frozen window does not move: its return is awaited by `settle`.
        // Moved by the pointer, a split group decides of every place itself: nothing to watch.
        let led = gr.split.is_some() && self.drag.is_some();
        gr.watch = (!lead.hung() && !led).then(|| watch::Watch::start(lead, self.control));
        let (screen, all) = (Monitor::at_rect(gr.frame).full, Monitor::all());
        for &w in gr.tabs.items().iter().filter(|&&w| !gr.shows(w) && !w.hung() && !w.minimized()) {
            if let Some(r) = w.rect() {
                w.send_out(parking_spot(r, screen, &all));
                self.stats.moves.requests += 1;
            }
        }
    }

    /// End of a drag: the inactive windows come back under the active one.
    pub(super) fn drop_group(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        if gr.interactive && (gr.frame.w() < gr.settled.w() || gr.frame.h() < gr.settled.h()) {
            // Retry resizable background windows once per shrink, never on a placement echo.
            gr.tries = 0;
            for &w in gr.tabs.items().iter().filter(|&&w| !gr.shows(w)) {
                self.reg.retry_resize(w);
            }
        }
        gr.interactive = false;
        self.follow(g);
        self.end_movement(g);
        self.settle(g);
        // Not before: on another density, Windows and the group may round a pane to sizes one pixel apart, and `settle`
        // would take this pixel for a new size.
        self.groups[g].grip = None;
        // `settle` may have to wait, for example for the user to release the Windows key.
        if self.groups[g].parked.is_some() {
            self.align(g);
        }
    }

    /// The bar was released: the active window goes to its last place, then the others come back under it.
    ///
    /// Never before: beside a slow or frozen application, they would show.
    pub(super) fn land(&mut self, g: usize) {
        let Some(l) = self.groups[g].landing else { return };
        let lead = self.groups[g].tabs.active();
        let there = match l.goal {
            Goal::Pointer if self.is_led(g) => self.carry.as_ref().is_none_or(Carry::arrived),
            Goal::Pointer => self.steer.as_mut().filter(|s| s.win == lead).is_none_or(Steer::arrived),
            Goal::Frame(f) => !lead.zoomed() && lead.visible_rect().is_none_or(|v| v.close_to(f, 1)),
            Goal::Maximized => lead.zoomed(),
        };
        // Back from a screen of another density, an application gives itself another size once it has arrived.
        if let Goal::Frame(f) = l.goal
            && !there
            && l.again < 2
            && !self.reg.rigid(lead)
            && lead.visible_rect().is_some_and(|v| (v.l - f.l).abs() <= 2 && (v.t - f.t).abs() <= 2)
        {
            lead.place(f, ZOrder::Keep);
            self.groups[g].landing = Some(Landing { again: l.again + 1, ..l });
        }
        if !there && !lead.hung() && l.since.elapsed() < LANDING {
            return self.arm(g, Timer::Settle, FOLLOW_MS);
        }
        self.steer = None;
        self.groups[g].landing = None;
        self.groups[g].landed = match l.goal {
            Goal::Frame(frame) if there && !Monitor::same_density() => {
                Some(Landed { win: lead, frame, at: Instant::now(), again: 0 })
            }
            _ => None,
        };
        if self.is_led(g) {
            self.end_movement(g);
            return self.settle_panes(g);
        }
        self.drop_group(g);
    }

    /// True if the active window, just back from a screen of another density, has given itself another size `v`: it is
    /// asked for the right one again. Taken for a choice of the user, that size would become the one of the group.
    fn outgrew(&mut self, g: usize, v: Rect) -> bool {
        let gr = &mut self.groups[g];
        let Some(l) = gr.landed.as_mut() else { return false };
        let lead = gr.tabs.active();
        let same_corner = (v.l - l.frame.l).abs() <= 2 && (v.t - l.frame.t).abs() <= 2;
        if lead != l.win || gr.interactive || lead.zoomed() || !same_corner || l.again > 3 || l.at.elapsed() > RETURNED
        {
            gr.landed = None;
            return false;
        }
        if v == l.frame || gr.settling && gr.frame == l.frame {
            return false;
        }
        l.again += 1;
        (gr.frame, gr.settled) = (l.frame, l.frame);
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
        true
    }

    /// The active application stops responding: Windows shows a copy of its window, which the user can move
    /// away. The windows behind must not appear.
    pub(super) fn on_freeze(&mut self, w: Win) {
        let Some(g) = self.group_of(w).filter(|&g| self.groups[g].tabs.active() == w && w.hung()) else { return };
        self.groups[g].froze = Some(Instant::now());
        if self.groups[g].maximized.is_none() {
            self.park(g);
        }
        self.arm(g, Timer::Settle, FROZEN_MS);
    }

    /// True if `w` came to the front only because Windows hid the frozen active window, or in the middle of its
    /// drag: nobody chose that tab.
    pub(super) fn windows_chose(&mut self, g: usize, w: Win) -> bool {
        let gr = &self.groups[g];
        let lead = gr.tabs.active();
        let held = gr.interactive || gr.landing.is_some() || gr.froze.is_some_and(|t| t.elapsed() < STALE);
        let so = w != lead && gr.parked == Some(lead) && lead.hung() && held;
        if so {
            self.arm(g, Timer::Settle, FROZEN_MS);
        }
        so
    }

    /// True while the inactive windows must stay out of sight: the active one is dragged, or frozen.
    fn holds_back(&self, g: usize) -> bool {
        let gr = &self.groups[g];
        let lead = gr.tabs.active();
        gr.parked == Some(lead) && (gr.interactive || gr.landing.is_some() || lead.hung())
    }

    /// The option of a single shadow was changed, or Windows is about to stop: the tabs leave the screens or come back.
    pub(super) fn shadows_changed(&mut self) {
        if self.ending || !self.waits_outside() {
            self.reg.bring_all_home();
        }
        if !self.ending {
            for g in 0..self.groups.len() {
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
        }
    }

    /// Puts all the windows of the group on its frame, under the bar.
    pub(super) fn align(&mut self, g: usize) {
        if self.groups[g].away {
            // Its frame, its tabs or its layout may change meanwhile: all is put in place when it comes back.
            return self.arm_shared(Shared::Local, SETTLE_MS);
        }
        if self.holds_back(g) {
            self.arm(g, Timer::Settle, FROZEN_MS);
            return self.refresh(g);
        }
        self.reshape(g);
        let gr = &mut self.groups[g];
        let (active, max) = (gr.tabs.active(), gr.maximized);
        if gr.minimized {
            return;
        }
        if active.zoomed() && !native_owner(max, active) {
            gr.unzooming = Some(active);
        }
        let lead = gr.parked.take();
        gr.watch = None;
        // Those that wait outside the screens leave only behind an active tab already in its place: nobody sees a hole.
        let covered = active.visible_rect().is_some_and(|v| v.close_to(gr.slot(active), 1)) && !active.minimized();
        let (gr, returning) = (&self.groups[g], self.groups[g].returning);
        for &w in gr.tabs.items() {
            // The request to leave may still be waiting in the application's queue: its present position
            // proves nothing. The request to come back is queued behind it, even if it does not respond.
            let (rests, waits) = (self.rests_out(g, w), self.reg.waits_out(w));
            let away = returning || lead.is_some_and(|lead| lead != w) || waits && !rests;
            if w.hung() && !away {
                continue;
            }
            // Borders are right only once the normal state is reached: `verify` will place it
            // later.
            if self.reg.going_down(w) {
                self.reg.unminimize(w);
                continue;
            }
            // Only the window that maximized the group may stay so.
            if w.zoomed() && (!native_owner(max, w) || gr.unzooming == Some(w)) {
                self.reg.unzoom(w);
                continue;
            }
            if rests && !waits && !covered && !away {
                continue;
            }
            let slot = self.resting_place(g, w);
            self.reg.set_home(w, rests.then(|| self.reg.sized(w, self.place_for(g, w))));
            if self.reg.rigid(w) && w.visible_rect().is_none() {
                continue;
            }
            let target = self.reg.sized(w, slot);
            if away || w.visible_rect() != Some(target) {
                w.place(target, if gr.shows(w) { ZOrder::Keep } else { ZOrder::Below(gr.floor()) });
            }
        }
        self.refresh(g);
    }

    /// Reacts to a movement of the active window: the bar and the other windows follow.
    pub(super) fn follow(&mut self, g: usize) {
        let active = self.groups[g].tabs.active();
        if active.minimized() || self.groups[g].minimized || self.groups[g].away {
            return;
        }
        let Some(v) = active.visible_rect() else { return };
        if self.comes_back(g, v) {
            return;
        }
        let full = active.fullscreen();
        if full != self.groups[g].fullscreen {
            self.groups[g].fullscreen = full;
            self.show_bar(g, !full);
        }
        if full {
            return;
        }
        if self.is_led(g) {
            // The pointer decides of the frame, and every window goes there.
            if self.groups[g].landing.is_some() {
                self.land(g);
            }
            return;
        }
        if self.still_unzooming(g, active) {
            return;
        }
        if self.reshape(g) {
            self.align(g);
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        self.clear_behind(g, v);
        if self.activation_owns_frame(g, v) {
            return;
        }
        if let Some((w, h)) = self.groups[g].regains.take().filter(|&s| s != (v.w(), v.h())) {
            active.place(Rect::new(v.l, v.t, v.l + w, v.t + h), ZOrder::Keep);
        }
        if self.outgrew(g, v) {
            return;
        }
        let mut owner = self.groups[g].maximized.and_then(|m| m.owner);
        if self.groups[g].interactive && owner == Some(active) && !active.zoomed() {
            // Dragging a maximized window by its title bar restores it.
            self.groups[g].maximized = None;
            owner = None;
        }
        if active.zoomed() != (owner == Some(active)) {
            return self.settle(g);
        }
        let rigid = self.reg.rigid(active);
        let gr = &self.groups[g];
        let (old, slot, shares) = (gr.frame, gr.slot(active), gr.split.clone());
        // Once maximized, the window goes through temporary positions and may overflow by one pixel
        // (Firefox): only `settle` decides the frame then.
        let still = (gr.settling && !gr.interactive)
            || owner == Some(active)
            || (gr.maximized.is_some() && v.close_to(slot, 1));
        let to = if still {
            old
        } else if rigid {
            old.offset(v.l - slot.l, v.t - slot.t)
        } else {
            self.frame_after(g, v)
        };
        let gr = &mut self.groups[g];
        gr.frame = to;
        let (now, floor, resized) = (gr.frame, gr.floor(), (gr.frame.w(), gr.frame.h()) != (old.w(), old.h()));
        if now != old || gr.split != shares {
            if gr.split.is_some() && gr.interactive {
                self.carry_on(g, Lead::Pane(active));
            } else if gr.parked.is_some() {
                // Nothing to bring along: `align` places the others at the end.
            } else if resized && gr.interactive {
                if !mem::replace(&mut gr.following, true) {
                    self.arm(g, Timer::Follow, FOLLOW_MS);
                }
            } else {
                for w in self.groups[g].tabs.items().to_vec() {
                    if w != active && !w.hung() && !self.reg.rigid(w) {
                        let z = if self.groups[g].shows(w) { ZOrder::Keep } else { ZOrder::Below(floor) };
                        w.place(self.resting_place(g, w), z);
                        if self.reg.waits_out(w) {
                            self.reg.set_home(w, Some(self.place_for(g, w)));
                        }
                        self.stats.moves.requests += 1;
                    }
                }
            }
            self.refresh(g);
        }
        if self.groups[g].landing.is_some() {
            return self.land(g);
        }
        if !self.groups[g].interactive && !self.groups[g].settling {
            self.arm(g, Timer::Settle, SETTLE_MS);
        }
    }

    /// The tab shown has just taken its place: a larger one, shown until now, must not be seen around it any longer.
    fn clear_behind(&mut self, g: usize, v: Rect) {
        let gr = &self.groups[g];
        let still =
            !gr.interactive && gr.landing.is_none() && gr.parked.is_none() && v.close_to(gr.slot(gr.tabs.active()), 1);
        let late =
            |w: &&Win| self.rests_out(g, **w) && !self.reg.waits_out(**w) && !w.hung() && !self.reg.going_down(**w);
        if still && self.keeps_sizes(g) && gr.tabs.items().iter().any(|w| late(&w)) {
            self.align(g);
        }
    }

    /// Asks a window to close, once it is back if it waits outside the screens. True if it is asked, or will be.
    pub(super) fn close_window(&mut self, w: Win, who: Asked) -> bool {
        let asked = self.reg.close(w, who);
        self.close_returned();
        asked
    }

    /// Asks those that are back on a screen to close, and looks again soon if others are on their way.
    fn close_returned(&mut self) {
        if self.reg.close_returned() {
            self.arm_shared(Shared::Closing, RETURN_MS);
        }
    }

    /// True if the active window, at `v`, is still outside the screens where it waited: the group does not go there.
    fn comes_back(&mut self, g: usize, v: Rect) -> bool {
        let out = self.waits_outside() && self.drag.is_none() && !self.groups[g].interactive && !Monitor::shows(v);
        if out {
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
        out
    }

    pub(super) fn still_unzooming(&mut self, g: usize, w: Win) -> bool {
        let waiting = self.groups[g].unzooming == Some(w);
        if waiting && !w.zoomed() {
            self.groups[g].unzooming = None;
        }
        waiting && w.zoomed()
    }

    /// End of a movement: maximizing, room for the bar, alignment.
    pub(super) fn settle(&mut self, g: usize) {
        if self.groups[g].away || self.groups[g].adapting {
            return;
        }
        if self.groups[g].landing.is_some() {
            return self.land(g);
        }
        let gr = &mut self.groups[g];
        let active = gr.tabs.active();
        if gr.parked.is_some() && !gr.interactive {
            if gr.parked == Some(active) && active.hung() {
                gr.watch = None;
                return self.arm(g, Timer::Settle, FROZEN_MS);
            }
            // It responds again, perhaps from another place: the group goes there.
            gr.froze = None;
            gr.settling = false;
            // Unless the drag has just maximized or restored it: `follow` would send that case back here, for ever.
            if active.zoomed() == gr.maximized.is_some_and(|m| m.owner == Some(active)) {
                self.follow(g);
            }
        }
        let gr = &self.groups[g];
        if gr.minimized || gr.interactive || active.minimized() || active.fullscreen() {
            return;
        }
        if self.still_unzooming(g, active) {
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        let snapped = active.arranged();
        if !active.zoomed() && win::windows_key_down() {
            // Win+← then ↑: moving the window between two keys would make Windows lose track. Not only once snapped: for
            // Win+← then →, Windows frees the window first, and moves it a few milliseconds later.
            return self.arm(g, Timer::Settle, SETTLE_MS);
        }
        if self.reshape(g) {
            self.align(g);
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        let Some(v) = active.visible_rect() else { return };
        if self.comes_back(g, v) || self.activation_owns_frame(g, v) {
            return;
        }
        if self.outgrew(g, v) {
            return;
        }
        // What the whole group takes when its active window is there.
        let v = match &self.groups[g] {
            gr if gr.split.is_none() => v,
            gr if gr.settling || active.zoomed() => gr.frame,
            _ => self.frame_after(g, v),
        };
        let gr = &self.groups[g];
        let m = Monitor::at_rect(v);
        let (bar, zoomed) = (gr.stance.edge(m.dpi), active.zoomed());
        let full = bar.inner(m.work);
        let mut leaving = None;
        let (maximized, frame) = match gr.maximized {
            None if zoomed => {
                let owner = Some(active).filter(|w| gr.split.is_none() && !self.reg.stubborn(*w));
                if owner.is_none() {
                    leaving = Some(active);
                    self.reg.unzoom(active);
                }
                // Maximized at the end of a drag, it comes back to where the drag started, as for a single window.
                (Some(Maximized { owner, before: gr.settled }), full)
            }
            // Another tab gets maximized while the group already is: the button is used to come
            // back.
            Some(x) if zoomed && x.owner != Some(active) => (None, x.before),
            Some(x) if zoomed => (Some(x), full),
            // Only the maximized tab knows how to come back; another tab, simply stretched, stays
            // stretched.
            Some(x) if x.owner != Some(active) && v.close_to(full, 1) => (Some(x), full),
            _ if self.reg.rigid(active) => (None, gr.frame),
            _ if gr.settling => (None, gr.frame),
            // Window just snapped: the bar fits inside the cell, without overflowing onto the next one.
            _ if snapped && bar.of(v) != bar.of(gr.settled) => (None, bar.inner(v)),
            _ => (None, bar.fit(v, m.work)),
        };
        let gr = &mut self.groups[g];
        gr.settled = frame;
        gr.unzooming = leaving;
        gr.maximized = maximized;
        gr.docked = gr.docked.filter(|d| d.cell.close_to(frame, 2));
        if mem::replace(&mut gr.frame, frame) != frame {
            gr.tries = 0;
        }
        if snapped {
            gr.snapped = Some(frame);
        }
        self.note_size(g);
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Puts back under the bar the tabs that stand above the active one: Windows may give the keyboard to a window
    /// without raising it, or a frozen application may wake up in front.
    pub(super) fn uncover(&self, g: usize) {
        let gr = &self.groups[g];
        let hidden = |w: &Win| gr.tabs.position(*w).is_some() && !gr.shows(*w);
        for w in win::above(gr.lowest()).filter(hidden).collect::<Vec<_>>() {
            w.stack_below(gr.floor());
        }
    }

    /// Checks the result once: some applications refuse a size or react to the DPI.
    pub(super) fn verify(&mut self, g: usize) {
        let gid = self.groups[g].id;
        self.sweep();
        let Some(g) = self.index(gid) else { return };
        let gr = &mut self.groups[g];
        gr.settling = false;
        if gr.minimized {
            return self.finish_minimizing(g);
        }
        // Checked now, the windows would be sent back to where they were before the screens changed.
        if gr.adapting {
            return;
        }
        if gr.away {
            return;
        }
        let lead = gr.tabs.active();
        if gr.landing.is_some() || gr.parked.is_some() && !gr.interactive {
            return self.settle(g);
        }
        if gr.interactive && self.drag.is_none() && !lead.in_move_loop() {
            // The end-of-drag event was lost.
            return self.drop_group(g);
        }
        if gr.interactive || gr.fullscreen {
            return;
        }
        if gr.tabs.items().iter().any(|&w| self.reg.put_down(w)) {
            // Called back now, it would show again under the eyes of the user, and its next return would be taken for
            // the effect of this request. Past this delay, nothing was announced: the group stays whole.
            if gr.tries < 4 {
                gr.tries += 1;
                let tries = gr.tries;
                return self.arm(g, Timer::Verify, SETTLE_MS << tries.min(3));
            }
            gr.tries = 0;
        }
        // The real foreground is the authority if an event was lost.
        let front = root_owner(win::foreground());
        // A placement check can run before the asynchronous foreground request completes.
        if self.pending.is_some_and(|(next, at)| next == lead && front != lead && at.elapsed() < STALE) {
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        let refocused = gr.keep_zoom_focus(front);
        if refocused {
            self.arm(g, Timer::Verify, SETTLE_MS);
        } else if gr.activate(front) {
            self.pending = None;
            self.fit_active(g);
        }
        self.reshape(g);
        // Looked at again: what comes before may take as long as the user needs to put a window down, and what follows
        // would call it back.
        if self.groups[g].tries < 4 && self.groups[g].tabs.items().iter().any(|&w| self.reg.put_down(w)) {
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        let gr = &self.groups[g];
        let frame = gr.frame;
        // Window, where it is, and where it should be.
        let off: Vec<(Win, Rect, Rect)> = gr
            .tabs
            .items()
            .iter()
            .filter(|w| !self.reg.rigid(**w) && !w.hung())
            .filter_map(|&w| Some((w, w.visible_rect()?, self.resting_place(g, w))))
            .filter(|(_, v, to)| !v.close_to(*to, 1))
            .collect();
        // A window that someone keeps maximized says nothing of the sizes it accepts.
        // Nor one that only stays on screen instead of waiting outside: its size is right.
        let sized = |o: &(Win, Rect, Rect)| !self.rests_out(g, o.0) || (o.1.w(), o.1.h()) != (o.2.w(), o.2.h());
        let refused: Vec<(Win, Rect, Rect)> = off.iter().copied().filter(|o| !o.0.zoomed() && sized(o)).collect();
        let gr = &mut self.groups[g];
        if let Some(m) = gr.maximized.as_mut()
            && let Some(w) = m.owner.take_if(|o| off.iter().any(|x| x.0 == *o))
        {
            self.reg.set_stubborn(w);
            gr.unzooming = Some(w);
            self.reg.unzoom(w);
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        if off.is_empty() {
            gr.tries = 0;
            self.raise_panes(g);
            self.refresh(g);
            self.uncover(g);
            self.note_size(g);
            self.save_session();
            return self.stack_heir(g);
        }
        gr.tries += 1;
        // (Within two pixels: Windows rounds the place of applications unaware of DPI.) At the right
        // place but with another size: the application answered, and refused the size. No use waiting
        // as for a slow application.
        let answered = off.iter().all(|(_, v, to)| (v.l - to.l).abs() <= 2 && (v.t - to.t).abs() <= 2);
        if answered && (2..4).contains(&gr.tries) {
            gr.tries = 4;
        }
        let tries = gr.tries;
        let refused = if tries == 4 && self.keeps_sizes(g) { self.yield_sizes(g, refused) } else { refused };
        let gr = &mut self.groups[g];
        // It will be given up too, but much later.
        let insist = refused.len() < off.len() && tries <= MOST_TRIES;
        match tries {
            // A slow application (suspended Calculator) needs more than half a second.
            1..=3 => {}
            // Same, for the part of the frame that a visible tab has: the others make room.
            4 if gr.split.is_some() => self.yield_to(g, &refused),
            // A minimum size larger than the frame: the whole group adapts to it.
            4 if gr.maximized.is_none() => {
                let w = refused.iter().map(|o| o.1.w()).fold(frame.w(), i32::max);
                let h = refused.iter().map(|o| o.1.h()).fold(frame.h(), i32::max);
                let m = Monitor::at_rect(frame);
                let grown = Rect::new(frame.l, frame.t, frame.l + w, frame.t + h);
                gr.landed = None;
                gr.frame = gr.stance.edge(m.dpi).slide(grown, m.work);
            }
            // Size capped by the application: stop insisting.
            5.. if gr.maximized.is_none() => {
                refused.iter().for_each(|o| self.reg.set_rigid(o.0));
                if !insist {
                    self.groups[g].tries = 0;
                    return self.refresh(g);
                }
            }
            6.. if !insist => {
                gr.unzooming = None;
                return self.refresh(g);
            }
            _ => {}
        }
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS << if answered { 1 } else { tries.min(3) });
    }

    /// The group is minimized: a slow or rushed application may still be on screen.
    fn finish_minimizing(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        let left: Vec<Win> = gr.tabs.items().iter().copied().filter(|w| !w.minimized()).collect();
        if left.is_empty() {
            gr.tries = 0;
            return;
        }
        gr.tries += 1;
        let tries = gr.tries;
        // A window that is on screen may have been brought back by the user a moment ago: Windows announces it
        // later. Insisting at once would minimize it again under their eyes.
        if tries == 1 {
            return self.arm(g, Timer::Verify, SETTLE_MS * 2);
        }
        for w in left {
            // A slow application has not obeyed yet: repeating the request is useless.
            if !self.reg.minimize(w) {
                continue;
            }
            let hung = if w.hung() { " (not responding)" } else { "" };
            let who = self.reg.get(w).map(Member::label).unwrap_or_default();
            self.diary.note(&format!("incomplete minimization, attempt {tries}: {who}{hung}"));
        }
        if tries < 6 {
            self.arm(g, Timer::Verify, SETTLE_MS << tries.min(3));
        }
    }

    /// The screens changed (connection, sleep, resolution, density).
    pub(super) fn on_display(&mut self) {
        self.diary.note("screens changed");
        self.mind_clock_tip();
        for g in 0..self.groups.len() {
            // Windows is repositioning the windows independently. A recent tab
            // activation must not put the active window back on the old screen.
            self.groups[g].activation = None;
            self.groups[g].adapting = true;
            self.arm(g, Timer::Display, DISPLAY_MS);
        }
    }

    /// Windows is done moving windows: the group settles on its active window.
    fn adapt_to_display(&mut self, g: usize) {
        self.groups[g].adapting = false;
        let gr = &self.groups[g];
        let active = gr.tabs.active();
        let Some(v) = active.visible_rect().filter(|_| !gr.minimized && !gr.fullscreen && !gr.away) else {
            return self.arm(g, Timer::Verify, SETTLE_MS);
        };
        // Windows moved each visible tab by itself: the group goes where the active one is.
        let slot = gr.slot(active);
        let v = if gr.split.is_some() { gr.frame.offset(v.l - slot.l, v.t - slot.t) } else { v };
        let m = Monitor::at_rect(v);
        let gr = &mut self.groups[g];
        let bar = gr.stance.edge(m.dpi);
        gr.frame = if gr.maximized.is_some() { bar.inner(m.work) } else { bar.fit(bring_into(v, m.work), m.work) };
        gr.settled = gr.frame;
        gr.interactive = false;
        gr.tries = 0;
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Moves a tab by one place in the bar.
    pub(super) fn shift(&mut self, g: usize, w: Win, s: Step) {
        let tabs = &mut self.groups[g].tabs;
        let to = tabs.position(tabs.neighbour(s, self.settings.ends)).unwrap_or(0);
        // From one end to the other, if the tabs go round.
        if tabs.nudge(w, s) || tabs.reorder(w, to) {
            self.render(g);
            self.save_session();
        }
    }

    /// A window chosen with Alt+Tab or the taskbar takes the frame of the group back.
    pub(super) fn follow_if_moved(&mut self, g: usize, w: Win) {
        let gr = &self.groups[g];
        // A minimized window has not moved: the user has just put it away.
        let away = gr.tabs.items().iter().any(|&w| self.reg.put_down(w));
        let displaced = self.reg.waits_out(w) || !self.reg.rigid(w) && w.visible_rect() != Some(gr.slot(w));
        if !away && !gr.away && !gr.fullscreen && displaced {
            self.align(g);
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
    }

    pub(super) fn on_timer(&mut self, id: usize) {
        // SAFETY: timer set by `arm` on this window.
        unsafe { KillTimer(self.control.hwnd(), id) };
        match id {
            x if x == Shared::Loose as usize => return self.check_loose(),
            x if x == Shared::Preview as usize => return self.preview(),
            x if x == Shared::Active as usize => return self.save_session_for_good(),
            x if x == Shared::Space as usize => return self.check_spaces(),
            x if x == Shared::Front as usize => return self.check_front(),
            x if x == Shared::Overview as usize => return self.refresh_overview(),
            x if x == Shared::Tip as usize => return self.tip = None,
            x if x == Shared::Snap as usize => return self.snap_timer(),
            x if x == Shared::Exchange as usize => return self.advance_exchange(),
            x if x == Shared::Slide as usize => return self.advance_slide(),
            x if x == Shared::Frame as usize => return self.animate_overview(),
            x if x == Shared::Spring as usize => return self.overview_spring(),
            x if x == Shared::Restore as usize => return self.step_restoration(),
            x if x == Shared::Rules as usize => return self.apply_rules(),
            x if x == Shared::Reveal as usize => return self.reveal_bar(),
            x if x == Shared::Fold as usize => return self.fold_bars(),
            x if x == Shared::Walk as usize => return self.end_walk(),
            x if x == Shared::Asking as usize => return self.show_question(),
            x if x == Shared::Launch as usize => return self.step_launches(),
            x if x == Shared::Rest as usize => return self.carried_rested(),
            x if x == Shared::Switch as usize => return self.step_switcher(),
            x if x == Shared::Zone as usize => return self.zone_rested(),
            x if x == Shared::Local as usize => return self.check_local(),
            x if x == Shared::Screens as usize => return self.screens_changed(),
            x if x == Shared::Full as usize => return self.check_full(),
            x if x == Shared::Closing as usize => return self.close_returned(),
            x if x == Shared::Hint as usize => return self.hint = None,
            x if x == Shared::Resources as usize => return self.resources_timer(),
            _ => {}
        }
        let Some(g) = self.index((id >> 2) as u32) else { return };
        match id & 3 {
            x if x == Timer::Settle as usize => {
                self.settle(g);
                // `settle` may have nothing to decide (minimized, full screen): the others come back all the same.
                if self.groups.get(g).is_some_and(|gr| gr.parked.is_some() && !gr.interactive && !gr.adapting) {
                    self.align(g);
                }
            }
            x if x == Timer::Verify as usize => self.verify(g),
            x if x == Timer::Display as usize => self.adapt_to_display(g),
            _ => {
                self.groups[g].following = false;
                self.align(g);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_preserves_the_tab_without_fighting_user_selection() {
        use FocusDecision::*;
        let start = Instant::now();
        let (a, b, outside) = (Win(1), Win(2), Win(3));
        for (tab, other) in [(a, b), (b, a)] {
            let mut guard = ZoomFocus { tab, since: start, retried: false };
            assert_eq!(guard.decide(start, tab, other, outside, false), Ignore);
            assert_eq!(guard.decide(start, tab, other, tab, false), Ignore);
            assert_eq!(guard.decide(start, tab, tab, tab, false), Follow);
            assert_eq!(guard.decide(start, tab, other, other, true), Follow);
            assert_eq!(guard.decide(start, other, tab, tab, false), Follow);
            assert_eq!(guard.decide(start + STALE, tab, other, other, false), Follow);
            assert_eq!(guard.decide(start, tab, other, other, false), Refocus);
            assert_eq!(guard.decide(start, tab, other, other, false), Ignore);
            assert_eq!(guard.decide(start, tab, other, other, true), Follow);
            assert_eq!(guard.decide(start + STALE, tab, other, other, false), Follow);
        }
    }

    #[test]
    fn activation_rechecks_old_bounds_even_after_the_first_success() {
        let since = Instant::now();
        let a = Activation { win: Win(1), since, arranged: false };
        let old = Rect::new(40, 70, 840, 650);
        // Hand-stretched window, second pane, negative-coordinate custom zone.
        for slot in [Rect::new(0, 34, 1920, 1040), Rect::new(961, 34, 1920, 1040), Rect::new(-1880, 52, -920, 1000)] {
            assert_eq!(a.response(since, slot, old, true, false), Response::Wait);
            assert_eq!(a.response(since, slot, slot, false, false), Response::Wait);
            assert_eq!(a.response(since + STALE, slot, old, false, false), Response::Verify);
            assert_eq!(a.response(since + STALE, slot, slot.offset(1, 0), false, false), Response::Wait);
            assert_eq!(a.response(since + STALE * 2, slot, old, false, false), Response::Follow);
            assert_eq!(a.response(since, slot, old, true, true), Response::Follow);
        }
    }
}
