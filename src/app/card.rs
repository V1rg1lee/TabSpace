//! Small card showing a window: its icon, its title, and its live image composed by Windows.
//!
//! DWM draws the image straight on the screen. TabSpace never reads, keeps or stores it.

use super::*;
use crate::platform::icon::Icon;
use windows_sys::Win32::Foundation::{RECT, SIZE};
use windows_sys::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmQueryThumbnailSourceSize, DwmRegisterThumbnail,
    DwmSetWindowAttribute, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowDisplayAffinity, WDA_NONE, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};

const WIDTH: i32 = 264;
const HEAD: i32 = 36;
const NOTE: i32 = 28;
const PAD: i32 = 8;

/// What a card shows under its title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Picture {
    /// The window as it is now.
    Live,
    None,
}

/// Shown card, removed from the screen with its value.
#[derive(Debug)]
pub(super) struct Card {
    win: Win,
    of: Win,
    note: String,
    canvas: Canvas,
    /// Image composed by DWM, 0 if there is none.
    image: isize,
}

impl Drop for Card {
    fn drop(&mut self) {
        // SAFETY: image and window created by `new`, given back only once.
        unsafe {
            if self.image != 0 {
                DwmUnregisterThumbnail(self.image);
            }
            DestroyWindow(self.win.hwnd());
        }
    }
}

/// True if the application lets its content be shown elsewhere than in its own window.
pub(super) fn may_show(w: Win) -> bool {
    let mut affinity = 0;
    // SAFETY: `affinity` is valid for writing.
    unsafe { GetWindowDisplayAffinity(w.hwnd(), &mut affinity) == 0 || affinity == WDA_NONE }
}

impl Card {
    pub fn new(
        of: Win,
        (icon, title): (Option<&Icon>, &str),
        note: &str,
        dpi: u32,
        th: Theme,
        picture: Picture,
    ) -> Self {
        let s = |v| scale(v, dpi);
        let win =
            create_window("TabSpaceCard", WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT);
        let (mut image, mut full) = (0isize, SIZE::default());
        // SAFETY: windows alive during the calls, pointers valid for writing.
        unsafe {
            let round = DWMWCP_ROUND;
            DwmSetWindowAttribute(win.hwnd(), DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const round).cast(), 4);
            if picture == Picture::Live && may_show(of) && DwmRegisterThumbnail(win.hwnd(), of.hwnd(), &mut image) >= 0
            {
                DwmQueryThumbnailSourceSize(image, &mut full);
            }
        }
        let foot = if note.is_empty() { 0 } else { s(NOTE) };
        let (w, shown) = (s(WIDTH), image != 0 && full.cx > 0 && full.cy > 0);
        let room = (w - 2 * s(PAD), s(170));
        let ratio = (f64::from(room.0) / f64::from(full.cx.max(1))).min(f64::from(room.1) / f64::from(full.cy.max(1)));
        let size = ((f64::from(full.cx) * ratio) as i32, (f64::from(full.cy) * ratio) as i32);
        let h = s(HEAD) + foot + if shown { size.1 + s(PAD) } else { 0 };
        let mut c = Canvas::new(w, h, dpi);
        c.fill(Rect::new(0, 0, w, h), 0, 0, th.tab);
        c.icon(icon, s(12), s(10), s(16));
        c.text(&bidi::name(title), Rect::new(s(36), 0, w - s(12), s(HEAD)), Face::Text, Align::Left, th.text);
        if shown {
            let l = (w - size.0) / 2;
            let place = RECT { left: l, top: s(HEAD), right: l + size.0, bottom: s(HEAD) + size.1 };
            let p = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
                rcDestination: place,
                opacity: 255,
                fVisible: 1,
                ..Default::default()
            };
            // SAFETY: complete structure, image registered above.
            unsafe { DwmUpdateThumbnailProperties(image, &p) };
        }
        if foot > 0 {
            c.text(note, Rect::new(s(12), h - foot, w - s(12), h), Face::Strong, Align::Start, th.text);
        }
        Self { win, of, note: note.to_owned(), canvas: c, image }
    }

    /// True if this card already says all this.
    pub fn shows(&self, of: Win, note: &str, dpi: u32) -> bool {
        self.of == of && self.note == note && self.canvas.dpi == dpi
    }
    pub fn size(&self) -> (i32, i32) {
        (self.canvas.w, self.canvas.h)
    }
    pub fn about(&self) -> Win {
        self.of
    }
    pub fn paint(&self) {
        self.canvas.copy_to(self.win);
    }

    /// Shows the card with its corner at (x, y), or as close as the screen allows.
    pub fn place(&self, x: i32, y: i32) {
        let r = Rect::new(x, y, x + self.canvas.w, y + self.canvas.h);
        self.win.place_own(bring_into(r, Monitor::at_point(x, y).work), ZOrder::Keep);
        if !self.win.visible() {
            // SAFETY: window of this thread.
            unsafe { ShowWindow(self.win.hwnd(), SW_SHOWNOACTIVATE) };
            self.paint();
        }
    }
}
