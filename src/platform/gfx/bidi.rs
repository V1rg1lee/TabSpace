//! Single-line input for the two append-only searches. The query stays in logical order.
//! Use the trailing edge of the last character, including when a Latin run ends an Arabic paragraph.

use super::{Align, Canvas, Color, Face, Rect, bgr};
use crate::model::geom::scale;
use crate::model::text::Direction;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Globalization::{
    SSA_FALLBACK, SSA_GLYPHS, SSA_RTL, ScriptString_pSize, ScriptStringAnalyse, ScriptStringCPtoX, ScriptStringFree,
    ScriptStringOut,
};
use windows_sys::Win32::Graphics::Gdi::{ETO_CLIPPED, SelectObject, SetTextColor};

struct Analysis(*mut c_void);

impl Drop for Analysis {
    fn drop(&mut self) {
        // SAFETY: only created after successful analysis, freed once before the input and DC go away.
        unsafe {
            ScriptStringFree(&mut self.0);
        }
    }
}

impl Canvas {
    /// Draw a search and locate the end caret. Keep the original LTR spacing of each field.
    pub(crate) fn query(&mut self, query: &str, room: Rect, color: Color, gap: i32) -> i32 {
        if Direction::current() == Direction::Rtl
            && let Some(x) = self.rtl_query(query, room, color, scale(1, self.dpi).max(1))
        {
            return x;
        }
        self.text(query, room, Face::Strong, Align::Left, color);
        (room.l + self.measure(query, Face::Strong) + gap).min(room.r)
    }

