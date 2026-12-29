//! Navigator: the Spaces, the groups that live there, and the way to go from one to another.
//!
//! A small window made when it is asked for and destroyed when it loses the keyboard: closed, it costs nothing.

use super::*;
use crate::model::bar::reveal;
use space::Destination;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F2, VK_RETURN, VK_UP};
use windows_sys::Win32::UI::WindowsAndMessaging::{WA_INACTIVE, WS_EX_TOPMOST};

const WIDTH: i32 = 460;
const HEADER: i32 = 60;
const ROW: i32 = 52;
const LAST: i32 = 44;
const FOOT: i32 = 12;
/// Most icons shown for a Space.
const ICONS: usize = 6;

/// A Space on offer.
#[derive(Debug)]
struct Row {
    id: u128,
    name: String,
    /// Its groups, in a few words.
    groups: String,
    /// Windows whose icon stands for the groups.
    wins: Vec<Win>,
}

/// Effect of an action in the navigator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Stay,
    Close,
    Go(u128),
    Rename(u128),
    New,
}

#[derive(Debug)]
pub(super) struct Navigator {
    win: Win,
    rows: Vec<Row>,
    current: u128,
    /// Selected row; the one after the last Space makes a new one.
    at: usize,
    first: usize,
    shown: usize,
    /// Last place of the pointer. Windows also says that it moves when a window appears under it: the selection of the
    /// keyboard must not follow a mouse that nobody touches.
    pointer: (i32, i32),
    canvas: Canvas,
}

