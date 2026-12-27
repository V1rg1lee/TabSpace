//! Picker: lists the open windows and lets the user choose the ones to group.

use super::*;
use crate::platform::icon::Icon;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_ESCAPE, VK_RETURN, VK_SPACE, VK_UP};
use windows_sys::Win32::UI::WindowsAndMessaging::{WA_INACTIVE, WS_EX_TOPMOST};

/// A window on offer.
#[derive(Debug)]
pub struct Row {
    pub win: Win,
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
const FOOTER: i32 = 64;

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
    fn button(&self) -> Rect {
        let s = |v| scale(v, self.dpi);
        Rect::new(self.canvas.w - s(212), self.canvas.h - s(48), self.canvas.w - s(16), self.canvas.h - s(16))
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
        if self.button().contains(x, y) {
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
        if let Some(r) = row.map(|i| &self.rows[i]).filter(|r| r.refused.is_none()) {
            match self.picked.iter().position(|&w| w == r.win) {
                Some(i) => drop(self.picked.remove(i)),
                None => self.picked.push(r.win),
            }
            self.draw();
        }
    }
    pub fn accept(&self) -> Outcome {
        if self.picked.len() >= self.needed() { Outcome::Done(self.picked.clone()) } else { Outcome::Stay }
    }

    fn draw(&mut self) {
        let th = self.theme;
        let dpi = self.dpi;
        let s = |v| scale(v, dpi);
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        let (button, ready) = (self.button(), self.picked.len() >= self.needed());
        let rects: Vec<Rect> = (0..self.shown).map(|i| self.row_rect(i)).collect();
        let c = &mut self.canvas;
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, whole.r - 1, whole.b - 1), s(10), s(10), th.bar);
        let head = if self.target.is_some() { "Add windows to the group" } else { "Group windows into tabs" };
        c.text(head, Rect::new(s(20), s(8), whole.r, s(34)), Face::Strong, Align::Left, th.text);
        c.text(
            "Click, or use the arrows and Space, in the order you want. Enter to confirm.",
            Rect::new(s(20), s(30), whole.r, s(54)),
            Face::Text,
            Align::Left,
            th.dim,
        );
        for (r, (i, row)) in rects.iter().zip(self.rows.iter().enumerate().skip(self.first)) {
            let order = self.picked.iter().position(|&w| w == row.win);
            if order.is_some() || self.hover == Some(i) {
                let col = if order.is_some() { th.tab } else { th.hover };
                c.fill(Rect::new(r.l, r.t + s(2), r.r, r.b - s(2)), s(6), s(6), col);
            }
            let tick = Rect::new(r.l + s(12), r.t + s(12), r.l + s(32), r.t + s(32));
            c.fill(tick, s(4), s(4), if order.is_some() { th.accent } else { th.line });
            if let Some(n) = order {
                c.text(&(n + 1).to_string(), tick, Face::Strong, Align::Center, th.on_accent);
            }
            c.icon(row.icon.as_ref(), r.l + s(44), r.t + s(12), s(20));
            let ink = if row.refused.is_none() { th.text } else { th.dim };
            c.text(
                &row.title,
                Rect::new(r.l + s(76), r.t + s(4), r.r - s(8), r.t + s(24)),
                Face::Text,
                Align::Left,
                ink,
            );
            let sub = row.refused.map_or_else(|| row.app.clone(), |why| format!("{} ({why})", row.app));
            c.text(&sub, Rect::new(r.l + s(76), r.t + s(22), r.r - s(8), r.t + s(41)), Face::Text, Align::Left, th.dim);
        }
        c.fill(button, s(5), s(5), if ready { th.accent } else { th.line });
        let label = format!("Group ({})", self.picked.len());
        c.text(&label, button, Face::Strong, Align::Center, if ready { th.on_accent } else { th.dim });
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
                let pid = w.owner_ids().0;
                let path = win::process_path(pid);
                let app = path.as_deref().map_or("?", stem).to_owned();
                let refused = if win::is_elevated(pid) {
                    Some("administrator: not supported")
                } else if path.is_some_and(|p| self.settings.excludes(&p)) {
                    Some("excluded application")
                } else {
                    None
                };
                Row { win: w, title: w.title(), app, icon: Icon::of(w), refused }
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
            Outcome::Done(wins) => {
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
