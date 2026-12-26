//! Sélecteur : liste les fenêtres ouvertes et laisse choisir celles à réunir.

use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::{WA_INACTIVE, WS_EX_TOPMOST};

/// Une fenêtre proposée.
#[derive(Debug, Clone)]
pub struct Row {
    pub win: Win,
    pub title: String,
    pub app: String,
    pub icon: IconId,
    /// Faux pour une application lancée en administrateur, que Windows nous interdit de déplacer.
    pub allowed: bool,
}

/// Effet d'une action dans le sélecteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Cancel,
    Done(Vec<Win>),
}

/// Fenêtre de sélection ouverte.
#[derive(Debug)]
pub struct Picker {
    pub win: Win,
    /// Groupe à compléter, ou `None` pour en créer un.
    pub target: Option<u32>,
    rows: Vec<Row>,
    picked: Vec<Win>,
    first: usize,
    shown: usize,
    canvas: Canvas,
    dpi: u32,
    hover: Option<usize>,
}

const HEADER: i32 = 60;
const ROW: i32 = 44;
const FOOTER: i32 = 64;

impl Picker {
    pub fn open(win: Win, rows: Vec<Row>, target: Option<u32>) -> Self {
        let (x, y) = win::cursor();
        let m = Monitor::at_point(x, y);
        let s = |v| scale(v, m.dpi);
        let room = ((m.work.h() - s(HEADER + FOOTER + 40)) / s(ROW)).max(1) as usize;
        let shown = rows.len().clamp(1, room.min(12));
        let (w, h) = (s(520), s(HEADER + FOOTER) + s(ROW) * shown as i32);
        let (l, t) = (m.work.l + (m.work.w() - w) / 2, m.work.t + (m.work.h() - h) / 2);
        win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
        let canvas = Canvas::new(w, h, m.dpi);
        let mut p = Self { win, target, rows, picked: Vec::new(), first: 0, shown, canvas, dpi: m.dpi, hover: None };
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
        if let Some(r) = self.row_at(x, y).map(|i| &self.rows[i]).filter(|r| r.allowed) {
            match self.picked.iter().position(|&w| w == r.win) {
                Some(i) => drop(self.picked.remove(i)),
                None => self.picked.push(r.win),
            }
            self.draw();
        }
        Outcome::Stay
    }
    pub fn accept(&self) -> Outcome {
        if self.picked.len() >= self.needed() { Outcome::Done(self.picked.clone()) } else { Outcome::Stay }
    }

    fn draw(&mut self) {
        let th = Theme::current();
        let dpi = self.dpi;
        let s = |v| scale(v, dpi);
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        let (button, ready) = (self.button(), self.picked.len() >= self.needed());
        let rects: Vec<Rect> = (0..self.shown).map(|i| self.row_rect(i)).collect();
        let c = &mut self.canvas;
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, whole.r - 1, whole.b - 1), s(10), s(10), th.bar);
        let head =
            if self.target.is_some() { "Ajouter des fenêtres au groupe" } else { "Réunir des fenêtres en onglets" };
        c.text(head, Rect::new(s(20), s(8), whole.r, s(34)), Face::Strong, Align::Left, th.text);
        c.text(
            "Cliquez dans l'ordre voulu. Échap pour annuler.",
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
                c.text(&(n + 1).to_string(), tick, Face::Strong, Align::Center, th.bar);
            }
            c.icon(row.icon, r.l + s(44), r.t + s(12), s(20));
            let ink = if row.allowed { th.text } else { th.dim };
            c.text(
                &row.title,
                Rect::new(r.l + s(76), r.t + s(4), r.r - s(8), r.t + s(24)),
                Face::Text,
                Align::Left,
                ink,
            );
            let sub = if row.allowed {
                row.app.clone()
            } else {
                format!("{} (administrateur : non pris en charge)", row.app)
            };
            c.text(&sub, Rect::new(r.l + s(76), r.t + s(22), r.r - s(8), r.t + s(41)), Face::Text, Align::Left, th.dim);
        }
        c.fill(button, s(5), s(5), if ready { th.accent } else { th.line });
        let label = format!("Réunir ({})", self.picked.len());
        c.text(&label, button, Face::Strong, Align::Center, if ready { th.bar } else { th.dim });
        c.present(self.win, whole, s(10), s(10));
    }
}

impl App {
    pub(super) fn open_picker(&mut self, target: Option<u32>) {
        self.close_picker();
        let rows: Vec<Row> = win::applications()
            .into_iter()
            .filter(|&w| self.group_of(w).is_none())
            .map(|w| {
                let pid = w.owner_ids().0;
                let Look { title, icon } = self.look(w);
                let app = win::process_path(pid).map_or_else(|| "?".into(), |p| stem(&p).to_owned());
                Row { win: w, title, app, icon, allowed: !win::is_elevated(pid) }
            })
            .collect();
        let w = create_window("TabSpaceChoix", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        self.picker = Some(Picker::open(w, rows, target));
        // SAFETY: fenêtre de ce fil.
        unsafe { ShowWindow(w.hwnd(), SW_SHOWNOACTIVATE) };
        w.activate();
    }

    pub(super) fn close_picker(&mut self) {
        if let Some(p) = self.picker.take() {
            // SAFETY: fenêtre créée par `open_picker`, détruite une seule fois.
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
            WM_KEYDOWN if w == VK_ESCAPE as usize => Outcome::Cancel,
            WM_KEYDOWN if w == VK_RETURN as usize => p.accept(),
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
