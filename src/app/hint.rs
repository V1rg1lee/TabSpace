//! A few words at the bottom of the screen, for a moment: why a command did nothing, or what a corner is about to start.
//!
//! The window takes neither the keyboard nor the clicks, and exists only while it is seen.

use super::*;
use crate::model::input::Corner;
use windows_sys::Win32::UI::WindowsAndMessaging::{WS_EX_TOPMOST, WS_EX_TRANSPARENT};

/// Time to read a sentence.
const STAY_MS: u32 = 2200;
const HEIGHT: i32 = 40;
/// Distance to the sides of the screen, in a corner.
const CORNER_GAP: i32 = 28;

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
    /// `corner`: beside this one. Otherwise at the bottom.
    fn new(text: &str, m: Monitor, th: Theme, corner: Option<Corner>) -> Self {
        let win = create_window(
            "TabSpaceDock",
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
        );
        let s = |v| scale(v, m.dpi);
        let width = Canvas::new(1, 1, m.dpi).measure(text, Face::Text) + s(40);
        let (w, h) = (width.min(m.work.w() - s(40)), s(HEIGHT));
        let gap = s(CORNER_GAP);
        let (left, right) = (m.work.l + gap, m.work.r - gap - w);
        let (top, bottom) = (m.work.t + gap, m.work.b - gap - h);
        let (l, t) = match corner {
            Some(Corner::TopLeft) => (left, top),
            Some(Corner::TopRight) => (right, top),
            Some(Corner::BottomLeft) => (left, bottom),
            Some(Corner::BottomRight) => (right, bottom),
            None => (m.work.l + (m.work.w() - w) / 2, m.work.b - s(48) - h),
        };
        win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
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
        if win::foreground().covers_screen() {
            return;
        }
        self.hint = Some(Hint::new(text, self.screen_in_use(), self.theme, None));
        self.arm_shared(Shared::Hint, STAY_MS);
    }

    /// Says something that matters even over a full screen.
    pub(super) fn warn(&mut self, text: &str, ms: u32) {
        self.diary.note("a warning was shown over a full screen");
        self.hint = Some(Hint::new(text, self.screen_in_use(), self.theme, None));
        self.arm_shared(Shared::Hint, ms);
    }

    /// Says what the corner under the pointer is about to do.
    pub(super) fn say_in(&mut self, c: Corner, text: &str) {
        let (x, y) = win::cursor();
        self.hint = Some(Hint::new(text, Monitor::at_point(x, y), self.theme, Some(c)));
        self.arm_shared(Shared::Hint, STAY_MS);
    }
}
