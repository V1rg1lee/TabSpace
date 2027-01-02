//! Option: each tab keeps its own size. The group then takes the size of the tab that is shown, and the corner of the group
//! where its tabs begin stays where it is: the next tab is still under the pointer.
//!
//! A large window would stick out from behind a small one, so the tabs that are not shown always wait outside the screens,
//! as with a single shadow. Filling the screen, a half of it or a zone, and shown side by side, all the tabs share one
//! frame, as without the option.

#![forbid(unsafe_code)]

use super::*;
use crate::model::look::Extent;
use crate::model::text::Direction;

/// What the frame of the group was made for.
#[derive(Debug, Clone, Copy)]
pub(super) struct Fitted {
    win: Win,
    frame: Rect,
    /// Corner asked for. Near an edge of the screen, a large window does not stay there, but the next one comes back to it.
    corner: (i32, i32),
}

const fn size_of(r: Rect) -> (i32, i32) {
    (r.w(), r.h())
}

fn rtl() -> bool {
    Direction::current() == Direction::Rtl
}

impl Group {
    /// Corner that the next tab is placed on.
    fn corner(&self) -> (i32, i32) {
        let edge = self.stance.edge(self.monitor().dpi);
        self.fitted.filter(|f| f.frame == self.frame).map_or_else(|| edge.corner(self.frame, rtl()), |f| f.corner)
    }
}

impl App {
    /// True if the tabs that are not shown wait outside the screens.
    pub(super) const fn waits_outside(&self) -> bool {
        self.settings.one_shadow || self.settings.own_sizes
    }

    /// True if each tab of group `g` has its own size now.
    pub(super) fn keeps_sizes(&self, g: usize) -> bool {
        let gr = &self.groups[g];
        let filled = gr.docked.map(|d| d.cell).into_iter().chain(gr.snapped).any(|cell| cell.close_to(gr.frame, 2));
        self.settings.own_sizes && gr.split.is_none() && gr.maximized.is_none() && !gr.fullscreen && !filled
    }

    /// Size of a tab on the screen of its group: the one it had there, or the one it had before it joined.
    fn size_in(&self, g: usize, w: Win) -> (i32, i32) {
        let gr = &self.groups[g];
        let m = gr.monitor();
        if let Some(v) = w.visible_rect().filter(|_| self.reg.rigid(w)) {
            return size_of(v);
        }
        let known = self.reg.get(w).and_then(|t| t.size).map(|s| s.at(m.dpi));
        let (x, y) = known.unwrap_or_else(|| self.own_size(w, m, gr.frame));
        let (least, most) = (self.reg.least(w), gr.stance.edge(m.dpi).inner(m.work));
        (x.max(least.0).min(most.w()), y.max(least.1).min(most.h()))
    }

    /// Where a tab is, or would be, at its own size.
    pub(super) fn own_place(&self, g: usize, w: Win) -> Rect {
        let gr = &self.groups[g];
        let m = gr.monitor();
        let edge = gr.stance.edge(m.dpi);
        // A group that the user left across an edge of the screen stays across it.
        let room = edge.inner(m.work).with(gr.frame);
        bring_into(edge.from_corner(gr.corner(), self.size_in(g, w), rtl()), room)
    }

    /// `before`, frame that group `g` takes back, at the size of the tab shown now.
    pub(super) fn freed(&self, g: usize, before: Rect) -> Rect {
        let gr = &self.groups[g];
        if !self.settings.own_sizes || gr.split.is_some() {
            return before;
        }
        let (w, h) = self.size_in(g, gr.tabs.active());
        Rect::new(before.l, before.t, before.l + w, before.t + h)
    }

    /// Another tab is shown: the group takes its size. True if the frame changed.
    pub(super) fn reshape(&mut self, g: usize) -> bool {
        let gr = &mut self.groups[g];
        if gr.split.is_some() {
            gr.fitted = None;
            return false;
        }
        let w = gr.tabs.active();
        let busy = gr.interactive || gr.landing.is_some() || gr.away || gr.minimized || gr.adapting;
        if busy || gr.fitted.is_some_and(|f| f.win == w) || !self.keeps_sizes(g) {
            return false;
        }
        let (frame, corner) = (self.own_place(g, w), self.groups[g].corner());
        let gr = &mut self.groups[g];
        let changed = gr.frame != frame;
        (gr.frame, gr.settled, gr.tries) = (frame, frame, 0);
        gr.fitted = Some(Fitted { win: w, frame, corner });
        changed
    }

    /// The group came to rest: if the user changed its size, it is that of the tab shown, and of no other.
    pub(super) fn note_size(&mut self, g: usize) {
        let gr = &self.groups[g];
        let w = gr.tabs.active();
        let resized = gr.fitted.is_some_and(|f| f.win == w && size_of(f.frame) != size_of(gr.frame));
        if !resized || gr.interactive || self.reg.rigid(w) || w.zoomed() || w.arranged() || !self.keeps_sizes(g) {
            return;
        }
        self.take_size(g, gr.frame);
    }

    /// The tab shown has the size of `frame`, from now on.
    pub(super) fn take_size(&mut self, g: usize, frame: Rect) {
        let gr = &mut self.groups[g];
        let m = Monitor::at_rect(frame);
        let w = gr.tabs.active();
        gr.fitted = Some(Fitted { win: w, frame, corner: gr.stance.edge(m.dpi).corner(frame, rtl()) });
        self.reg.set_size(w, Extent { w: frame.w(), h: frame.h(), dpi: m.dpi });
    }

    /// The option was changed: the tabs in use keep the size they have.
    pub(super) fn sizes_changed(&mut self) {
        for g in 0..self.groups.len() {
            self.groups[g].fitted = None;
            if self.settings.own_sizes && self.groups[g].split.is_none() {
                let gr = &self.groups[g];
                self.take_size(g, gr.maximized.map_or(gr.frame, |m| m.before));
            }
        }
    }

    /// Applications refused the size they were asked for: a tab that is not shown has the one it took. Gives the others,
    /// which the group has to follow.
    pub(super) fn yield_sizes(&mut self, g: usize, refused: Vec<(Win, Rect, Rect)>) -> Vec<(Win, Rect, Rect)> {
        let dpi = self.groups[g].monitor().dpi;
        let (shown, hidden): (Vec<_>, Vec<_>) = refused.into_iter().partition(|o| self.groups[g].shows(o.0));
        for (w, v, _) in hidden {
            self.reg.set_size(w, Extent { w: v.w(), h: v.h(), dpi });
        }
        shown
    }
}
