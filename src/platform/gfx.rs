//! Small software drawing: smooth rounded shapes, GDI text and icons, layered window.
//!
//! Nothing is redrawn continuously: the image is produced on a change, then Windows keeps it.

use crate::model::geom::{Rect, scale};
use crate::platform::icon::Icon;
use crate::platform::window::{Win, wide};
use std::{mem, ptr, slice};
use windows_sys::Win32::Foundation::{POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, BitBlt,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS,
    DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FW_NORMAL, FW_SEMIBOLD,
    GdiFlush, GetDC, HBITMAP, HDC, HFONT, HGDIOBJ, ReleaseDC, SRCCOPY, SelectObject, SetBkMode, SetTextColor,
    TRANSPARENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DI_NORMAL, DrawIconEx, ULW_ALPHA, UpdateLayeredWindow};

/// Color 0xRRGGBB.
pub type Color = u32;

/// Font used for a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Text,
    Strong,
    Symbol,
}

/// Horizontal alignment of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

/// 32-bit image in memory, with the fonts of its density.
#[derive(Debug)]
pub struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    /// Size of `bitmap`. The image uses its top left part.
    room: (i32, i32),
    pub w: i32,
    pub h: i32,
    pub dpi: u32,
    fonts: [HFONT; 3],
}

/// Room is added by this many pixels, so that a window being stretched rarely needs a new bitmap.
const STEP: i32 = 256;

const fn roomy(w: i32) -> i32 {
    (w + STEP - 1) / STEP * STEP
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: objects created by `Canvas::new` and freed only once.
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
            for f in self.fonts {
                DeleteObject(f);
            }
        }
    }
}

impl Canvas {
    pub fn new(w: i32, h: i32, dpi: u32) -> Self {
        let font = |name: &str, px: i32, weight: u32| {
            let name = wide(name);
            // SAFETY: the name is zero-terminated and alive during the call.
            unsafe {
                CreateFontW(
                    -scale(px, dpi),
                    0,
                    0,
                    0,
                    weight as i32,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    ANTIALIASED_QUALITY as u32,
                    0,
                    name.as_ptr(),
                )
            }
        };
        let fonts = [
            font("Segoe UI Variable Text", 12, FW_NORMAL),
            font("Segoe UI Variable Text", 12, FW_SEMIBOLD),
            font("Segoe Fluent Icons", 10, FW_NORMAL),
        ];
        let (w, h) = (w.clamp(1, 16_384), h.clamp(1, 16_384));
        let room = (roomy(w), h);
        // SAFETY: the context and the bitmap are freed by `drop`, the text mode has no pointer.
        let (dc, (bitmap, bits), old) = unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            let image = Self::bitmap(dc, room);
            let old = SelectObject(dc, image.0);
            SetBkMode(dc, TRANSPARENT as i32);
            (dc, image, old)
        };
        Self { dc, bitmap, old, bits, room, w, h, dpi, fonts }
    }

    /// New bitmap of `room` pixels.
    fn bitmap(dc: HDC, room: (i32, i32)) -> (HBITMAP, *mut u32) {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: room.0,
                biHeight: -room.1,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = ptr::null_mut();
        // SAFETY: complete header; Windows allocates the pixels and sets `bits`.
        let bitmap = unsafe { CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0) };
        assert!(!bits.is_null(), "image of {} x {} pixels refused by Windows", room.0, room.1);
        (bitmap, bits.cast())
    }

    /// Changes the size of the image, which must then be drawn again entirely.
    pub fn resize(&mut self, w: i32, h: i32) {
        (self.w, self.h) = (w.clamp(1, 16_384), h.clamp(1, 16_384));
        if self.w <= self.room.0 && self.h <= self.room.1 {
            return;
        }
        self.room = (roomy(self.w), self.h);
        let (bitmap, bits) = Self::bitmap(self.dc, self.room);
        // SAFETY: the new bitmap takes the place of the old one in the context before that one is freed.
        unsafe {
            SelectObject(self.dc, bitmap);
            DeleteObject(self.bitmap);
        }
        (self.bitmap, self.bits) = (bitmap, bits);
    }

    fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: `bits` points to the pixels of `room`, owned by `bitmap`; GdiFlush ends pending drawing,
        // and `&mut self` forbids any other access.
        unsafe {
            GdiFlush();
            slice::from_raw_parts_mut(self.bits, (self.room.0 * self.room.1) as usize)
        }
    }

    /// Fills a rectangle with rounded top and bottom corners and smooth edges.
    pub fn fill(&mut self, r: Rect, top: i32, bottom: i32, color: Color) {
        let (w, h, stride) = (self.w, self.h, self.room.0);
        let (left, right) = (r.l.max(0), r.r.min(w));
        if left >= right {
            return;
        }
        let px = self.pixels();
        for y in r.t.max(0)..r.b.min(h) {
            let line = &mut px[(y * stride + left) as usize..(y * stride + right) as usize];
            if y >= r.t + top && y < r.b - bottom {
                line.fill(color);
                continue;
            }
            for (x, p) in (left..).zip(line) {
                *p = mix(*p, color, coverage(r, top, bottom, x, y));
            }
        }
    }

    pub fn text(&mut self, s: &str, r: Rect, face: Face, align: Align, color: Color) {
        let mut rc = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        let s: Vec<u16> = s.encode_utf16().collect();
        let side = if align == Align::Center { DT_CENTER } else { DT_LEFT };
        let flags = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | side;
        let bgr = (color & 0xff) << 16 | (color & 0xff00) | (color >> 16 & 0xff);
        // SAFETY: the length of the text is given; DT_END_ELLIPSIS without MODIFYSTRING does not
        // write into it.
        unsafe {
            SelectObject(self.dc, self.fonts[face as usize]);
            SetTextColor(self.dc, bgr);
            DrawTextW(self.dc, s.as_ptr(), s.len() as i32, &mut rc, flags);
        }
    }

    /// Font of this density, which lives as long as the image.
    pub fn font(&self, face: Face) -> HFONT {
        self.fonts[face as usize]
    }
    /// Width of a text on one line.
    pub fn measure(&self, s: &str, face: Face) -> i32 {
        let (mut rc, s) = (RECT::default(), s.encode_utf16().collect::<Vec<u16>>());
        // SAFETY: the length of the text is given; DT_CALCRECT only fills `rc`.
        unsafe {
            SelectObject(self.dc, self.fonts[face as usize]);
            DrawTextW(self.dc, s.as_ptr(), s.len() as i32, &mut rc, DT_SINGLELINE | DT_NOPREFIX | DT_CALCRECT);
        }
        rc.right
    }

    /// Copies the image into an ordinary window.
    pub fn copy_to(&self, to: Win) {
        // SAFETY: context of our own window, given back at once.
        unsafe {
            let dc = GetDC(to.hwnd());
            BitBlt(dc, 0, 0, self.w, self.h, self.dc, 0, 0, SRCCOPY);
            ReleaseDC(to.hwnd(), dc);
        }
    }

    pub fn icon(&mut self, icon: Option<&Icon>, x: i32, y: i32, size: i32) {
        let Some(icon) = icon else { return };
        // SAFETY: the icon belongs to us and lives during the call.
        unsafe { DrawIconEx(self.dc, x, y, icon.handle(), size, size, 0, ptr::null_mut(), DI_NORMAL) };
    }

    /// Shows the image in a layered window, cut out by `shape` with rounded corners. With `at`, the window takes
    /// that place and the size of the image in the same step: the screen never shows one without the other.
    pub fn present(&mut self, to: Win, at: Option<(i32, i32)>, shape: Rect, top: i32, bottom: i32) {
        let (w, h, stride) = (self.w, self.h, self.room.0);
        let whole = shape == Rect::new(0, 0, w, h);
        for (y, line) in (0..h).zip(self.pixels().chunks_exact_mut(stride as usize)) {
            let line = &mut line[..w as usize];
            if whole && y >= top && y < h - bottom {
                line.iter_mut().for_each(|p| *p |= 0xff00_0000);
                continue;
            }
            for (x, p) in (0..).zip(line) {
                let a = coverage(shape, top, bottom, x, y);
                *p = mix(0, *p & 0xff_ffff, a) | a << 24;
            }
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (size, zero) = (SIZE { cx: self.w, cy: self.h }, POINT::default());
        let at = at.map(|(x, y)| POINT { x, y });
        let place = at.as_ref().map_or(ptr::null(), ptr::from_ref);
        // SAFETY: all the structures live during the call.
        unsafe {
            UpdateLayeredWindow(to.hwnd(), ptr::null_mut(), place, &size, self.dc, &zero, 0, &blend, ULW_ALPHA);
        }
    }
}

