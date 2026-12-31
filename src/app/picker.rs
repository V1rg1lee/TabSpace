//! Picker: lists the open windows and lets the user choose the ones to group.

use super::*;
use crate::model::text::Direction;
use crate::platform::icon::Icon;
use crate::platform::window::Identity;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_A, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_SPACE, VK_UP};
use windows_sys::Win32::UI::WindowsAndMessaging::{WA_INACTIVE, WS_EX_TOPMOST};

/// A window on offer.
#[derive(Debug)]
pub struct Row {
    pub win: Win,
    id: Option<Identity>,
    group: Option<u32>,
    pub title: String,
    pub app: String,
    pub icon: Option<Icon>,
    /// Reason why this window cannot be grouped.
    pub refused: Option<&'static str>,
}

/// Effect of an action in the picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Cancel,
    Done(Vec<Win>),
}

/// Open picker window.
#[derive(Debug)]
pub struct Picker {
    pub win: Win,
    /// Group to complete, or `None` to create one.
    pub target: Option<u32>,
    rows: Vec<Row>,
    picked: Vec<Win>,
    first: usize,
    shown: usize,
    canvas: Canvas,
    dpi: u32,
    theme: Theme,
    hover: Option<usize>,
}

const HEADER: i32 = 60;
const ROW: i32 = 44;
const FOOTER: i32 = 102;

/// The offer has already been filtered by desktop, isolation and group membership.
/// Scrolling changes only the viewport. Keep the order of manual choices.
fn bulk(rows: &[Row], picked: &mut Vec<Win>, select: bool) {
    if select {
        for row in rows.iter().filter(|row| row.refused.is_none()) {
            if !picked.contains(&row.win) {
                picked.push(row.win);
            }
        }
    } else {
        picked.retain(|w| !rows.iter().any(|r| r.win == *w && r.refused.is_none()));
    }
}

fn toggle(picked: &mut Vec<Win>, row: Option<&Row>) {
    if let Some(r) = row.filter(|r| r.refused.is_none()) {
        if let Some(i) = picked.iter().position(|&w| w == r.win) {
            picked.remove(i);
        } else {
            picked.push(r.win);
        }
    }
}

fn controls(width: i32, height: i32, dpi: u32, dir: Direction) -> [Rect; 3] {
    let s = |v| scale(v, dpi);
    let frame = Rect::new(0, 0, width, height);
    let mid = width / 2;
    [
        Rect::new(s(16), height - s(90), mid - s(4), height - s(58)),
        Rect::new(mid + s(4), height - s(90), width - s(16), height - s(58)),
        Rect::new(width - s(212), height - s(48), width - s(16), height - s(16)),
    ]
    .map(|r| dir.place(frame, r))
}

impl Picker {
    pub fn open(win: Win, rows: Vec<Row>, target: Option<u32>, picked: Vec<Win>, theme: Theme) -> Self {
        let (x, y) = win::cursor();
        let m = Monitor::at_point(x, y);
        let s = |v| scale(v, m.dpi);
        let room = ((m.work.h() - s(HEADER + FOOTER + 40)) / s(ROW)).max(1) as usize;
        let shown = rows.len().clamp(1, room.min(12));
        let (w, h) = (s(520), s(HEADER + FOOTER) + s(ROW) * shown as i32);
        let (l, t) = (m.work.l + (m.work.w() - w) / 2, m.work.t + (m.work.h() - h) / 2);
        win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
        let canvas = Canvas::new(w, h, m.dpi);
        let picked = picked.into_iter().filter(|w| rows.iter().any(|r| r.win == *w && r.refused.is_none())).collect();
        let mut p = Self { win, target, rows, picked, first: 0, shown, canvas, dpi: m.dpi, theme, hover: None };
        p.draw();
        p
    }

