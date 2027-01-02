//! Bars that hide, or that show only icons, until the pointer rests on them.
//!
//! The windows never move for that: a hidden bar keeps the room of a thin line, and the whole bar comes over everything
//! while it is used. It covers the line it came from, so it cannot open and close under a pointer that does not move.

#![forbid(unsafe_code)]

use super::*;

/// Time the pointer rests on the line before the bar comes out: crossing it on the way to a title bar shows nothing.
const REVEAL_MS: u32 = 150;
/// Time a bar stays once the pointer has left it.
const FOLD_MS: u32 = 350;

impl Group {
    /// True if the bar has more to show than what stays on screen.
    pub(super) fn unfolds(&self) -> bool {
        self.stance.hiding == Hiding::Always || self.stance.shown(true) != self.stance.size
    }
}

impl App {
    /// The mouse does something on a bar. True if there is nothing else to do: a hidden bar has nothing to click on.
    pub(super) fn pointer_on_bar(&mut self, g: usize, m: u32) -> bool {
        let gr = &self.groups[g];
        if !gr.unfolds() {
            return false;
        }
        let (gid, bar, folded, out) = (gr.id, gr.bar, gr.folded(), gr.out);
        match m {
            WM_MOUSELEAVE if out => self.arm_shared(Shared::Fold, FOLD_MS),
            WM_MOUSELEAVE => self.reveal = None,
            WM_MOUSEMOVE if !out && self.reveal != Some(gid) => {
                self.reveal = Some(gid);
                if folded {
                    bar::track_leave(bar);
                }
                self.arm_shared(Shared::Reveal, REVEAL_MS);
            }
            // A finger or a pen has no pointer to rest.
            WM_LBUTTONDOWN if folded => self.unfold(g),
            _ => {}
        }
        folded
    }

    /// The pointer has rested on a hidden bar.
    pub(super) fn reveal_bar(&mut self) {
        let Some(g) = self.reveal.take().and_then(|gid| self.index(gid)) else { return };
        let (x, y) = win::cursor();
        if self.drag.is_none() && !self.menu_open && self.groups[g].bar.rect().is_some_and(|r| r.contains(x, y)) {
            self.unfold(g);
        }
    }

    /// Shows a bar entirely. Nothing happens to one that always is.
    pub(super) fn unfold(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        if gr.unfolds() && gr.bar_shown && !gr.out {
            gr.out = true;
            gr.drawn = None;
            self.refresh(g);
            // Opened by a shortcut or for a drop, it may never see the pointer: it then goes away with its group.
            self.arm_shared(Shared::Fold, FOLD_MS * 4);
        }
    }

    fn fold(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        gr.out = false;
        gr.hover = None;
        gr.drawn = None;
        if self.drag.is_none() {
            self.card = None;
        }
        self.refresh(g);
    }

    /// Hides again the bars that the pointer has left.
    pub(super) fn fold_bars(&mut self) {
        let (x, y) = win::cursor();
        let busy = self.drag.is_some()
            || self.menu_open
            || self.rename.is_some()
            || self.snap.is_some()
            || self.native_snap.is_some();
        let mut later = false;
        for g in 0..self.groups.len() {
            if !self.groups[g].out {
                continue;
            }
            if busy || self.held == Some(self.groups[g].id) {
                // Looks again only while the user holds something, for the time of that gesture.
                later |= busy;
            } else if self.groups[g].bar.rect().is_none_or(|r| !r.contains(x, y)) {
                self.fold(g);
            }
        }
        if later {
            self.arm_shared(Shared::Fold, FOLD_MS);
        }
    }

    /// Keyboard: shows the bar of the group in use until the next press, or until another group is in front.
    pub(super) fn toggle_bar(&mut self, g: usize) {
        if self.groups[g].out {
            self.held = None;
            self.fold(g);
        } else {
            self.held = Some(self.groups[g].id);
            self.unfold(g);
        }
    }

    /// Another window comes to the front, of group `front` if it has one: what was open or chosen elsewhere has no reason
    /// to stay.
    pub(super) fn left_behind(&mut self, front: Option<usize>) {
        let front = front.map(|g| self.groups[g].id);
        if self.held.is_some() && self.held != front {
            self.held = None;
            self.fold_bars();
        }
        let chosen = self.selected.items().first().and_then(|&w| self.group_of(w)).map(|g| self.groups[g].id);
        if chosen != front && self.overview.is_none() {
            self.unselect();
        }
    }
}
