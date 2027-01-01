//! Drag and drop: a tab, a whole group or a window outside any group, let go on a bar or anywhere else.
//!
//! Nothing is decided before the button is released: until then a dragged tab stays in its group, and only a card and
//! an insertion mark show what would happen. Escape, a right click or an application that closes leaves everything as
//! it was.

use super::*;
use panes::Zone;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

/// Movement below which a press is a click, in logical pixels.
const SLACK: i32 = 6;
/// Part of a window, from its top, where a tab can be dropped to form a group with it.
const TITLE: i32 = 36;
/// Identifier of the Escape key, taken only while something is dragged or chosen.
pub(super) const ESCAPE: usize = 7;

/// What a release would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    /// Bar of group `g`, at gap `at`, in the stack that has the place `into` among those of the group.
    Bar {
        g: usize,
        at: usize,
        into: Option<usize>,
    },
    /// Title bar of a window outside any group.
    Title(Win),
    Nowhere,
}

/// Window outside any group, dragged by its own title bar.
#[derive(Debug)]
pub(super) struct Guest {
    win: Win,
    from: Rect,
    moves: HWINEVENTHOOK,
}

impl Drop for Guest {
    fn drop(&mut self) {
        // SAFETY: hook set by `guest_starts` on this thread, removed only once.
        unsafe { UnhookWinEvent(self.moves) };
    }
}

/// True if a window went from `a` to `b` by being moved, not resized, and really ended elsewhere.
pub(super) fn moved(a: Rect, b: Rect) -> bool {
    let same_size = (a.w(), a.h()) == (b.w(), b.h());
    a != b && (same_size || Monitor::at_rect(a).dpi != Monitor::at_rect(b).dpi)
}

impl App {
    pub(super) fn target_at(&self, (x, y): (i32, i32), skip: &[Win]) -> Target {
        let Some(top) = win::top_at(x, y, skip) else { return Target::Nowhere };
        if let Some(g) = self.groups.iter().position(|g| g.bar == top && g.bar_shown) {
            let bar = top.rect().unwrap_or_default();
            let gr = &self.groups[g];
            let (at, into) = gr.layout().spot_at((x - bar.l, y - bar.t), &gr.folds(), &[]);
            return Target::Bar { g, at, into };
        }
        let title = top.visible_rect().is_some_and(|v| y < v.t + scale(TITLE, Monitor::at_rect(v).dpi));
        if title && self.group_of(top).is_none() && top.is_application() && !top.hung() && self.welcomes(top) {
            return Target::Title(top);
        }
        Target::Nowhere
    }

    /// Shows where `w`, or the whole group it leads, would be inserted. The dragged window often covers the mark in the
    /// bar: a small card says the same thing beside the pointer.
    fn announce(&mut self, w: Win, target: Target) {
        self.hint(target);
        let Target::Bar { g, at, into } = target else {
            self.card = None;
            return;
        };
        if let Some(name) = self.stack_at(g, into) {
            return self.carry(w, tr!("drag.into-stack", stack = name), win::cursor(), Picture::None);
        }
        let before = at.checked_sub(1).and_then(|i| self.groups[g].tabs.items().get(i)).and_then(|&w| self.reg.get(w));
        let place = before.map_or_else(|| "first".into(), |m| ui_tr!("drag.after", tab = m.called()));
        self.carry(
            w,
            tr!("drag.into", group = bidi::name(&self.label(g)), place = place),
            win::cursor(),
            Picture::None,
        );
    }

    /// Name of the stack that a drop aims at.
    fn stack_at(&self, g: usize, into: Option<usize>) -> Option<String> {
        self.groups[g].tabs.stacks().get(into?).map(|s| self.stack_label(g, s))
    }

    /// Shows where a drop would insert something, in the bar of one group at most.
    pub(super) fn hint(&mut self, target: Target) {
        for g in 0..self.groups.len() {
            let mark = match target {
                Target::Bar { g: t, at, into } if t == g => Some((at, into)),
                _ => None,
            };
            if self.groups[g].mark != mark {
                self.groups[g].mark = mark;
                self.render(g);
            }
        }
    }

    pub(super) fn start_drag(&mut self, drag: Drag) {
        self.clear_slide();
        self.drag = Some(drag);
        // SAFETY: window of this thread; it receives the mouse until the release.
        unsafe { SetCapture(self.control.hwnd()) };
    }

