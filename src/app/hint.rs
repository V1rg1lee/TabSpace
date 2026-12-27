//! A few words at the bottom of the screen, for a moment: why a command did nothing, or what a corner is about to start.
//!
//! The window takes neither the keyboard nor the clicks, and exists only while it is seen.

use super::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{WS_EX_TOPMOST, WS_EX_TRANSPARENT};

/// Time to read a sentence.
const STAY_MS: u32 = 2200;
const HEIGHT: i32 = 40;

#[derive(Debug)]
pub(super) struct Hint {
    win: Win,
    pub text: String,
}

impl Drop for Hint {
    fn drop(&mut self) {
        // SAFETY: window created by `Hint::new`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Hint {
    fn new(text: &str, m: Monitor, th: Theme) -> Self {
        let win = create_window(
            "TabSpaceDock",
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
        );
        let s = |v| scale(v, m.dpi);
        let width = Canvas::new(1, 1, m.dpi).measure(text, Face::Text) + s(40);
        let (w, h) = (width.min(m.work.w() - s(40)), s(HEIGHT));
        let (l, b) = (m.work.l + (m.work.w() - w) / 2, m.work.b - s(48));
        win.place_own(Rect::new(l, b - h, l + w, b), ZOrder::Keep);
        let mut c = Canvas::new(w, h, m.dpi);
        let whole = Rect::new(0, 0, w, h);
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, w - 1, h - 1), s(8), s(8), th.bar);
        c.text(text, Rect::new(s(12), 0, w - s(12), h), Face::Text, Align::Center, th.text);
        c.present(win, None, whole, s(8), s(8));
        // SAFETY: window of this thread.
        unsafe { ShowWindow(win.hwnd(), SW_SHOWNOACTIVATE) };
        Self { win, text: text.to_owned() }
    }
}

impl App {
    /// Says something to the user for a moment, on the screen in use. Never over a game or a film.
    pub(super) fn say(&mut self, text: &str) {
        let front = win::foreground();
        if front != win::shell() && front.fullscreen() {
            return;
        }
        let at = front.visible_rect().filter(|r| r.w() > 0);
        let m = at.map_or_else(
            || {
                let (x, y) = win::cursor();
                Monitor::at_point(x, y)
            },
            Monitor::at_rect,
        );
        self.hint = Some(Hint::new(text, m, self.theme));
        self.arm_shared(Shared::Hint, STAY_MS);
    }
}