    fn needed(&self) -> usize {
        if self.target.is_some() { 1 } else { 2 }
    }
    fn row_rect(&self, i: usize) -> Rect {
        let s = |v| scale(v, self.dpi);
        let t = s(HEADER) + s(ROW) * i as i32;
        Rect::new(s(12), t, self.canvas.w - s(12), t + s(ROW))
    }
    fn buttons(&self) -> [Rect; 3] {
        controls(self.canvas.w, self.canvas.h, self.dpi, Direction::current())
    }
    fn select_all(&mut self, select: bool) {
        bulk(&self.rows, &mut self.picked, select);
        self.draw();
    }
    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.shown)
            .find(|&i| self.row_rect(i).contains(x, y))
            .map(|i| i + self.first)
            .filter(|&i| i < self.rows.len())
    }

    pub fn moved(&mut self, x: i32, y: i32) {
        let hover = self.row_at(x, y);
        if hover != self.hover {
            self.hover = hover;
            self.draw();
        }
    }
    pub fn wheel(&mut self, up: i32) {
        let last = self.rows.len().saturating_sub(self.shown);
        self.first = if up > 0 { self.first.saturating_sub(1) } else { (self.first + 1).min(last) };
        self.draw();
    }
    pub fn click(&mut self, x: i32, y: i32) -> Outcome {
        let [all, none, done] = self.buttons();
        if all.contains(x, y) || none.contains(x, y) {
            self.select_all(all.contains(x, y));
            return Outcome::Stay;
        }
        if done.contains(x, y) {
            return self.accept();
        }
        self.toggle(self.row_at(x, y));
        Outcome::Stay
    }
    /// Keyboard: arrows to browse, Space to check, Enter to confirm, Escape to cancel.
    pub fn key(&mut self, vk: u16) -> Outcome {
        match vk {
            VK_ESCAPE => return Outcome::Cancel,
            VK_RETURN => return self.accept(),
            VK_A if win::ctrl_held() => self.select_all(true),
            VK_SPACE => self.toggle(self.hover),
            VK_DOWN | VK_UP if !self.rows.is_empty() => {
                let last = self.rows.len() - 1;
                let at = match self.hover {
                    None => 0,
                    Some(i) if vk == VK_DOWN => (i + 1).min(last),
                    Some(i) => i.saturating_sub(1),
                };
                self.hover = Some(at);
                self.first = self.first.clamp((at + 1).saturating_sub(self.shown), at);
                self.draw();
            }
            _ => {}
        }
        Outcome::Stay
    }
    fn toggle(&mut self, row: Option<usize>) {
        toggle(&mut self.picked, row.and_then(|i| self.rows.get(i)));
        self.draw();
    }
    pub fn accept(&self) -> Outcome {
        if self.picked.len() >= self.needed() { Outcome::Done(self.picked.clone()) } else { Outcome::Stay }
    }

    fn draw(&mut self) {
        let th = self.theme;
        let dpi = self.dpi;
        let s = |v| scale(v, dpi);
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        let [all, none, button] = self.buttons();
        let ready = self.picked.len() >= self.needed();
        let dir = Direction::current();
        let rects: Vec<Rect> = (0..self.shown).map(|i| self.row_rect(i)).collect();
        let c = &mut self.canvas;
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, whole.r - 1, whole.b - 1), s(10), s(10), th.bar);
        let head = if self.target.is_some() { tr!("picker.add.title") } else { tr!("picker.title") };
        c.text(head, Rect::new(s(20), s(8), whole.r - s(20), s(34)), Face::Strong, Align::Start, th.text);
        c.text(tr!("picker.help"), Rect::new(s(20), s(30), whole.r - s(20), s(54)), Face::Text, Align::Start, th.dim);
        for (r, (i, row)) in rects.iter().zip(self.rows.iter().enumerate().skip(self.first)) {
            let order = self.picked.iter().position(|&w| w == row.win);
            if order.is_some() || self.hover == Some(i) {
                let col = if order.is_some() { th.tab } else { th.hover };
                c.fill(Rect::new(r.l, r.t + s(2), r.r, r.b - s(2)), s(6), s(6), col);
            }
            let tick = dir.place(*r, Rect::new(r.l + s(12), r.t + s(12), r.l + s(32), r.t + s(32)));
            c.fill(tick, s(4), s(4), if order.is_some() { th.accent } else { th.line });
            if let Some(n) = order {
                c.text(&(n + 1).to_string(), tick, Face::Strong, Align::Center, th.on_accent);
            }
            let image = dir.place(*r, Rect::new(r.l + s(44), r.t + s(12), r.l + s(64), r.t + s(32)));
            c.icon(row.icon.as_ref(), image.l, image.t, s(20));
            let ink = if row.refused.is_none() { th.text } else { th.dim };
            c.text(
                &bidi::name(&row.title),
                dir.place(*r, Rect::new(r.l + s(76), r.t + s(4), r.r - s(8), r.t + s(24))),
                Face::Text,
                Align::Start,
                ink,
            );
            let sub = row
                .refused
                .map_or_else(|| bidi::name(&row.app).into_owned(), |why| format!("{} ({why})", bidi::name(&row.app)));
            c.text(
                &sub,
                dir.place(*r, Rect::new(r.l + s(76), r.t + s(22), r.r - s(8), r.t + s(41))),
                Face::Text,
                Align::Start,
                th.dim,
            );
        }
        let more = self.rows.iter().any(|r| r.refused.is_none() && !self.picked.contains(&r.win));
        for (r, label, enabled) in [(all, tr!("picker.all"), more), (none, tr!("picker.none"), !self.picked.is_empty())]
        {
            c.fill(r, s(5), s(5), if enabled { th.tab } else { th.bar });
            c.text(label, r, Face::Text, Align::ReadingCenter, if enabled { th.text } else { th.dim });
        }
        let count = ui_tr!("picker.selected", count = self.picked.len());
        let info = dir.place(whole, Rect::new(s(16), whole.b - s(48), whole.r - s(220), whole.b - s(16)));
        c.text(&count, info, Face::Strong, Align::Start, th.text);
        c.fill(button, s(5), s(5), if ready { th.accent } else { th.line });
        let label = ui_tr!("picker.group", count = self.picked.len());
        c.text(&label, button, Face::Strong, Align::ReadingCenter, if ready { th.on_accent } else { th.dim });
        c.present(self.win, None, whole, s(10), s(10));
    }
}