    /// The keyboard belongs to the application in front, so Escape is borrowed from it while something is dragged or
    /// chosen, and given back at once.
    pub(super) fn borrow_escape(&mut self) {
        let dragged = match self.drag {
            Some(Drag::Tab { moving, .. }) => moving,
            Some(Drag::Group { gid, .. }) => self.index(gid).is_some_and(|g| self.groups[g].interactive),
            Some(Drag::Separator { .. }) => true,
            None => false,
        };
        let elsewhere = self.menu_open || self.overview.is_some() || self.rename.is_some();
        let wanted = dragged || !self.selected.is_empty() && !elsewhere;
        if mem::replace(&mut self.escape, wanted) == wanted {
            return;
        }
        // SAFETY: calls without pointer on our window. Already taken by a program: the right button still cancels.
        unsafe {
            if wanted {
                RegisterHotKey(self.control.hwnd(), ESCAPE as i32, MOD_NOREPEAT, VK_ESCAPE.into());
            } else {
                UnregisterHotKey(self.control.hwnd(), ESCAPE as i32);
            }
        }
    }

    /// Ends the drag in progress without doing anything else.
    pub(super) fn stop_drag(&mut self) -> Option<Drag> {
        let drag = self.drag.take()?;
        if self.slide.as_ref().is_some_and(|s| !s.releasing) {
            self.clear_slide();
        }
        // SAFETY: call without argument, without effect if the mouse was already given back.
        unsafe { ReleaseCapture() };
        self.card = None;
        self.dock = None;
        self.zone = None;
        self.hint(Target::Nowhere);
        Some(drag)
    }

    /// Everything goes back to where it was when the button was pressed.
    pub(super) fn cancel_drag(&mut self) {
        match self.stop_drag() {
            Some(Drag::Tab { gid, .. }) => {
                if let Some(g) = self.index(gid) {
                    self.order_as_before(g);
                }
            }
            Some(Drag::Group { gid, home, .. }) => self.go_home(gid, &home),
            Some(Drag::Separator { gid, .. }) => {
                let home = self.slid.take();
                self.drop_separator(gid, home);
            }
            None => {}
        }
    }

    /// The tabs take back the order and the stacks they had when the button was pressed.
    fn order_as_before(&mut self, g: usize) {
        if let Some(was) = &self.order
            && self.groups[g].tabs.arrange_as(was)
        {
            self.render(g);
        }
    }

    /// A window is about to leave its group by itself: a drag of its tab has no object any more.
    pub(super) fn forget_dragged(&mut self, w: Win) {
        if matches!(self.drag, Some(Drag::Tab { win, .. }) if win == w) {
            self.stop_drag();
        }
    }

    pub(super) fn on_captured(&mut self, m: u32, at: (i32, i32)) {
        match (m, self.drag) {
            (_, None) => {}
            (WM_MOUSEMOVE, Some(Drag::Tab { .. })) => self.drag_tab(at),
            (WM_MOUSEMOVE, Some(Drag::Group { .. })) => self.drag_group(at),
            (WM_MOUSEMOVE, Some(Drag::Separator { .. })) => self.drag_separator(at),
            (WM_LBUTTONUP, Some(Drag::Separator { gid, .. })) => {
                self.drag_separator(at);
                // The last move may have ended the drag.
                if self.stop_drag().is_some() {
                    self.drop_separator(gid, None);
                }
            }
            (WM_LBUTTONUP, Some(Drag::Tab { .. })) => self.drop_tab(at),
            (WM_LBUTTONUP, Some(Drag::Group { gid, x, y, from, home })) => {
                if self.index(gid).is_some_and(|g| self.groups[g].split.is_some()) {
                    // The last move may not have been seen yet.
                    self.drag_group(at);
                }
                let target = self.under_group(gid, at);
                let edge = self.index(gid).and_then(|g| self.dock_at(g, at));
                self.stop_drag();
                match (target, edge) {
                    (Target::Bar { g, at, .. }, _) => self.merge(gid, self.groups[g].id, at),
                    (_, Some(edge)) => self.dock(gid, edge, &home),
                    _ => self.let_go(gid, (from.l + at.0 - x, from.t + at.1 - y)),
                }
            }
            (WM_CAPTURECHANGED, Some(Drag::Group { gid, x, y, from, .. })) => {
                // Taken away by Windows, not by the user: the group stays where it is.
                self.stop_drag();
                self.let_go(gid, (from.l + at.0 - x, from.t + at.1 - y));
            }
            _ => self.cancel_drag(),
        }
    }

