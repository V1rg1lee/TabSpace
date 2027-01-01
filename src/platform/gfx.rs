//! Small software drawing: smooth rounded shapes, GDI text and icons, layered window.
//!
//! Nothing is redrawn continuously: the image is produced on a change, then Windows keeps it.

mod bidi;

use crate::model::geom::{Rect, scale};
use crate::model::text;
use crate::platform::icon::Icon;
use crate::platform::usage;
use crate::platform::window::{Win, wide};
use std::cell::Cell;
use std::sync::OnceLock;
use std::{mem, ptr, slice};
use windows_sys::Win32::Foundation::{POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, BitBlt,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS,
    DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_RTLREADING, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW,
    FW_BOLD, FW_NORMAL, FW_SEMIBOLD, GdiFlush, GetDC, GetTextFaceW, HBITMAP, HDC, HFONT, HGDIOBJ, ReleaseDC, SRCCOPY,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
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
    /// Titles of Mission Control.
    Title,
}

impl Face {
    /// The font of Windows 11, and its ancestor: on Windows 10, signs would otherwise be empty boxes.
    const fn families(self) -> (&'static str, &'static str) {
        match self {
            Self::Text | Self::Strong => ("Segoe UI Variable Text", "Segoe UI"),
            Self::Symbol => ("Segoe Fluent Icons", "Segoe MDL2 Assets"),
            Self::Title => ("Segoe UI Variable Display", "Segoe UI"),
        }
    }
    fn family(self) -> &'static str {
        static FOUND: [OnceLock<&str>; 4] = [const { OnceLock::new() }; 4];
        FOUND[self as usize].get_or_init(|| {
            let (name, ancestor) = self.families();
            if installed(name) { name } else { ancestor }
        })
    }
}

/// True if Windows has this font, instead of giving another one in its place.
fn installed(name: &str) -> bool {
    with_font(name, |dc| {
        let mut got = [0u16; 64];
        // SAFETY: the length is that of the buffer.
        let n = unsafe { GetTextFaceW(dc, got.len() as i32, got.as_mut_ptr()) };
        let got = String::from_utf16_lossy(&got[..n.max(0) as usize]);
        got.trim_end_matches('\0').eq_ignore_ascii_case(name)
    })
}

/// Lends a context where this font is selected.
fn with_font<T>(name: &str, work: impl FnOnce(HDC) -> T) -> T {
    let name = wide(name);
    // SAFETY: the name is zero-terminated and alive during the call; the font and the context are freed once, here.
    unsafe {
        let dc = CreateCompatibleDC(ptr::null_mut());
        let font = CreateFontW(-16, 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, 1, 0, 0, 0, 0, name.as_ptr());
        let old = SelectObject(dc, font);
        let result = work(dc);
        SelectObject(dc, old);
        DeleteObject(font);
        DeleteDC(dc);
        result
    }
}

/// Exact-sized premultiplied DIB borrowed by a native menu until it closes.
pub(crate) struct MenuBitmap(pub HBITMAP);

impl Drop for MenuBitmap {
    fn drop(&mut self) {
        // SAFETY: this bitmap was never selected into a DC and its menu has been destroyed.
        unsafe { DeleteObject(self.0) };
    }
}

pub(crate) fn bgr(color: Color) -> u32 {
    (color & 0xff) << 16 | (color & 0xff00) | (color >> 16 & 0xff)
}

/// Horizontal alignment of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    /// Logical start of a line in the selected interface language.
    Start,
    /// Center translated labels, keeping symbols and shortcut chips independent.
    ReadingCenter,
    Center,
}

/// Fonts for the texts of a language. Chinese has its own: where Windows completes the usual one by itself, on a computer
/// set to another language, it takes the signs of a same word from several fonts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Usual,
    Simplified,
    Traditional,
}

impl Script {
    fn of(code: &str) -> Self {
        match code {
            "zh-CN" => Self::Simplified,
            "zh-TW" => Self::Traditional,
            _ => Self::Usual,
        }
    }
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
    /// Made at their first use, null before. One set for each [`Script`]: the language can change meanwhile.
    fonts: [[Cell<HFONT>; 4]; 3],
}

/// Room is added by this many pixels, so that a window being stretched rarely needs a new bitmap.
const STEP: i32 = 256;

const fn roomy(w: i32) -> i32 {
    (w + STEP - 1) / STEP * STEP
}

/// Memory taken by an image of this size.
const fn bytes(room: (i32, i32)) -> usize {
    room.0 as usize * room.1 as usize * 4
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: objects created by `Canvas::new` and freed only once.
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            usage::image_freed(bytes(self.room));
            DeleteDC(self.dc);
            for f in self.fonts.as_flattened() {
                DeleteObject(f.get());
            }
        }
    }
}

