//! Small software drawing: smooth rounded shapes, GDI text and icons, layered window.
//!
//! Nothing is redrawn continuously: the image is produced on a change, then Windows keeps it.

use crate::model::geom::{Rect, scale};
use crate::platform::icon::Icon;
use crate::platform::window::{Win, wide};
use std::{mem, ptr, slice};
use windows_sys::Win32::Foundation::{POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FW_NORMAL, FW_SEMIBOLD, GdiFlush,
    HBITMAP, HDC, HFONT, HGDIOBJ, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DI_NORMAL, DrawIconEx, ULW_ALPHA, UpdateLayeredWindow};

/// Couleur 0xRRVVBB.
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
    pub w: i32,
    pub h: i32,
    fonts: [HFONT; 3],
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
        let (w, h) = (w.clamp(1, 16_384), h.clamp(1, 16_384));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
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
        let mut bits = ptr::null_mut();
        // SAFETY: complete header; Windows allocates `w * h` pixels and sets `bits`.
        let (dc, bitmap, old) = unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            (dc, bitmap, old)
        };
        assert!(!bits.is_null(), "image of {w} x {h} pixels refused by Windows");
        Self { dc, bitmap, old, bits: bits.cast(), w, h, fonts }
    }

    fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: `bits` points to `w * h` pixels owned by `bitmap`; GdiFlush ends pending drawing,
        // and `&mut self` forbids any other access.
        unsafe {
            GdiFlush();
            slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize)
        }
    }

    /// Fills a rectangle with rounded top and bottom corners and smooth edges.
    pub fn fill(&mut self, r: Rect, top: i32, bottom: i32, color: Color) {
        let (w, h) = (self.w, self.h);
        let px = self.pixels();
        for y in r.t.max(0)..r.b.min(h) {
            for x in r.l.max(0)..r.r.min(w) {
                let a = coverage(r, top, bottom, x, y);
                if a > 0 {
                    let p = &mut px[(y * w + x) as usize];
                    *p = mix(*p, color, a);
                }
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

    pub fn icon(&mut self, icon: Option<&Icon>, x: i32, y: i32, size: i32) {
        let Some(icon) = icon else { return };
        // SAFETY: the icon belongs to us and lives during the call.
        unsafe { DrawIconEx(self.dc, x, y, icon.handle(), size, size, 0, ptr::null_mut(), DI_NORMAL) };
    }

    /// Shows the image in a layered window, cut out by `shape` with rounded corners.
    pub fn present(&mut self, to: Win, shape: Rect, top: i32, bottom: i32) {
        let w = self.w;
        for (i, p) in self.pixels().iter_mut().enumerate() {
            let a = coverage(shape, top, bottom, i as i32 % w, i as i32 / w);
            *p = mix(0, *p & 0xff_ffff, a) | a << 24;
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let (size, zero) = (SIZE { cx: self.w, cy: self.h }, POINT::default());
        // SAFETY: all the structures live during the call.
        unsafe {
            UpdateLayeredWindow(to.hwnd(), ptr::null_mut(), ptr::null(), &size, self.dc, &zero, 0, &blend, ULW_ALPHA);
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