    // --- Tab ----------------------------------------------------------------------------------

    fn drag_tab(&mut self, at: (i32, i32)) {
        let Some(Drag::Tab { gid, win, stack, x, y, moving, again, .. }) = self.drag else { return };
        let Some(g) = self.index(gid).filter(|&g| self.groups[g].tabs.position(win).is_some()) else {
            self.stop_drag();
            return;
        };
        let (strip, dpi) = self.groups[g].strip();
        let slack = scale(SLACK, dpi);
        if !moving && (at.0 - x).abs() <= slack && (at.1 - y).abs() <= slack {
            return;
        }
        let Some(bar) = self.groups[g].bar.rect() else { return };
        // The tab leaves its bar only when pulled well away from it, or once over another one.
        let (strip, across) = (strip.offset(bar.l, bar.t), scale(36, dpi));
        let (dx, dy) = if self.groups[g].stance.side.vertical() { (across, 2 * across) } else { (2 * across, across) };
        let near = Rect::new(strip.l - dx, strip.t - dy, strip.r + dx, strip.b + dy);
        let target = self.target_at(at, &[]);
        let out = !near.contains(at.0, at.1) || matches!(target, Target::Bar { g: t, .. } if t != g);
        self.drag = Some(Drag::Tab { gid, win, stack, x, y, moving: true, out, again });
        let held = self.in_hand(g, win, stack);
        if !out {
            self.card = None;
            self.leave_zone(g);
            self.hint(Target::Nowhere);
            self.reorder_drag(g, win, &held, (x - bar.l, y - bar.t), (at.0 - bar.l, at.1 - bar.t));
            return;
        }
        let target = match target {
            Target::Bar { g: t, .. } if t == g => Target::Nowhere,
            // A stack never goes inside another one.
            Target::Bar { g, at, .. } if stack.is_some() => {
                Target::Bar { g, at: self.groups[g].tabs.outside(at), into: None }
            }
            t => t,
        };
        if let Target::Bar { g: t, .. } = target {
            // Nothing can be aimed at in a hidden bar.
            self.unfold(t);
        }
        self.hint(target);
        self.clear_slide();
        // Its place in this bar is its own until the release.
        self.order_as_before(g);
        let beside = if target == Target::Nowhere && held.len() == 1 { self.aim_zone(g, win, at) } else { None };
        if beside.is_none() {
            self.preview_pane(g, None);
        }
        if target != Target::Nowhere || held.len() > 1 {
            self.zone = None;
        }
        let note = match (target, held.len()) {
            _ if beside.is_some() => beside.unwrap_or_default().into(),
            (Target::Bar { g, into: into @ Some(_), .. }, _) => {
                tr!("drag.into-stack", stack = self.stack_at(g, into).unwrap_or_default())
            }
            (Target::Bar { g, .. }, 1) => ui_tr!("drag.move-to", space = self.label(g)),
            (Target::Bar { g, .. }, n) => ui_trn!("drag.move-many-to", n, space = self.label(g)),
            (Target::Title(w), _) => ui_tr!("drag.new-group-with", window = app_name(w)),
            (Target::Nowhere, 1) => tr!("drag.separate-window").into(),
            (Target::Nowhere, n) if n == self.groups[g].tabs.len() => tr!("drag.whole-group").into(),
            (Target::Nowhere, n) => ui_trn!("drag.new-group-of", n),
        };
        self.carry(win, note, at, Picture::Live);
    }

    /// Keeps the card of the dragged tab beside the pointer.
    pub(super) fn carry(&mut self, w: Win, note: String, (x, y): (i32, i32), picture: Picture) {
        let dpi = Monitor::at_point(x, y).dpi;
        if self.card.as_ref().is_none_or(|c| !c.shows(w, &note, dpi)) {
            let (icon, title) = match self.reg.get(w) {
                Some(m) => (m.icon.as_ref(), m.called().to_owned()),
                None => (None, app_name(w)),
            };
            // The old one goes only once the new one is there.
            self.card = Some(Card::new(w, (icon, &title), &note, dpi, self.theme, picture));
        }
        if let Some(c) = &self.card {
            c.place(x + scale(14, dpi), y + scale(18, dpi));
        }
    }