impl Drop for Navigator {
    fn drop(&mut self) {
        // SAFETY: window created by `open_navigator`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Navigator {
    fn new(win: Win, rows: Vec<Row>, current: u128) -> Self {
        let (x, y) = win::cursor();
        let m = Monitor::at_point(x, y);
        let s = |v| scale(v, m.dpi);
        let room = ((m.work.h() - s(HEADER + LAST + FOOT + 40)) / s(ROW)).max(1) as usize;
        let shown = rows.len().clamp(1, room.min(9));
        let (w, h) = (s(WIDTH), s(HEADER + LAST + FOOT) + s(ROW) * shown as i32);
        let (l, t) = (m.work.l + (m.work.w() - w) / 2, m.work.t + (m.work.h() - h) / 2);
        win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
        let at = rows.iter().position(|r| r.id == current).unwrap_or(0);
        let mut n = Self { win, rows, current, at, first: 0, shown, pointer: (x, y), canvas: Canvas::new(w, h, m.dpi) };
        n.reveal();
        n
    }
    fn reveal(&mut self) {
        self.first = reveal(self.first, self.shown, self.at.min(self.rows.len().saturating_sub(1)));
    }
    /// Place of row `i` in the window, if it is shown.
    fn place(&self, i: usize) -> Option<Rect> {
        let s = |v| scale(v, self.canvas.dpi);
        let bottom = s(HEADER) + s(ROW) * self.shown as i32;
        let (t, h) = if i == self.rows.len() {
            (bottom, s(LAST))
        } else {
            let line = i.checked_sub(self.first).filter(|&l| l < self.shown)?;
            (s(HEADER) + s(ROW) * line as i32, s(ROW))
        };
        Some(Rect::new(s(12), t, self.canvas.w - s(12), t + h))
    }
    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..=self.rows.len()).find(|&i| self.place(i).is_some_and(|r| r.contains(x, y)))
    }
    fn accept(&self) -> Outcome {
        self.rows.get(self.at).map_or(Outcome::New, |r| Outcome::Go(r.id))
    }
    fn key(&mut self, vk: u16) -> Outcome {
        match vk {
            VK_ESCAPE => return Outcome::Close,
            VK_RETURN => return self.accept(),
            VK_F2 => return self.rows.get(self.at).map_or(Outcome::Stay, |r| Outcome::Rename(r.id)),
            VK_DOWN => self.at = (self.at + 1).min(self.rows.len()),
            VK_UP => self.at = self.at.saturating_sub(1),
            // The digits of the row above the letters, then those of the keypad.
            0x31..=0x39 | 0x61..=0x69 => {
                let i = usize::from(vk & 0xf) - 1;
                return self.rows.get(i).map_or(Outcome::Stay, |r| Outcome::Go(r.id));
            }
            _ => return Outcome::Stay,
        }
        self.reveal();
        Outcome::Stay
    }

    fn draw(&mut self, th: Theme, reg: &Registry) {
        let dpi = self.canvas.dpi;
        let s = |v| scale(v, dpi);
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        let places: Vec<Option<Rect>> = (0..=self.rows.len()).map(|i| self.place(i)).collect();
        let c = &mut self.canvas;
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, whole.r - 1, whole.b - 1), s(10), s(10), th.bar);
        c.text(tr!("navigator.title"), Rect::new(s(24), s(8), whole.r, s(34)), Face::Strong, Align::Left, th.text);
        let help = Rect::new(s(24), s(30), whole.r - s(12), s(54));
        c.text(tr!("navigator.help"), help, Face::Text, Align::Left, th.dim);
        for (i, r) in places.iter().enumerate().filter_map(|(i, p)| p.map(|p| (i, p))) {
            if i == self.at {
                c.fill(Rect::new(r.l, r.t + s(2), r.r, r.b - s(2)), s(6), s(6), th.tab);
            }
            let mark = Rect::new(r.l + s(12), (r.t + r.b) / 2 - s(12), r.l + s(36), (r.t + r.b) / 2 + s(12));
            let Some(row) = self.rows.get(i) else {
                c.text("\u{e710}", mark, Face::Symbol, Align::Center, th.dim);
                c.text(tr!("spaces.new"), Rect::new(r.l + s(48), r.t, r.r, r.b), Face::Text, Align::Left, th.text);
                continue;
            };
            let here = row.id == self.current;
            c.fill(mark, s(6), s(6), if here { th.accent } else { th.line });
            let ink = if here { th.on_accent } else { th.text };
            c.text(&(i + 1).to_string(), mark, Face::Strong, Align::Center, ink);
            let icons = row.wins.len().min(ICONS) as i32;
            let right = r.r - s(12) - icons * s(24);
            let line = |t, b| Rect::new(r.l + s(48), r.t + s(t), right - s(8), r.t + s(b));
            let name =
                if here { format!("{} (current)", bidi::name(&row.name)) } else { bidi::name(&row.name).into_owned() };
            c.text(&name, line(7, 27), Face::Strong, Align::Left, th.text);
            c.text(&row.groups, line(26, 45), Face::Text, Align::Left, th.dim);
            for (k, &w) in row.wins.iter().take(ICONS).enumerate() {
                let icon = reg.get(w).and_then(|m| m.icon.as_ref());
                c.icon(icon, right + s(24) * k as i32 + s(4), (r.t + r.b) / 2 - s(8), s(16));
            }
        }
        c.present(self.win, None, whole, s(10), s(10));
    }
}