    /// Paint an RTL query and return the physical x of its caret. On failure the caller can use GDI.
    fn rtl_query(&mut self, query: &str, room: Rect, color: Color, caret: i32) -> Option<i32> {
        if caret <= 0 || room.w() < caret || room.h() <= 0 {
            return None;
        }
        let right = room.r - caret;
        if query.is_empty() {
            return Some(right);
        }
        let units: Vec<u16> = query.encode_utf16().collect();
        let n = i32::try_from(units.len()).ok()?;
        let capacity = n.checked_add(n / 2)?.checked_add(16)?;
        let mut handle = null_mut();
        let font = self.font(Face::Strong);
        // SAFETY: the canvas owns the memory DC and font. The input is nonempty UTF-16 with
        // an explicit code unit count. All optional arrays are absent. The handle never escapes.
        unsafe {
            if font.is_null() || SelectObject(self.dc, font).is_null() {
                return None;
            }
            SetTextColor(self.dc, bgr(color));
            if ScriptStringAnalyse(
                self.dc,
                units.as_ptr().cast(),
                n,
                capacity,
                -1,
                SSA_GLYPHS | SSA_FALLBACK | SSA_RTL,
                0,
                null(),
                null(),
                null(),
                null(),
                null(),
                &mut handle,
            ) != 0
                || handle.is_null()
            {
                return None;
            }
        }
        let line = Analysis(handle);
        let mut x = 0;
        let mut leading = 0;
        // SAFETY: the size belongs to this live analysis. The index is the final UTF-16 unit
        // of the exact string analyzed above. No truncation or substitution before drawing.
        let size = unsafe {
            if ScriptStringCPtoX(line.0, n - 1, 1, &mut x) != 0 {
                return None;
            }
            if ScriptStringCPtoX(line.0, n - 1, 0, &mut leading) != 0 {
                return None;
            }
            *ScriptString_pSize(line.0).as_ref()?
        };
        // A Latin suffix grows left of its trailing edge. If a long Arabic prefix pushes it
        // out of view, scrolling just to the caret would hide every letter of the suffix.
        let mut origin = right - size.cx;
        if x > leading && origin + leading < room.l {
            origin = right - x;
        } else if origin + x < room.l {
            origin = room.l - x;
        }
        let top = room.t + (room.h() - size.cy) / 2;
        let clip = RECT { left: room.l, top: room.t, right: room.r, bottom: room.b };
        // SAFETY: draw on the same DC with the same font. The clip rectangle lives through the call.
        if unsafe { ScriptStringOut(line.0, origin, top, ETO_CLIPPED, &clip, 0, 0, 0) } != 0 {
            return None;
        }
        Some(origin + x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Color = 0xffffff;

    #[test]
    fn existing_fields_keep_the_same_pixels_and_caret() {
        for dpi in [96, 144, 192] {
            let mut c = Canvas::new(480, 72, dpi);
            let area = Rect::new(0, 0, c.w, c.h);
            let room = Rect::new(10, 4, c.w - 10, c.h - 4);
            for (gap, query) in
                [(1, ""), (2, "Ctrl+Alt+G"), (1, "Čeština 中文 日本語 한국어 ไทย हिन्दी"), (2, &"A".repeat(90)[..])]
            {
                let gap = scale(gap, dpi);
                c.fill(area, 0, 0, 0);
                c.text(query, room, Face::Strong, Align::Left, WHITE);
                let x = (room.l + c.measure(query, Face::Strong) + gap).min(room.r);
                let reference = c.levels();
                c.fill(area, 0, 0, 0);
                assert_eq!(c.query(query, room, WHITE, gap), x);
                assert!(reference == c.levels(), "LTR field changed at {dpi} dpi");
            }
        }
    }

    #[test]
    fn the_active_edge_follows_the_last_run() {
        let mut c = Canvas::new(720, 64, 96);
        let r = Rect::new(8, 4, 712, 60);
        let mut at = |s| c.rtl_query(s, r, WHITE, 1).unwrap();
        assert_eq!(at(""), r.r - 1);
        assert!(at("ا") < at(""));
        assert!(at("العربية") < at("ا"));
        assert_eq!(at("TabSpace"), r.r - 1);
        // Adding a Latin suffix grows that run to the left, its trailing edge stays next to the Arabic.
        assert_eq!(at("بحث T"), at("بحث TabSpace"));
        assert!(at("بحث TabSpace") < r.r - 1);
        assert!(at("بحث TabSpace العربية") < at("بحث TabSpace"));
    }

    #[test]
    fn an_overflowing_prefix_does_not_hide_the_active_latin_suffix() {
        let mut c = Canvas::new(120, 56, 96);
        let room = Rect::new(4, 4, 116, 52);
        let mut paint = |query: &str| {
            c.fill(room, 0, 0, 0);
            let x = c.rtl_query(query, room, WHITE, 1).unwrap();
            assert_eq!(x, room.r - 1);
            c.levels()
        };
        let prefix = "البحث في جميع النوافذ المفتوحة في مساحة العمل";
        let a = paint(&format!("{prefix} A"));
        let b = paint(&format!("{prefix} B"));
        assert!(a != b, "last letter invisible");
    }

    #[test]
    fn mixed_input_is_clipped_to_the_field_and_keeps_the_caret_in_view() {
        for dpi in [96, 120, 144, 192] {
            let mut c = Canvas::new(800, 100, dpi);
            for width in [72, 760] {
                let r = Rect::new(18, 12, 18 + width, 88);
                for query in [r"افتح C:\Apps\TabSpace ثم Ctrl+Alt+P", "TabSpace العربية", "إِعْدَادَات", "بحث 123"]
                {
                    c.fill(Rect::new(0, 0, c.w, c.h), 0, 0, 0);
                    let x = c.rtl_query(query, r, WHITE, 2).unwrap();
                    assert!(x >= r.l && x + 2 <= r.r);
                    let pixels = c.levels();
                    assert!(pixels.iter().any(|&v| v != 0));
                    for (i, &v) in pixels.iter().enumerate() {
                        if v != 0 {
                            assert!(r.contains(i as i32 % c.w, i as i32 / c.w));
                        }
                    }
                }
            }
        }
    }
}
