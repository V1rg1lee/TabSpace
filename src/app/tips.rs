//! A few words beside a group, said once: what to do with the first one, and why groups came back at startup.

use super::*;
use crate::model::text;
use crate::platform::gfx::mix;
use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowTextW, WS_EX_TOPMOST};

const WIDTH: i32 = 340;
const PAD: i32 = 16;
const LINE: i32 = 19;
const BUTTON: i32 = 30;
/// Time to read it. Nothing else on the screen waits for an answer.
const SHOWN_MS: u32 = 45_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Understood,
    /// Takes back what TabSpace did by itself.
    DissolveAll,
}

/// Shown tip, removed from the screen with its value.
#[derive(Debug)]
pub(super) struct Bubble {
    pub win: Win,
    tip: Tip,
    gid: u32,
    title: String,
    /// Each one with its distance from the top.
    lines: Vec<(i32, String)>,
    buttons: Vec<(Answer, String, Rect)>,
    hot: Option<usize>,
    pressed: Option<usize>,
    canvas: Canvas,
}

impl Drop for Bubble {
    fn drop(&mut self) {
        // SAFETY: window created by `new`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Bubble {
    fn new(tip: Tip, gid: u32, dpi: u32, title: String, says: &[&str], answers: &[(Answer, &str)]) -> Self {
        let s = |v| scale(v, dpi);
        let (w, pad) = (s(WIDTH), s(PAD));
        let ruler = Canvas::new(1, 1, dpi);
        let mut y = pad + s(LINE) + s(6);
        let mut lines = Vec::new();
        for what in says {
            for l in manager::lines_of(what, |t| ruler.measure(t, Face::Text) <= w - 2 * pad) {
                lines.push((y, l));
                y += s(LINE);
            }
            y += s(6);
        }
        y += s(4);
        let mut r = w - pad;
        let mut buttons = Vec::new();
        for &(answer, label) in answers {
            let wide = ruler.measure(label, Face::Text) + s(28);
            let at = Rect::new(r - wide, y, r, y + s(BUTTON));
            buttons.push((answer, label.to_owned(), text::Direction::current().place(Rect::new(0, 0, w, 0), at)));
            r -= wide + s(8);
        }
        let canvas = Canvas::new(w, y + s(BUTTON) + pad, dpi);
        let win = create_window("TabSpaceTip", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE);
        // Screen readers cannot read a drawing.
        let spoken = format!("{title} {}", says.join(" "));
        // SAFETY: zero-terminated text, window of this thread.
        unsafe { SetWindowTextW(win.hwnd(), super::wide(&spoken).as_ptr()) };
        Self { win, tip, gid, title, lines, buttons, hot: None, pressed: None, canvas }
    }

    fn draw(&mut self, th: Theme) {
        let c = &mut self.canvas;
        let (dpi, all) = (c.dpi, Rect::new(0, 0, c.w, c.h));
        let s = |v| scale(v, dpi);
        let inside = Rect::new(1, 1, all.r - 1, all.b - 1);
        let (pad, round) = (s(PAD), s(8));
        c.fill(all, 0, 0, th.accent);
        c.fill(inside, round, round, th.tab);
        let line = |y| Rect::new(pad, y, all.r - pad, y + s(LINE));
        c.text(&self.title, line(pad), Face::Strong, Align::Start, th.text);
        for (y, l) in &self.lines {
            c.text(l, line(*y), Face::Text, Align::Start, th.text);
        }
        for (i, (answer, label, r)) in self.buttons.iter().enumerate() {
            let main = *answer == Answer::Understood;
            let (back, ink) = if main { (th.accent, th.on_accent) } else { (th.hover, th.text) };
            let back = if self.hot == Some(i) { mix(back, ink, 30) } else { back };
            c.fill(*r, s(5), s(5), back);
            c.text(label, *r, Face::Text, Align::ReadingCenter, ink);
        }
        c.present(self.win, None, all, round, round);
    }

    /// Beside the bar, on the side of the windows.
    fn place(&self, strip: Rect, side: Side) {
        let (w, h, gap) = (self.canvas.w, self.canvas.h, scale(10, self.canvas.dpi));
        let start = if text::Direction::current() == text::Direction::Rtl { strip.r - gap - w } else { strip.l + gap };
        let (x, y) = match side {
            Side::Top => (start, strip.b + gap),
            Side::Bottom => (start, strip.t - gap - h),
            Side::Left => (strip.r + gap, strip.t + gap),
            Side::Right => (strip.l - gap - w, strip.t + gap),
        };
        let r = bring_into(Rect::new(x, y, x + w, y + h), Monitor::at_rect(strip).work);
        self.win.place_own(r, ZOrder::Front);
    }

    pub(super) fn dump(&self, out: &mut String) {
        let at = self.win.rect().unwrap_or_default();
        for (answer, _, r) in &self.buttons {
            let r = r.offset(at.l, at.t);
            let _ = writeln!(out, "tip {} {:?} {answer:?} {},{},{},{}", self.win.0, self.tip, r.l, r.t, r.r, r.b);
        }
    }
}

impl App {
    /// Says something beside the last group, unless it was said before.
    pub(super) fn tell(&mut self, tip: Tip) {
        // They would cover what the scenarios click: a test that wants them says so.
        let wanted = !isolation::is_test() || std::env::var_os("TABSPACE_TIPS").is_some();
        if !wanted || self.settings.has_seen(tip) || self.overview.is_some() {
            return;
        }
        let Some(g) = (0..self.groups.len()).rev().find(|&g| self.groups[g].bar_shown) else { return };
        let dpi = self.groups[g].monitor().dpi;
        let understood = (Answer::Understood, tr!("tips.understood"));
        let gid = self.groups[g].id;
        let bubble = match tip {
            Tip::Windows => return,
            Tip::Group => Bubble::new(
                tip,
                gid,
                dpi,
                tr!("tips.group.title").into(),
                &[tr!("tips.group.detach"), tr!("tips.group.menu"), tr!("tips.group.maximize")],
                &[understood],
            ),
            Tip::Restored => Bubble::new(
                tip,
                gid,
                dpi,
                ui_trn!("tips.restored.title", self.groups.len()),
                &[tr!("tips.restored.why"), tr!("tips.restored.settings")],
                &[understood, (Answer::DissolveAll, tr!("tips.restored.undo"))],
            ),
        };
        self.tip = Some(bubble);
        self.draw_tip();
        self.follow_tip(g);
        if let Some(t) = &self.tip {
            // SAFETY: window of this thread.
            unsafe { ShowWindow(t.win.hwnd(), SW_SHOWNOACTIVATE) };
        }
        self.arm_shared(Shared::Tip, SHOWN_MS);
        self.settings.see(tip);
        self.save_settings();
    }