impl App {
    /// Opens the picker, to complete group `target` or create one. `picked`: windows already checked, even if they are
    /// tabs of a group.
    pub(super) fn open_picker(&mut self, target: Option<u32>, picked: &[Win]) {
        self.close_picker();
        let rows: Vec<Row> = win::applications()
            .into_iter()
            .filter(|&w| (self.group_of(w).is_none() || picked.contains(&w)) && isolation::may_touch(w))
            .map(|w| {
                let id = Identity::of(w);
                let group = self.group_of(w).map(|g| self.groups[g].id);
                let pid = w.owner_ids().0;
                let path = win::process_path(pid);
                let app = path.as_deref().map_or("?", stem).to_owned();
                let refused = if win::restricted_in_picker(pid) {
                    Some(tr!("picker.administrator"))
                } else if id.is_none() || pid == std::process::id() || path.is_none_or(|p| self.settings.excludes(&p)) {
                    Some(tr!("picker.excluded"))
                } else {
                    None
                };
                Row { win: w, id, group, title: w.title(), app, icon: Icon::of(w), refused }
            })
            .collect();
        let w = create_window("TabSpacePicker", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        self.picker = Some(Picker::open(w, rows, target, picked.to_vec(), self.theme));
        // SAFETY: window of this thread.
        unsafe { ShowWindow(w.hwnd(), SW_SHOWNOACTIVATE) };
        w.activate();
    }

    pub(super) fn close_picker(&mut self) {
        if let Some(p) = self.picker.take() {
            // SAFETY: window created by `open_picker`, destroyed only once.
            unsafe { DestroyWindow(p.win.hwnd()) };
        }
    }

    pub(super) fn on_picker(&mut self, m: u32, w: usize, x: i32, y: i32) {
        let Some(p) = self.picker.as_mut() else { return };
        let out = match m {
            WM_MOUSEMOVE => {
                p.moved(x, y);
                Outcome::Stay
            }
            WM_MOUSEWHEEL => {
                p.wheel((w >> 16) as i16 as i32);
                Outcome::Stay
            }
            WM_LBUTTONUP => p.click(x, y),
            WM_KEYDOWN => p.key(w as u16),
            WM_ACTIVATE if w as u32 & 0xffff == WA_INACTIVE => Outcome::Cancel,
            _ => Outcome::Stay,
        };
        let target = p.target;
        match out {
            Outcome::Stay => {}
            Outcome::Cancel => self.close_picker(),
            Outcome::Done(mut wins) => {
                let needed = p.needed();
                let p = self.picker.as_ref().expect("open picker");
                // A window can close, be replaced or join another group while the picker is open.
                wins.retain(|&w| {
                    p.rows.iter().any(|r| {
                        r.win == w
                            && r.refused.is_none()
                            && r.id.as_ref().is_some_and(Identity::verified)
                            && r.group == self.group_of(w).map(|g| self.groups[g].id)
                            && w.is_application()
                            && w.is_top_level()
                            && !win::restricted_in_picker(w.owner_ids().0)
                            && self.welcomes(w)
                    })
                });
                if wins.len() < needed {
                    if let Some(p) = &mut self.picker {
                        p.picked = wins;
                        p.draw();
                    }
                    return;
                }
                self.close_picker();
                match target {
                    Some(gid) => wins.into_iter().for_each(|w| {
                        if let Some(g) = self.index(gid) {
                            self.join(g, w);
                        }
                    }),
                    None => self.create(&wins),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_keeps_order_skips_refusals_and_allows_individual_changes() {
        let rows: Vec<_> = (1..=16)
            .map(|id| Row {
                win: Win(id),
                id: None,
                group: None,
                title: String::new(),
                app: String::new(),
                icon: None,
                refused: match id {
                    2 => Some("excluded"),
                    4 => Some("administrator"),
                    _ => None,
                },
            })
            .collect();
        let mut picked = vec![Win(5)];
        bulk(&rows, &mut picked, true);
        bulk(&rows, &mut picked, true);
        assert_eq!(picked.len(), 14);
        assert_eq!(picked[..3], [Win(5), Win(1), Win(3)]);
        assert_eq!(picked.last(), Some(&Win(16)));
        toggle(&mut picked, rows.get(1));
        assert!(!picked.contains(&Win(2)) && !picked.contains(&Win(4)));
        toggle(&mut picked, rows.get(2));
        assert!(!picked.contains(&Win(3)));
        bulk(&rows[..5], &mut picked, false);
        assert_eq!(picked.first(), Some(&Win(6)));
        bulk(&rows, &mut picked, false);
        assert!(picked.is_empty());
        bulk(&[], &mut picked, true);
        assert!(picked.is_empty());
    }
    #[test]
    fn buttons_do_not_overlap_at_high_dpi_or_in_rtl() {
        for dpi in [96, 120, 144, 192] {
            let s = |v| scale(v, dpi);
            for dir in [Direction::Ltr, Direction::Rtl] {
                let [all, none, done] = controls(s(520), s(500), dpi, dir);
                assert!(all.r <= none.l || none.r <= all.l);
                assert!(all.b < done.t && none.b < done.t);
                assert_eq!(all.l < none.l, dir == Direction::Ltr);
            }
        }
    }
}
