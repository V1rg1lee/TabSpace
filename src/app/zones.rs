//! Editing uses the same physical coordinates as the picker, even in RTL.

#![forbid(unsafe_code)]

use super::*;
use crate::model::zones::{Layout, MAX_LAYOUTS, MAX_ZONES, cut_offset, scale_zone};
use manager::{Extra, Look, Sheet};
use pages::{Act, Page};
use widgets::{Sample, Widget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Draft {
    pub index: usize,
    pub layout: Layout,
    pub vertical: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Edit {
    Cut(usize),
    Direction(bool),
    Undo,
    Clear,
    Save,
    Delete,
}

pub(super) fn list(set: &Settings, s: &mut Sheet<'_>) {
    s.title = tr!("zones.title").into();
    s.detail = if set.native_snap { tr!("zones.shift") } else { tr!("zones.direct") }.into();
    let open = |index, layout| Act::Show(Page::EditLayout(Draft { index, layout, vertical: true }));
    for (i, layout) in set.layouts.iter().enumerate() {
        s.row(
            "\u{e8a9}",
            &ui_tr!("zones.number", number = i + 1),
            tr!("zones.edit"),
            Some(open(i, layout.clone())),
            vec![],
        );
        diagram(s, layout, None);
    }
    if set.layouts.len() < MAX_LAYOUTS {
        s.foot(Look::Main, tr!("zones.add"), open(set.layouts.len(), Layout::default()));
    } else {
        s.note(tr!("zones.limit"));
    }
    s.foot(Look::Button, tr!("common.back"), Act::Back);
}

fn diagram(s: &mut Sheet<'_>, layout: &Layout, editing: Option<bool>) {
    let frame = s.line(if editing.is_some() { 240 } else { 94 });
    for (i, cell) in layout.cells().into_iter().enumerate() {
        let r = crate::model::text::Direction::current().place(frame, scale_zone(cell, frame));
        let vertical = editing.unwrap_or(false);
        let length = if vertical { cell.w() } else { cell.h() };
        let enabled = editing.is_some() && layout.count() < MAX_ZONES && cut_offset(length, 50).is_some();
        let label = ui_tr!("zones.cell", number = i + 1);
        let item =
            s.push(r, Look::Widget(Widget::Zone(vertical, length)), &label, enabled.then_some(Act::Zone(Edit::Cut(i))));
        item.detail = (i + 1).to_string();
    }
    s.gap(8);
}

pub(super) fn editor(d: &Draft, set: &Settings, s: &mut Sheet<'_>) {
    s.title = ui_tr!("zones.number", number = d.index + 1);
    s.detail = tr!("zones.help").into();
    let mode = |v, t| (t, Sample::Plain, d.vertical == v, Act::Zone(Edit::Direction(v)));
    s.cards(vec![mode(true, tr!("zones.vertical")), mode(false, tr!("zones.horizontal"))]);
    diagram(s, &d.layout, Some(d.vertical));
    let mut actions = vec![];
    if d.layout.count() > 1 {
        actions.push(Extra::button(tr!("zones.undo"), Act::Zone(Edit::Undo)));
        actions.push(Extra::button(tr!("zones.clear"), Act::Zone(Edit::Clear)));
    }
    if d.index < set.layouts.len() {
        actions.push(Extra::button(tr!("zones.delete"), Act::Show(Page::DeleteLayout(d.clone()))));
    }
    s.buttons(actions);
    if d.layout.count() > 1 {
        s.foot(Look::Main, tr!("zones.save"), Act::Zone(Edit::Save));
    }
    s.foot(Look::Button, tr!("common.cancel"), Act::Back);
}

pub(super) fn percent(r: Rect, vertical: bool, x: i32, y: i32) -> i32 {
    let (n, w) = if vertical { (x - r.l, r.w()) } else { (y - r.t, r.h()) };
    ((n * 100 + w / 2) / w.max(1)).clamp(0, 100)
}

impl App {
    pub(super) fn edit_layout(&mut self, action: Edit, at: i32) {
        let Some(m) = &mut self.manager else { return };
        if let Page::DeleteLayout(d) = &m.page
            && action == Edit::Delete
        {
            let i = d.index;
            if i < self.settings.layouts.len() {
                self.set(|s| {
                    s.layouts.remove(i);
                });
            }
            return self.turn_to(Page::Layouts);
        }
        let Page::EditLayout(d) = &mut m.page else { return };
        match action {
            Edit::Cut(i) => {
                d.layout.split(i, d.vertical, at);
            }
            Edit::Direction(v) => d.vertical = v,
            Edit::Undo => d.layout.undo(),
            Edit::Clear => d.layout = Layout::default(),
            Edit::Save if d.layout.count() > 1 => {
                let (i, layout) = (d.index, d.layout.clone());
                self.set(move |s| {
                    if let Some(old) = s.layouts.get_mut(i) {
                        *old = layout;
                    } else if i == s.layouts.len() && i < MAX_LAYOUTS {
                        s.layouts.push(layout);
                    }
                });
                return self.turn_to(Page::Layouts);
            }
            _ => return,
        }
        self.refresh_manager();
    }
}