impl App {
    /// Opens the navigator, or closes it if it is there.
    pub(super) fn open_navigator(&mut self) {
        if self.navigator.take().is_some() {
            return;
        }
        self.close_picker();
        self.end_rename(true);
        self.layout = Layout::read();
        let Some(l) = &self.layout else {
            return self.notify(tr!("navigator.no-spaces-yet"));
        };
        let row = |id: u128| {
            let here = || (0..self.groups.len()).filter(|&g| self.groups[g].space == id);
            let groups: Vec<String> =
                here().map(|g| format!("{} ({})", self.label(g), self.groups[g].tabs.len())).collect();
            Row {
                id,
                name: l.label(id).unwrap_or_default(),
                groups: if groups.is_empty() { tr!("navigator.no-group").into() } else { groups.join(" \u{b7} ") },
                wins: here().flat_map(|g| self.groups[g].tabs.items()).copied().collect(),
            }
        };
        let rows = l.desktops().iter().map(|d| row(d.id)).collect();
        let w = create_window("TabSpaceNavigator", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        let mut n = Navigator::new(w, rows, l.current());
        n.draw(self.theme, &self.reg);
        // SAFETY: window of this thread.
        unsafe { ShowWindow(w.hwnd(), SW_SHOWNOACTIVATE) };
        w.activate();
        self.navigator = Some(n);
    }

    pub(super) fn on_navigator(&mut self, m: u32, w: usize, x: i32, y: i32) {
        let Some(n) = self.navigator.as_mut() else { return };
        let before = (n.at, n.first);
        let out = match m {
            WM_MOUSEMOVE => {
                if std::mem::replace(&mut n.pointer, win::cursor()) != win::cursor() {
                    n.at = n.row_at(x, y).unwrap_or(n.at);
                }
                Outcome::Stay
            }
            WM_LBUTTONUP => match n.row_at(x, y) {
                Some(i) => {
                    n.at = i;
                    n.accept()
                }
                None => Outcome::Stay,
            },
            WM_MOUSEWHEEL => {
                let last = n.rows.len().saturating_sub(n.shown);
                let up = (w >> 16) as i16 > 0;
                n.first = if up { n.first.saturating_sub(1) } else { (n.first + 1).min(last) };
                Outcome::Stay
            }
            WM_KEYDOWN => n.key(w as u16),
            WM_ACTIVATE if w as u32 & 0xffff == WA_INACTIVE => Outcome::Close,
            _ => Outcome::Stay,
        };
        if out == Outcome::Stay {
            if (n.at, n.first) != before {
                n.draw(self.theme, &self.reg);
            }
            return;
        }
        let dpi = n.canvas.dpi;
        let field = n.place(n.at).zip(n.win.rect()).map(|(r, w)| r.offset(w.l, w.t));
        let icons = n.rows.get(n.at).map_or(0, |row| row.wins.len().min(ICONS) as i32);
        let navigator = self.navigator.take();
        match out {
            Outcome::Go(id) => self.go_to_space(id),
            Outcome::New => self.new_space(String::new()),
            Outcome::Rename(id) => {
                let name = self.layout.iter().flat_map(Layout::desktops).find(|d| d.id == id).map(|d| d.name.clone());
                if let (Some(r), Some(name)) = (field, name) {
                    let s = |x| scale(x, dpi);
                    let line = Rect::new(r.l + s(48), r.t + s(7), r.r - s(12) - icons * s(24) - s(8), r.t + s(27));
                    let label = rename::Label::new(line, self.theme.tab, self.theme.text);
                    self.open_field(rename::Named::Space(id), label, dpi, &name);
                    if let Some(editor) = &mut self.rename {
                        editor.navigator = navigator;
                    }
                }
            }
            Outcome::Stay | Outcome::Close => {}
        }
    }

    /// Creates a Space at the request of the user, and goes there.
    pub(super) fn new_space(&mut self, name: String) {
        self.ask(move || {
            let id = Helper::create(&name);
            space::Reply::Created(id, id.is_some_and(Helper::switch))
        });
    }

    /// Goes to a Space. Without the helper, Windows goes there by itself to show a window that is there.
    pub(super) fn go_to_space(&mut self, id: u128) {
        if id == self.here() {
            return;
        }
        if self.spaces_ok {
            return self.ask(move || space::Reply::Switched(id, Helper::switch(id)));
        }
        self.go_by_a_window(id);
    }

    pub(super) fn go_by_a_window(&mut self, id: u128) {
        match self.groups.iter().find(|g| g.space == id && !g.minimized) {
            Some(g) => {
                g.tabs.active().activate();
            }
            None => self.notify(tr!("navigator.no-answer")),
        }
    }

    /// Moves a group where its last session left it, if the user asked for that and the Space still exists.
    pub(super) fn back_to_space(&mut self, g: usize, saved: Option<&session::Space>) {
        let Some(l) = self.layout.as_ref().filter(|_| self.settings.to_spaces) else { return };
        let all: Vec<(u128, &str)> = l.desktops().iter().map(|d| (d.id, d.name.as_str())).collect();
        if let Some(id) = saved.and_then(|s| s.find(&all)) {
            self.send_to_space(g, Destination::Known(id));
        }
    }
}
