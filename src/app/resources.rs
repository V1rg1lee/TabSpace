//! Page "Resources" of the settings: what TabSpace costs the computer, read again every second while it is shown.

use super::*;
use crate::model::text;
use crate::platform::gfx::Color;
use crate::platform::usage::{Meter, Parts};
use manager::{Item, Look, Sheet};
use pages::{Act, Page};
use windows_sys::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SDECIMAL};

const EVERY_MS: u32 = 1000;
/// Parts of the memory: as many as [`Parts::all`] gives.
pub(super) const PARTS: usize = 7;

/// Colors of the parts, in their order, on a light and on a dark page. Neighbours stay apart for color-blind eyes too. What
/// is not known is grey.
const LIGHT: [Color; PARTS] = [0x257de0, 0xf47230, 0x00b894, 0xf2a600, 0xee7fac, 0x008a17, 0x8a8a8a];
const DARK: [Color; PARTS] = [0x338ced, 0xe76624, 0x00a888, 0xd28e05, 0xe24d8b, 0x0aac23, 0x8a8a8a];

fn ink(th: Theme, part: usize) -> Color {
    if th.high_contrast {
        return th.text;
    }
    let dark = (th.bar >> 8) & 0xff < 0x80;
    (if dark { DARK } else { LIGHT })[part]
}

/// Where each part ends along the bar, in thousandths.
fn ends(parts: Parts) -> [u16; PARTS] {
    let total = parts.total().max(1);
    let mut sum = 0;
    parts.all().map(|part| {
        sum += part;
        (sum * 1000 / total) as u16
    })
}

/// A number with `digits` decimals, written as in the language of the interface.
fn decimal(value: f64, digits: usize) -> String {
    let (code, mut mark) = (wide(text::code()), [0u16; 5]);
    // SAFETY: zero-terminated name, and room for the length announced.
    let n = unsafe { GetLocaleInfoEx(code.as_ptr(), LOCALE_SDECIMAL, mark.as_mut_ptr(), mark.len() as i32) };
    let mark = if n > 1 { String::from_utf16_lossy(&mark[..n as usize - 1]) } else { ".".into() };
    format!("{value:.digits$}").replace('.', &mark)
}

fn megabytes(bytes: usize) -> String {
    ui_tr!("resources.megabytes", n = decimal(bytes as f64 / f64::from(1 << 20), 1))
}

fn percent(value: f64, digits: usize) -> String {
    ui_tr!("resources.percent", n = decimal(value, digits))
}

impl Sheet<'_> {
    /// Main figures side by side, or one below the other in a narrow window.
    fn figures(&mut self, all: &[(&str, String)]) {
        let side = self.width >= self.s(520);
        let mut line = self.line(62);
        let (gap, n) = (self.s(8), all.len() as i32);
        let w = (line.w() - gap * (n - 1)) / n;
        for (i, (name, value)) in all.iter().enumerate() {
            let r = if side {
                let l = line.l + i as i32 * (w + gap);
                Rect::new(l, line.t, l + w, line.b)
            } else {
                if i > 0 {
                    self.gap(6);
                    line = self.line(62);
                }
                line
            };
            self.push(r, Look::Figure, name, None).keys = value.clone();
        }
        self.gap(10);
    }

    fn part(&mut self, part: Option<usize>, name: &str, about: &str, value: String) {
        let r = self.line(if about.is_empty() { 30 } else { 42 });
        let i = self.push(r, Look::Part(part), name, None);
        i.detail = about.to_owned();
        i.keys = value;
    }
}

/// Draws a main figure, the bar of the memory, or a line with its value at the end.
pub(super) fn paint(c: &mut Canvas, th: Theme, i: &Item, r: Rect, dir: text::Direction) {
    let dpi = c.dpi;
    let s = |v| scale(v, dpi);
    let place = |part| dir.place(r, part);
    match i.look {
        Look::Figure => {
            c.fill(r, s(6), s(6), th.hover);
            let mid = r.t + s(38);
            let at = |t, b| place(Rect::new(r.l + s(12), t, r.r - s(8), b));
            c.text(&bidi::technical(&i.keys), at(r.t + s(6), mid), Face::Title, Align::Start, th.text);
            c.text(&i.text, at(mid, r.b - s(4)), Face::Text, Align::Start, th.dim);
        }
        Look::Share(ends) => {
            let gap = s(2);
            let mut from = 0;
            for (part, end) in ends.into_iter().enumerate() {
                let to = r.w() * i32::from(end) / 1000;
                let last = if to < r.w() { gap } else { 0 };
                if to - last > from {
                    c.fill(place(Rect::new(r.l + from, r.t, r.l + to - last, r.b)), s(3), s(3), ink(th, part));
                }
                from = to;
            }
        }
        Look::Part(part) => {
            let (mut left, mid) = (r.l + s(4), (r.t + r.b) / 2);
            if let Some(part) = part {
                let mark = Rect::new(left, mid - s(6), left + s(12), mid + s(6));
                c.fill(place(mark), s(3), s(3), ink(th, part));
                left += s(24);
            }
            let w = c.measure(&i.keys, Face::Strong) + s(8);
            let value = Rect::new(r.r - w, r.t, r.r, r.b);
            c.text(&bidi::technical(&i.keys), place(value), Face::Strong, Align::Center, th.text);
            manager::two_lines(c, th, i, place(Rect::new(left, r.t, value.l - s(8), r.b)));
        }
        _ => {}
    }
}