    fn draw_tip(&mut self) {
        let theme = self.theme;
        if let Some(t) = &mut self.tip {
            t.draw(theme);
        }
    }

    /// The bar of group `g` moved: what is said about it goes along.
    pub(super) fn follow_tip(&self, g: usize) {
        let gr = &self.groups[g];
        if let Some(t) = self.tip.as_ref().filter(|t| t.gid == gr.id)
            && let Some(bar) = gr.bar.rect()
        {
            t.place(gr.strip().0.offset(bar.l, bar.t), gr.stance.side);
        }
    }

    /// Nothing is said about a group that is not on the screen.
    pub(super) fn mind_tip(&mut self) {
        let groups = &self.groups;
        if self.tip.take_if(|t| !groups.iter().any(|g| g.id == t.gid && g.bar_shown)).is_some() {
            self.diary.note("tip removed with its group");
        }
    }

    pub(super) fn on_tip(&mut self, m: u32, x: i32, y: i32) {
        let Some(t) = &mut self.tip else { return };
        let hit = t.buttons.iter().position(|b| b.2.contains(x, y));
        match m {
            WM_MOUSEMOVE | WM_MOUSELEAVE => {
                let hot = if m == WM_MOUSELEAVE { None } else { hit };
                if m == WM_MOUSEMOVE {
                    bar::track_leave(t.win);
                }
                if t.hot != hot {
                    t.hot = hot;
                    self.draw_tip();
                }
            }
            WM_LBUTTONDOWN => t.pressed = hit,
            WM_LBUTTONUP => {
                let Some(i) = hit.filter(|_| hit == t.pressed.take()) else { return };
                let answer = t.buttons[i].0;
                self.tip = None;
                if answer == Answer::DissolveAll {
                    self.dissolve_all();
                }
            }
            _ => {}
        }
    }
}