    fn drop_tab(&mut self, at: (i32, i32)) {
        // The last move may not have been seen yet.
        self.drag_tab(at);
        self.release_slide();
        let zone = self.zone.take();
        let Some(Drag::Tab { gid, win, stack, x, moving, out, again, .. }) = self.stop_drag() else { return };
        if let Some(id) = stack.filter(|_| !moving) {
            if let Some(g) = self.index(gid) {
                self.fold_stack(g, id);
            }
            return;
        }
        if !moving {
            // A click after all, not the start of a drag of all the chosen tabs.
            self.unselect();
            if again {
                self.rename_tab(win);
            }
            return;
        }
        if !out {
            return self.save_session();
        }
        let Some(from) = self.index(gid) else { return };
        let held = self.in_hand(from, win, stack);
        self.unselect();
        match self.target_at(at, &[]) {
            Target::Bar { g, at, into } => {
                let tabs = &self.groups[g].tabs;
                let into = into.filter(|_| stack.is_none()).and_then(|k| tabs.stacks().get(k)).map(|s| s.id);
                self.transfer_into(&held, self.groups[g].id, at, into);
            }
            Target::Title(w) => self.pair(w, &held, win),
            Target::Nowhere if zone.as_ref().is_some_and(Zone::is_offered) => self.drop_in_zone(gid, win, zone),
            Target::Nowhere if held.len() > 1 => self.pull_away(gid, &held, win, at),
            Target::Nowhere => {
                let Some(g) = self.index(gid) else { return };
                let (bar, frame) = (scale(36, self.groups[g].monitor().dpi), self.groups[g].frame);
                self.set_apart(
                    win,
                    |size, m| {
                        // Held by the same part of its title bar as the tab was of the bar.
                        let grip = i64::from(x - frame.l) * i64::from(size.0) / i64::from(frame.w().max(1));
                        under_pointer(at, size, (grip as i32, bar / 2), m.work)
                    },
                    Monitor::at_point(at.0, at.1),
                );
            }
        }
    }

    // --- Group --------------------------------------------------------------------------------

    /// What is under the pointer, apart from the dragged group itself.
    fn under_group(&self, gid: u32, at: (i32, i32)) -> Target {
        let Some(g) = self.index(gid).filter(|&g| self.groups.len() > 1 && self.groups[g].interactive) else {
            return Target::Nowhere;
        };
        let mut own = self.groups[g].tabs.items().to_vec();
        own.push(self.groups[g].bar);
        own.extend(self.groups[g].dividers.iter().map(|d| d.win));
        match self.target_at(at, &own) {
            // A group goes between two stacks, never into one.
            Target::Bar { g, at, .. } => Target::Bar { g, at: self.groups[g].tabs.outside(at), into: None },
            _ => Target::Nowhere,
        }
    }

    fn drag_group(&mut self, at: (i32, i32)) {
        let Some(Drag::Group { gid, mut x, mut y, mut from, home }) = self.drag else { return };
        let Some(g) = self.index(gid) else {
            self.stop_drag();
            return;
        };
        let slack = scale(SLACK, self.groups[g].monitor().dpi) / 2;
        let still = (at.0 - x).abs() <= slack && (at.1 - y).abs() <= slack;
        let starts = !self.groups[g].interactive;
        if still && starts {
            return;
        }
        self.empty_press = None;
        self.groups[g].activation = None;
        self.groups[g].interactive = true;
        self.groups[g].settling = false;
        self.park(g);
        if starts {
            let own = self.lift(g, (x, y), at, &home);
            if own != from {
                ((x, y), from) = (at, own);
                self.drag = Some(Drag::Group { gid, x, y, from, home });
            }
        }
        if self.groups[g].split.is_some() {
            let wanted = from.offset(at.0 - x, at.1 - y);
            let to = self.drag_panes(g, (x, y), at, wanted);
            if to != wanted {
                self.drag = Some(Drag::Group { gid, x: at.0, y: at.1, from: to, home });
            }
            return self.show_targets(g, at);
        }
        // Only the active window is told. The bar follows what it really does, so that the two never come
        // apart, even if the application is slow.
        let active = self.groups[g].tabs.active();
        if self.steer.as_ref().is_none_or(|s| s.win != active) {
            self.steer = Steer::new(active);
        }
        if let Some(s) = self.steer.as_mut() {
            self.stats.moves.requests += u64::from(s.aim((from.l + at.0 - x, from.t + at.1 - y)));
        }
        self.show_targets(g, at);
    }