impl Canvas {
    pub fn new(w: i32, h: i32, dpi: u32) -> Self {
        Self::try_new(w, h, dpi).unwrap_or_else(|| panic!("image of {w} x {h} pixels refused by Windows"))
    }

    /// `None` if Windows has no room left for such an image.
    pub fn try_new(w: i32, h: i32, dpi: u32) -> Option<Self> {
        let (w, h) = (w.clamp(1, 16_384), h.clamp(1, 16_384));
        let room = (roomy(w), h);
        // SAFETY: the context and the bitmap are freed by `drop`, the text mode has no pointer.
        let (dc, (bitmap, bits), old) = unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            let Some(image) = Self::bitmap(dc, room) else {
                DeleteDC(dc);
                return None;
            };
            let old = SelectObject(dc, image.0);
            SetBkMode(dc, TRANSPARENT as i32);
            (dc, image, old)
        };
        usage::image_made(bytes(room));
        let fonts = [const { [const { Cell::new(ptr::null_mut()) }; 4] }; 3];
        Some(Self { dc, bitmap, old, bits, room, w, h, dpi, fonts })
    }

    /// New bitmap of `room` pixels.
    fn bitmap(dc: HDC, room: (i32, i32)) -> Option<(HBITMAP, *mut u32)> {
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
        (!bits.is_null()).then_some((bitmap, bits.cast()))
    }

    /// Changes the size of the image, which must then be drawn again entirely.
    pub fn resize(&mut self, w: i32, h: i32) {
        (self.w, self.h) = (w.clamp(1, 16_384), h.clamp(1, 16_384));
        if self.w <= self.room.0 && self.h <= self.room.1 {
            return;
        }
        let before = mem::replace(&mut self.room, (roomy(self.w), self.h));
        let (w, h) = self.room;
        let image = Self::bitmap(self.dc, self.room);
        let (bitmap, bits) = image.unwrap_or_else(|| panic!("image of {w} x {h} pixels refused by Windows"));
        // SAFETY: the new bitmap takes the place of the old one in the context before that one is freed.
        unsafe {
            SelectObject(self.dc, bitmap);
            DeleteObject(self.bitmap);
        }
        usage::image_freed(bytes(before));
        usage::image_made(bytes(self.room));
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

    /// Brightness of each point of an image in shades of grey, line by line from the top.
    pub fn levels(&mut self) -> Vec<u8> {
        let (w, h, stride) = (self.w as usize, self.h as usize, self.room.0 as usize);
        self.pixels().chunks(stride).take(h).flat_map(|line| line[..w].iter().map(|p| *p as u8)).collect()
    }

    /// Draw on white and black to recover coverage even for classic masked icons without alpha.
    pub(crate) fn menu_icon(&mut self, icon: &Icon) -> Option<MenuBitmap> {
        let (w, h, stride) = (self.w, self.h, self.room.0 as usize);
        let rect = Rect::new(0, 0, w, h);
        self.fill(rect, 0, 0, 0xffffff);
        self.icon(Some(icon), 0, 0, w);
        let white = self.levels();
        self.fill(rect, 0, 0, 0);
        self.icon(Some(icon), 0, 0, w);
        let (bitmap, bits) = Self::bitmap(self.dc, (w, h))?;
        // SAFETY: the new DIB has exactly w * h pixels and does not alias the canvas.
        let out = unsafe { slice::from_raw_parts_mut(bits, white.len()) };
        let black = self.pixels().chunks(stride).flat_map(|line| &line[..w as usize]);
        for ((pixel, light), &dark) in out.iter_mut().zip(white).zip(black) {
            let alpha = 255 - light.saturating_sub(dark as u8);
            *pixel = (u32::from(alpha) << 24) | (dark & 0xffffff);
        }
        Some(MenuBitmap(bitmap))
    }

    pub(crate) fn menu_bitmap(&mut self, color: Color) -> Option<MenuBitmap> {
        let mask = self.levels();
        let (bitmap, bits) = Self::bitmap(self.dc, (self.w, self.h))?;
        // SAFETY: the freshly allocated DIB has exactly w * h pixels, like the packed mask.
        let pixels = unsafe { slice::from_raw_parts_mut(bits, mask.len()) };
        for (pixel, a) in pixels.iter_mut().zip(mask) {
            *pixel = (u32::from(a) << 24) | mix(0, color, a.into());
        }
        Some(MenuBitmap(bitmap))
    }

    /// Three evenly spaced stops along the physical length of a tab bar.
    pub fn bar_background(&mut self, r: Rect, vertical: bool, th: crate::platform::theme::Theme) {
        let Some([a, b, c]) = th.gradient else { return self.fill(r, 0, 0, th.bar) };
        let span = (if vertical { r.h() } else { r.w() } - 1).max(1);
        let sample = |i: i32| {
            let at = (i * 510 / span) as u32;
            if at <= 255 { mix(a, b, at) } else { mix(b, c, at - 255) }
        };
        let (left, right) = (r.l.max(0), r.r.min(self.w));
        if left >= right {
            return;
        }
        let stride = self.room.0 as usize;
        let rows = r.t.max(0)..r.b.min(self.h);
        let px = self.pixels();
        for y in rows {
            let i = y as usize * stride + left as usize;
            let len = (right - left) as usize;
            if vertical {
                px[i..i + len].fill(sample(y - r.t));
            } else if y == r.t.max(0) {
                for x in left..right {
                    px[i + (x - left) as usize] = sample(x - r.l);
                }
            } else {
                px.copy_within(i - stride..i - stride + len, i);
            }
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
            // Only the corners need a computation, not what is between them.
            let round = if y < r.t + top { top } else { 0 }.max(if y >= r.b - bottom { bottom } else { 0 });
            let from = (r.l + round).clamp(left, right);
            let to = (r.r - round).clamp(from, right);
            let mut edge = |xs: std::ops::Range<i32>| {
                for x in xs {
                    let p = &mut line[(x - left) as usize];
                    *p = mix(*p, color, coverage(r, top, bottom, x, y));
                }
            };
            edge(left..from);
            edge(to..right);
            line[(from - left) as usize..(to - left) as usize].fill(color);
        }
    }

    pub fn text(&mut self, s: &str, r: Rect, face: Face, align: Align, color: Color) {
        // An empty text has no address, and Windows reads there all the same: the program would stop.
        if s.is_empty() {
            return;
        }
        let mut rc = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        let s: Vec<u16> = s.encode_utf16().collect();
        let side = match align {
            Align::ReadingCenter if text::Direction::current() == text::Direction::Rtl => DT_CENTER | DT_RTLREADING,
            Align::Center | Align::ReadingCenter => DT_CENTER,
            Align::Start if text::Direction::current() == text::Direction::Rtl => DT_RIGHT | DT_RTLREADING,
            Align::Left | Align::Start => DT_LEFT,
        };
        let flags = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | side;
        // SAFETY: the length of the text is given; DT_END_ELLIPSIS without MODIFYSTRING does not
        // write into it.
        unsafe {
            SelectObject(self.dc, self.font(face));
            SetTextColor(self.dc, bgr(color));
            DrawTextW(self.dc, s.as_ptr(), s.len() as i32, &mut rc, flags);
        }
    }

    /// Font of this density, which lives as long as the image.
    pub fn font(&self, face: Face) -> HFONT {
        let script = Script::of(text::code());
        let kept = &self.fonts[script as usize][face as usize];
        if kept.get().is_null() {
            let (px, weight) = match face {
                Face::Text => (12, FW_NORMAL),
                Face::Strong => (12, FW_SEMIBOLD),
                Face::Symbol => (10, FW_NORMAL),
                Face::Title => (18, FW_SEMIBOLD),
            };
            let name = face.family();
            let name = match script {
                Script::Simplified if face != Face::Symbol => "Microsoft YaHei UI",
                Script::Traditional if face != Face::Symbol => "Microsoft JhengHei UI",
                _ => name,
            };
            // They have no weight between the two: Windows would sometimes take the thin one.
            let weight = if script != Script::Usual && weight == FW_SEMIBOLD { FW_BOLD } else { weight };
            let (name, px, smooth) = (wide(name), -scale(px, self.dpi), ANTIALIASED_QUALITY as u32);
            // SAFETY: the name is zero-terminated and alive during the call; freed by `drop`.
            kept.set(unsafe { CreateFontW(px, 0, 0, 0, weight as i32, 0, 0, 0, 1, 0, 0, smooth, 0, name.as_ptr()) });
        }
        kept.get()
    }
    /// Height used by a single-line native edit with the same font as the canvas.
    pub fn line_height(&self, face: Face) -> i32 {
        use windows_sys::Win32::Graphics::Gdi::{GetTextMetricsW, TEXTMETRICW};
        let mut metrics = TEXTMETRICW::default();
        // SAFETY: this canvas owns the font and DC. The output lives through the call.
        unsafe {
            SelectObject(self.dc, self.font(face));
            GetTextMetricsW(self.dc, &mut metrics);
        }
        metrics.tmHeight.max(1)
    }

    /// Width of a text on one line.
    pub fn measure(&self, s: &str, face: Face) -> i32 {
        if s.is_empty() {
            return 0;
        }
        let (mut rc, s) = (RECT::default(), s.encode_utf16().collect::<Vec<u16>>());
        // SAFETY: the length of the text is given; DT_CALCRECT only fills `rc`.
        unsafe {
            SelectObject(self.dc, self.font(face));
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

    pub(crate) fn copy_into(&self, to: HDC, x: i32, y: i32) {
        use windows_sys::Win32::Graphics::Gdi::{GetLayout, SetLayout};
        // SAFETY: the owner-draw DC is borrowed during WM_DRAWITEM. Canvas already
        // mirrors the content, so restore the system layout after a physical copy.
        unsafe {
            let layout = GetLayout(to);
            if layout & 1 != 0 {
                SetLayout(to, 0);
            }
            BitBlt(to, x, y, self.w, self.h, self.dc, 0, 0, SRCCOPY);
            if layout & 1 != 0 {
                SetLayout(to, layout);
            }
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
        // Its corners apart, the image is entirely visible.
        let whole = shape.l <= 0 && shape.r >= w && shape.t <= 0 && shape.b >= h;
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

    /// Every sign that the program draws, read in its source.
    fn signs() -> Vec<u16> {
        fn read(folder: &std::path::Path, out: &mut Vec<u16>) {
            for e in std::fs::read_dir(folder).unwrap().flatten() {
                let path = e.path();
                if path.is_dir() {
                    read(&path, out);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let codes = text.split("\\u{").skip(1).filter_map(|t| t.split_once('}'));
                    out.extend(
                        codes
                            .filter_map(|c| u16::from_str_radix(c.0, 16).ok())
                            .filter(|c| (0xe000..0xf900).contains(c)),
                    );
                }
            }
        }
        let mut all = Vec::new();
        read(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.sort_unstable();
        all.dedup();
        all
    }

    #[test]
    fn no_sign_is_an_empty_box_on_windows_10() {
        use windows_sys::Win32::Graphics::Gdi::{GGI_MARK_NONEXISTING_GLYPHS, GetGlyphIndicesW};
        let signs = signs();
        assert!(signs.len() > 40, "{}", signs.len());
        let (new, old) = Face::Symbol.families();
        for name in [new, old].into_iter().filter(|n| installed(n)) {
            let mut found = vec![0u16; signs.len()];
            // SAFETY: both buffers have the length that is given.
            with_font(name, |dc| unsafe {
                GetGlyphIndicesW(
                    dc,
                    signs.as_ptr(),
                    signs.len() as i32,
                    found.as_mut_ptr(),
                    GGI_MARK_NONEXISTING_GLYPHS,
                )
            });
            let missing: Vec<String> =
                signs.iter().zip(&found).filter(|f| *f.1 == 0xffff).map(|f| format!("{:x}", f.0)).collect();
            assert!(missing.is_empty(), "not in {name}: {missing:?}");
        }
        assert!(!installed("No font has this name"));
    }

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
    fn an_empty_text_is_drawn_as_nothing() {
        let mut c = Canvas::new(40, 20, 96);
        let whole = Rect::new(0, 0, 40, 20);
        c.fill(whole, 0, 0, 0x12_3456);
        for face in [Face::Text, Face::Strong, Face::Symbol, Face::Title] {
            c.text("", whole, face, Align::Left, 0xff_ffff);
            assert_eq!(c.measure("", face), 0);
        }
        assert!(c.pixels()[..40].iter().all(|p| p & 0xff_ffff == 0x12_3456));
    }

    #[test]
    fn a_filled_shape_is_the_one_computed_point_by_point() {
        // Larger than the image, narrower than its corners, or with corners on one side only.
        for (r, top, bottom) in [
            (Rect::new(4, 3, 60, 30), 9, 5),
            (Rect::new(-6, -4, 90, 44), 12, 12),
            (Rect::new(10, 8, 18, 30), 7, 7),
            (Rect::new(5, 5, 50, 20), 0, 9),
        ] {
            let mut c = Canvas::new(80, 40, 96);
            c.fill(Rect::new(0, 0, 80, 40), 0, 0, 0x10_2030);
            c.fill(r, top, bottom, 0xf0_e0d0);
            let stride = c.room.0;
            for y in 0..40 {
                for x in 0..80 {
                    let want = mix(0x10_2030, 0xf0_e0d0, coverage(r, top, bottom, x, y));
                    let got = c.pixels()[(y * stride + x) as usize];
                    assert_eq!(got & 0xff_ffff, want & 0xff_ffff, "{r:?} at {x}, {y}");
                }
            }
        }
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