impl App {
    /// Reads the figures, and again in a moment as long as the page is shown.
    pub(super) fn read_resources(&mut self) {
        if self.manager.as_ref().is_some_and(|m| m.page == Page::Resources) {
            self.meter.look();
            self.arm_shared(Shared::Resources, EVERY_MS);
        } else {
            self.meter = Meter::default();
        }
    }

    pub(super) fn resources_timer(&mut self) {
        self.read_resources();
        if self.meter.seen.now.is_some() {
            self.refresh_manager();
        }
    }

    pub(super) fn resources_page(&self, s: &mut Sheet<'_>) {
        let u = self.meter.seen;
        let total = u.parts.total();
        s.title = tr!("resources.title").into();
        s.detail = tr!("resources.detail").into();
        // One more decimal below one percent: this is where TabSpace should be.
        let share = |v: f64| percent(v, if v < 1.0 { 2 } else { 1 });
        s.figures(&[
            (tr!("resources.memory"), megabytes(total)),
            (tr!("resources.now"), u.now.map_or_else(|| "\u{2026}".into(), share)),
            (tr!("resources.since-start"), share(u.since_start)),
        ]);
        let r = s.line(14);
        s.push(r, Look::Share(ends(u.parts)), tr!("resources.memory"), None);
        s.gap(8);
        let named = [
            (tr!("resources.images"), tr!("resources.images.about")),
            (tr!("resources.data"), tr!("resources.data.about")),
            (tr!("resources.spare"), tr!("resources.spare.about")),
            (tr!("resources.libraries"), tr!("resources.libraries.about")),
            (tr!("resources.stacks"), tr!("resources.stacks.about")),
            (tr!("resources.guardian"), tr!("resources.guardian.about")),
            (tr!("resources.other"), tr!("resources.other.about")),
        ];
        for (n, ((name, about), bytes)) in named.into_iter().zip(u.parts.all()).enumerate() {
            let part = percent(bytes as f64 * 100.0 / total.max(1) as f64, 0);
            s.part(Some(n), name, about, format!("{}  \u{b7}  {part}", megabytes(bytes)));
        }
        s.gap(4);
        s.note(tr!("resources.note"));
        s.head(tr!("resources.also"));
        s.part(None, tr!("resources.physical"), tr!("resources.physical.about"), megabytes(u.physical));
        s.part(None, tr!("resources.threads"), tr!("resources.threads.about"), u.threads.to_string());
        s.part(None, tr!("resources.handles"), tr!("resources.handles.about"), u.handles.to_string());
        s.part(None, tr!("resources.gdi"), tr!("resources.gdi.about"), u.gdi.to_string());
        s.part(None, tr!("resources.user"), tr!("resources.user.about"), u.user.to_string());
        let tabs: usize = self.groups.iter().map(|g| g.tabs.items().len()).sum();
        s.part(None, tr!("category.groups"), "", self.groups.len().to_string());
        s.part(None, tr!("resources.tabs"), "", tabs.to_string());
        s.foot(Look::Button, tr!("common.close"), Act::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_is_shared_as_the_memory() {
        let p = Parts { images: 50, data: 25, spare: 0, libraries: 10, stacks: 5, guardian: 10, other: 0 };
        assert_eq!(ends(p), [500, 750, 750, 850, 900, 1000, 1000]);
        assert_eq!(ends(Parts::default()), [0; PARTS]);
    }

    #[test]
    fn figures_stay_inside_at_any_width() {
        for dpi in [96, 120, 192] {
            for width in [340, 520, 738] {
                let mut s = Sheet::new(scale(width, dpi), dpi, &|t| t.len() as i32 * 9);
                s.figures(&[("a", "1".into()), ("b", "2".into()), ("c", "3".into())]);
                assert_eq!(s.items.len(), 3);
                for (n, i) in s.items.iter().enumerate() {
                    assert!(i.r.l >= 0 && i.r.r <= s.width && i.r.w() > 0);
                    assert!(s.items[..n].iter().all(|o| o.r.b <= i.r.t || o.r.r <= i.r.l));
                }
            }
        }
    }
}