/// Part of the pixel (0 to 255) covered by a rectangle with rounded corners.
fn coverage(r: Rect, top: i32, bottom: i32, x: i32, y: i32) -> u32 {
    if !r.contains(x, y) {
        return 0;
    }
    let radius = if y < r.t + top {
        top
    } else if y >= r.b - bottom {
        bottom
    } else {
        return 255;
    };
    let cx = if x < r.l + radius {
        r.l + radius
    } else if x >= r.r - radius {
        r.r - radius
    } else {
        return 255;
    };
    let cy = if y < r.t + top { r.t + top } else { r.b - bottom };
    let (dx, dy) = (x as f32 + 0.5 - cx as f32, y as f32 + 0.5 - cy as f32);
    ((radius as f32 - dx.hypot(dy) + 0.5).clamp(0.0, 1.0) * 255.0) as u32
}

/// Mixes two colors; `a` from 0 (all `under`) to 255 (all `over`).
pub fn mix(under: u32, over: u32, a: u32) -> u32 {
    let ch = |s: u32| ((under >> s & 0xff) * (255 - a) + (over >> s & 0xff) * a + 127) / 255;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resized_image_is_drawn_like_a_new_one() {
        let draw = |c: &mut Canvas| -> Vec<u32> {
            let all = Rect::new(0, 0, c.w, c.h);
            c.fill(all, 0, 0, 0x20_3040);
            c.fill(Rect::new(20, 5, c.w - 20, c.h), 8, 0, 0xff_ffff);
            let (w, stride) = (c.w as usize, c.room.0 as usize);
            c.pixels().chunks(stride).flat_map(|l| l[..w].to_vec()).collect()
        };
        let mut c = Canvas::new(300, 40, 96);
        let first = draw(&mut c);
        for (w, h) in [(620, 40), (150, 40), (150, 60), (300, 40)] {
            c.resize(w, h);
            assert_eq!(draw(&mut c), draw(&mut Canvas::new(w, h, 96)), "{w} x {h}");
        }
        assert_eq!(draw(&mut c), first);
    }

    #[test]
    fn corners_are_cut_and_the_middle_is_full() {
        let r = Rect::new(0, 0, 100, 40);
        assert_eq!(coverage(r, 8, 0, 0, 0), 0);
        assert_eq!(coverage(r, 8, 0, 0, 39), 255);
        assert_eq!(coverage(r, 8, 0, 50, 0), 255);
        assert_eq!(coverage(r, 8, 0, 100, 10), 0);
    }

    #[test]
    fn mixing_reaches_both_ends() {
        assert_eq!(mix(0x102030, 0xa0b0c0, 0), 0x102030);
        assert_eq!(mix(0x102030, 0xa0b0c0, 255), 0xa0b0c0);
    }
}
