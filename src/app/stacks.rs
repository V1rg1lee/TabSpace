//! Stacks of tabs in a group: made, folded, named, colored, and given something by a drop.
//!
//! A stack is only a part of the order of the tabs, kept by [`crate::model::tabs`]. No window moves when one is made, folded
//! or undone. Moving one to another group is moving its tabs: see `transfer_all`.

#![forbid(unsafe_code)]

use super::*;
use crate::model::look::Tint;
use crate::model::stack::Stack;
use crate::model::tabs::Piece;
use rename::{Label, Named};
use std::fmt::Write as _;

/// Width of a head while its name is typed.
const TYPING: i32 = 150;

impl App {
    /// Name of a stack for the user.
    pub(super) fn stack_label(&self, g: usize, s: &Stack) -> String {
        if s.name.is_empty() {
            let n = self.groups[g].tabs.members(s.id).len();
            ui_trn!("stacks.of", n)
        } else {
            bidi::name(&s.name).into_owned()
        }
    }

    /// Changes the stacks of a group, and shows and remembers the result.
    pub(super) fn change_stacks(&mut self, g: usize, change: impl FnOnce(&mut Tabs<Win>)) {
        let before = self.groups[g].tabs.clone();
        change(&mut self.groups[g].tabs);
        if self.groups[g].tabs != before {
            // What was under the pointer may be something else by now.
            self.groups[g].hover = None;
            self.render(g);
            self.save_session();
        }
    }

    /// Makes a stack of these tabs, with a color that no other stack of the group has, if one is left.
    pub(super) fn stack_up(&mut self, g: usize, wins: &[Win]) {
        self.unselect();
        self.change_stacks(g, |tabs| {
            let Some(id) = tabs.stack_up(wins) else { return };
            let free = |t: &Tint| tabs.stacks().iter().all(|s| s.tint != Some(*t));
            let tint = Tint::ALL.iter().map(|t| t.1).find(free);
            if let Some(s) = tabs.stack_mut(id) {
                s.tint = tint;
            }
        });
    }

    pub(super) fn fold_stack(&mut self, g: usize, id: u32) {
        self.change_stacks(g, |tabs| {
            if let Some(s) = tabs.stack_mut(id) {
                s.folded = !s.folded;
            }
        });
    }

    pub(super) fn fold_stacks(&mut self, g: usize, folded: bool) {
        self.change_stacks(g, |tabs| {
            let all: Vec<u32> = tabs.stacks().iter().map(|s| s.id).collect();
            all.into_iter().filter_map(|id| tabs.stack_mut(id).map(|s| s.folded = folded)).count();
        });
    }

    pub(super) fn tint_stack(&mut self, g: usize, id: u32, tint: Option<Tint>) {
        self.change_stacks(g, |tabs| _ = tabs.stack_mut(id).map(|s| s.tint = tint));
    }

    /// Chooses the tabs of a stack: every command on chosen tabs then works on it.
    pub(super) fn select_stack(&mut self, g: usize, id: u32) {
        self.selected.set(self.groups[g].tabs.members(id));
        self.change_stacks(g, |tabs| _ = tabs.stack_mut(id).map(|s| s.folded = false));
        self.render(g);
    }

    /// True if the stack of this tab can make a group of its own: two tabs at least, and not all those of the group.
    pub(super) fn can_split_stack(&self, g: usize, w: Win) -> bool {
        let tabs = &self.groups[g].tabs;
        let n = tabs.stack_of(w).map_or(0, |s| tabs.members(s.id).len());
        (2..tabs.len()).contains(&n)
    }

    /// Opens the field over the head of a stack.
    pub(super) fn rename_stack(&mut self, g: usize, id: u32) {
        if !self.groups[g].bar_shown {
            return;
        }
        self.unselect();
        self.unfold(g);
        self.end_rename(false);
        let gr = &mut self.groups[g];
        let (gid, dpi) = (gr.id, gr.strip().1);
        let Some(k) = gr.tabs.stacks().iter().position(|s| s.id == id) else { return };
        gr.editing_stack = Some((id, scale(TYPING, dpi)));
        gr.hover = None;
        // Its head may be scrolled away.
        let pieces = gr.pieces();
        let at = pieces.iter().position(|p| *p == Piece::Head(k)).unwrap_or(0) + gr.tabs.pinned();
        let shown = gr.layout();
        if !shown.heads.iter().any(|h| h.0 == k) {
            gr.first = at.saturating_sub(shown.fixed);
        }
        self.render(g);
        let (gr, th) = (&self.groups[g], self.bar_theme(g));
        let place = gr.bar.rect().zip(gr.layout().heads.iter().find(|h| h.0 == k).map(|h| h.1));
        if let (Some((bar, r)), Some(s)) = (place, gr.tabs.stack(id)) {
            let (pill, room) = bar::head_shape(r, bar::bar_cell(r, gr.stance, dpi), dpi);
            let bounds = if room.w() < scale(30, dpi) { pill } else { room };
            // The color of the head under it: the field must not show as a box.
            let ink = s.tint.or(gr.look.tint).map_or(th.dim, |t| t.rgb(th.is_dark()));
            let (back, name) = (bar::head_back(th, ink, false), s.name.clone());
            self.open_field(Named::Stack(gid, id), Label::new(bounds.offset(bar.l, bar.t), back, th.text), dpi, &name);
        }
        if self.rename.is_none() {
            self.groups[g].editing_stack = None;
            self.render(g);
        }
    }

    pub(super) fn name_stack(&mut self, g: usize, id: u32, name: &str) {
        self.change_stacks(g, |tabs| _ = tabs.stack_mut(id).map(|s| s.name = session::clean_name(name)));
    }

    /// For the tests. The names are those the user gave, as the dump already has for groups and tabs.
    pub(super) fn dump_stacks(&self, g: usize, out: &mut String) {
        let gr = &self.groups[g];
        if gr.tabs.stacks().is_empty() {
            return;
        }
        let widths = gr.head_widths(gr.strip().1);
        let piece = |p: &Piece| match p {
            Piece::Tab(i) => i.to_string(),
            Piece::Head(k) => format!("h{k}"),
        };
        let pieces: Vec<String> = gr.pieces().iter().map(piece).collect();
        let _ = writeln!(out, "pieces {}", pieces.join(","));
        for (s, width) in gr.tabs.stacks().iter().zip(widths) {
            let tint = s.tint.map_or_else(|| "none".to_owned(), Tint::word);
            let _ = writeln!(out, "stack {} folded={} color={tint} width={width} name={}", s.id, s.folded, s.name);
        }
    }

    /// Tabs in hand: the chosen ones, or those of the stack held by its head.
    pub(super) fn in_hand(&self, g: usize, win: Win, stack: Option<u32>) -> Vec<Win> {
        match stack {
            Some(id) => self.groups[g].tabs.members(id).to_vec(),
            None => self.chosen(win),
        }
    }
}