    /// Shows what would happen if the dragged group were released now.
    fn show_targets(&mut self, g: usize, at: (i32, i32)) {
        let (gid, active) = (self.groups[g].id, self.groups[g].tabs.active());
        let target = self.under_group(gid, at);
        self.announce(active, target);
        let edge = if target == Target::Nowhere { self.dock_at(g, at) } else { None };
        self.preview_dock(g, edge);
    }

    /// The bar was released: the group goes to its last place.
    fn let_go(&mut self, gid: u32, to: (i32, i32)) {
        if let Some(g) = self.index(gid).filter(|&g| self.groups[g].interactive) {
            if let Some(s) = self.steer.as_mut() {
                s.finish(to);
            }
            self.release_to(g, Goal::Pointer);
        }
    }

    /// A group is dragged by the title bar of its active window: shows the bar under the pointer, if any.
    pub(super) fn hint_for_group(&mut self, g: usize) {
        if self.drag.is_none() && self.groups.len() > 1 {
            self.announce(self.groups[g].tabs.active(), self.under_group(self.groups[g].id, win::cursor()));
        }
    }

    /// End of a drag by the title bar. True if the group was dropped on another one, and is now part of it.
    pub(super) fn dropped_by_title(&mut self, g: usize, w: Win) -> bool {
        let (gid, from) = (self.groups[g].id, self.groups[g].slot_in(w, self.groups[g].settled));
        let target = self.under_group(gid, win::cursor());
        self.announce(w, Target::Nowhere);
        // Escape brings the window back to where it was; at the edge of the screen, Windows snaps it.
        let kept = w.zoomed() || w.arranged() || w.visible_rect().is_none_or(|v| !moved(from, v));
        match target {
            Target::Bar { g, at, .. } if !kept => {
                self.merge(gid, self.groups[g].id, at);
                true
            }
            _ => false,
        }
    }

    // --- Window outside any group ----------------------------------------------------------------

    /// A window outside any group starts being moved by the user.
    pub(super) fn guest_starts(&mut self, w: Win) {
        self.guest = None;
        if !self.groups.is_empty()
            && w.is_application()
            && self.welcomes(w)
            && let Some(from) = w.visible_rect()
        {
            let (pid, tid) = w.owner_ids();
            let moves = hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, pid, tid);
            self.guest = Some(Guest { win: w, from, moves });
        }
    }
    pub(super) fn guest_moves(&mut self, w: Win) {
        if self.guest.as_ref().is_some_and(|g| g.win == w) {
            self.announce(w, self.target_at(win::cursor(), &[w]));
        }
    }
    pub(super) fn guest_ends(&mut self, w: Win) {
        let Some(guest) = self.guest.take().filter(|g| g.win == w) else { return };
        self.announce(w, Target::Nowhere);
        // Resized, snapped, maximized or brought back by Escape: the user did not drop it here.
        let kept = w.zoomed() || w.arranged() || w.visible_rect().is_none_or(|v| !moved(guest.from, v));
        if let Target::Bar { g, at, into } = self.target_at(win::cursor(), &[w])
            && !kept
        {
            let (gid, stack) =
                (self.groups[g].id, into.and_then(|k| self.groups[g].tabs.stacks().get(k)).map(|s| s.id));
            self.join_at(g, w, at);
            if let Some((g, id)) = self.index(gid).zip(stack) {
                self.change_stacks(g, |tabs| tabs.enlist(&[w], id));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_move_counts_as_a_drop() {
        let a = Rect::new(100, 100, 500, 400);
        assert!(!moved(a, a), "brought back by Escape");
        assert!(moved(a, a.offset(30, -20)));
        assert!(!moved(a, Rect { b: 460, ..a }), "resized");
    }
}
