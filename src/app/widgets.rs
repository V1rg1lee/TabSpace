//! Settings controls share the manager's layout, focus, hit testing and screen reader support.

#![forbid(unsafe_code)]

use super::*;
use crate::model::text::Direction;
use manager::{Item, Look, Sheet};
use pages::Act;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sample {
    Side(Side),
    Size(BarSize),
    Theme(ThemeChoice),
    Palette(Option<BarTheme>),
    Plain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Widget {
    Nav(bool),
    Zone(bool, i32),
    Switch(bool),
    Card(Sample, bool),
    Swatch(Option<Tint>),
    Preview(Demo),
    DemoTab(usize, bool),
}

impl Widget {
    pub fn state(self) -> Option<bool> {
        match self {
            Self::DemoTab(_, on) | Self::Switch(on) | Self::Nav(on) | Self::Card(_, on) => Some(on),
            Self::Zone(..) | Self::Swatch(_) | Self::Preview(..) => None,
        }
    }

    pub fn paint(self, c: &mut Canvas, th: Theme, i: &Item, r: Rect, focus: bool, dir: Direction) {
        let dpi = c.dpi;
        let s = |v| scale(v, dpi);
        let place = |p| dir.place(r, p);
        let mid = (r.t + r.b) / 2;
        let inset = |n| Rect::new(r.l + n, r.t + n, r.r - n, r.b - n);
        let selected = matches!(self, Self::Nav(true) | Self::Card(_, true));
        let surface = if focus { gfx::mix(th.tab, th.accent, 24) } else { th.tab };
        if matches!(self, Self::Preview(_) | Self::DemoTab(..)) {
            return;
        }
        if let Self::Zone(..) = self {
            c.fill(inset(s(2)), s(6), s(6), if focus { th.accent } else { th.dim });
            c.fill(inset(s(4)), s(5), s(5), if focus { gfx::mix(th.tab, th.accent, 50) } else { th.tab });
            c.text(&i.detail, r, Face::Strong, Align::Center, th.text);
            return;
        }
        if let Self::Nav(_) = self {
            if selected || focus {
                c.fill(r, s(7), s(7), surface);
            }
            if selected {
                c.fill(place(Rect::new(r.l, mid - s(9), r.l + s(3), mid + s(9))), s(1), s(1), th.accent);
            }
            let icon = if r.w() < s(80) { r } else { place(Rect::new(r.l + s(6), r.t, r.l + s(36), r.b)) };
            c.text(i.symbol, icon, Face::Symbol, Align::Center, if selected { th.accent } else { th.text });
            if r.w() >= s(80) {
                c.text(
                    &i.text,
                    place(Rect::new(r.l + s(40), r.t, r.r - s(6), r.b)),
                    if selected { Face::Strong } else { Face::Text },
                    Align::Start,
                    th.text,
                );
            }
            if focus {
                c.fill(place(Rect::new(r.r - s(5), mid - s(2), r.r - s(1), mid + s(2))), s(2), s(2), th.accent);
            }
            return;
        }
        let edge = if selected || focus { th.accent } else { th.line };
        let weight = if selected { s(2) } else { 1 };
        c.fill(r, s(9), s(9), edge);
        c.fill(inset(weight), s(8), s(8), surface);
        if let Self::Card(sample, _) = self {
            let plain = sample == Sample::Plain;
            if !plain {
                let w = (r.w() - s(24)).min(s(118));
                let l = (r.l + r.r - w) / 2;
                miniature(c, th, Rect::new(l, r.t + s(13), l + w, r.b - s(37)), sample);
            }
            let t = if plain { r.t } else { r.b - s(34) };
            c.text(
                &i.text,
                Rect::new(r.l + s(6), t, r.r - s(6), r.b),
                if selected { Face::Strong } else { Face::Text },
                Align::Center,
                th.text,
            );
            if selected && !plain {
                let b = place(Rect::new(r.r - s(23), r.t + s(6), r.r - s(5), r.t + s(24)));
                c.fill(b, s(9), s(9), th.accent);
                c.text("\u{e73e}", b, Face::Symbol, Align::Center, th.on_accent);
            }
            return;
        }
        let label = place(Rect::new(r.l + s(16), r.t, r.r - s(72), r.b));
        manager::two_lines(c, th, i, label);
        let track = place(Rect::new(r.r - s(56), mid - s(10), r.r - s(16), mid + s(10)));
        match self {
            Self::Switch(on) => {
                c.fill(track, s(10), s(10), if on { th.accent } else { th.dim });
                if !on {
                    c.fill(Rect::new(track.l + 1, track.t + 1, track.r - 1, track.b - 1), s(9), s(9), surface);
                }
                let x = if on != (dir == Direction::Rtl) { track.r - s(10) } else { track.l + s(10) };
                let n = s(6);
                c.fill(Rect::new(x - n, mid - n, x + n, mid + n), n, n, if on { th.on_accent } else { th.dim });
            }
            Self::Swatch(tint) => {
                c.fill(track, s(6), s(6), th.dim);
                let inner = Rect::new(track.l + 1, track.t + 1, track.r - 1, track.b - 1);
                c.fill(inner, s(5), s(5), tint.map_or(surface, |t| t.rgb(th.is_dark())));
                if tint.is_none() {
                    c.text("\u{e790}", inner, Face::Symbol, Align::Center, th.text);
                }
            }
            _ => {}
        }
    }
}

/// A physical edge stays on the same side in right-to-left languages.
fn miniature(c: &mut Canvas, th: Theme, r: Rect, sample: Sample) {
    let dpi = c.dpi;
    let s = |v| scale(v, dpi);
    if let Sample::Palette(p) = sample {
        let th = th.for_bar(p);
        c.bar_background(r, false, th);
        let tab = Rect::new(r.l + s(6), r.t + s(7), r.l + r.w() * 3 / 5, r.b - s(7));
        c.fill(tab, s(5), s(5), th.tab);
        c.fill(Rect::new(tab.l + s(4), tab.t + s(5), tab.l + s(7), tab.b - s(5)), s(1), s(1), th.accent);
        c.text("Aa", tab, Face::Strong, Align::Center, th.text);
        c.text("\u{e710}", Rect { l: tab.r, ..r }, Face::Symbol, Align::Center, th.dim);
        return;
    }
    let (paper, bar) = match sample {
        Sample::Theme(ThemeChoice::Dark) => (0x24262b, 0x44464b),
        Sample::Theme(ThemeChoice::Light) => (0xffffff, 0xdbe2ed),
        _ => (th.tab, th.bar),
    };
    c.fill(r, s(5), s(5), th.line);
    let b = Rect::new(r.l + 1, r.t + 1, r.r - 1, r.b - 1);
    c.fill(b, s(4), s(4), paper);
    let side = if let Sample::Side(side) = sample { side } else { Side::Top };
    let thick = if sample == Sample::Size(BarSize::Compact) { s(10) } else { s(16) };
    let band = Edge { side, thick }.inside(b);
    c.fill(band, s(3), s(3), bar);
    let vertical = side.vertical();
    let span = if vertical { band.h() } else { band.w() };
    let n = if sample == Sample::Size(BarSize::Icons) { 5 } else { 3 };
    for k in 0..n {
        let a = span * k / n + s(2);
        let z = span * (k + 1) / n - s(2);
        let p = if vertical {
            Rect::new(band.l + s(3), band.t + a, band.r - s(3), band.t + z)
        } else {
            Rect::new(band.l + a, band.t + s(2), band.l + z, band.b - s(2))
        };
        c.fill(p, s(3), s(3), if k == 0 { th.accent } else { gfx::mix(bar, th.dim, 80) });
    }
    let left = b.l + s(9) + if side == Side::Left { thick } else { 0 };
    let y = b.t + s(10) + if side == Side::Top { thick } else { 0 };
    for j in 0..2 {
        let t = y + j * s(8);
        c.fill(Rect::new(left, t, left + b.w() * (3 - j) / 6, t + s(3)), s(1), s(1), gfx::mix(paper, th.dim, 84));
    }
}

/// A sample group drawn from the preferences. No real window, title or file is used.
const APPS: [(&str, &str); 3] = [("\u{e756}", "PowerShell"), ("\u{e8a5}", "TabSpace"), ("\u{e790}", "Paint")];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Sandbox {
    pub active: usize,
    pub tints: [Option<Tint>; 3],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Demo {
    pub palette: Option<BarTheme>,
    side: Side,
    size: BarSize,
    column: i32,
    sample: Sandbox,
    hover: Option<usize>,
}
#[test]
fn preview_keeps_physical_edges_and_sample_colors() {
    let r = Rect::new(0, 0, 500, 122);
    let mut demo = Demo {
        palette: None,
        side: Side::Top,
        size: BarSize::Normal,
        column: 120,
        sample: Sandbox::default(),
        hover: None,
    };
    demo.sample.tints[0] = Some(Tint::Custom(0xff8899));
    for side in [Side::Top, Side::Left, Side::Bottom, Side::Right] {
        demo.explore(Widget::Card(Sample::Side(side), false));
        for size in [BarSize::Icons, BarSize::Normal, BarSize::Compact] {
            demo.explore(Widget::Card(Sample::Size(size), false));
            let (bar, body, tabs) = demo.geometry(r, 96, Direction::Ltr);
            let (rtl, inside, reverse) = demo.geometry(r, 96, Direction::Rtl);
            assert_eq!((bar, body), (rtl, inside));
            assert!(tabs[0].l <= reverse[2].l);
            if side.vertical() {
                assert_eq!(tabs, reverse);
                assert!(tabs[0].b <= tabs[1].t);
            } else {
                assert!(reverse[1].r <= reverse[0].l);
            }
            assert_eq!(demo.sample.tints[0], Some(Tint::Custom(0xff8899)));
        }
    }
}
impl Demo {
    pub fn explore(&mut self, widget: Widget) {
        match widget {
            Widget::Card(Sample::Side(side), _) => self.side = side,
            Widget::Card(Sample::Size(size), _) => self.size = size,
            Widget::Card(Sample::Palette(p), _) => self.palette = p,
            Widget::DemoTab(n, _) => self.hover = Some(n),

            _ => {}
        }
    }

    fn geometry(self, r: Rect, dpi: u32, dir: Direction) -> (Rect, Rect, [Rect; 3]) {
        let s = |v| scale(v, dpi);
        let frame = Rect::new(r.l + s(12), r.t + s(8), r.r - s(12), r.b - s(8));
        let vertical = self.side.vertical();
        let icons = self.size == BarSize::Icons;
        let thick = if vertical && !icons {
            s(self.column).min(frame.w() * 2 / 3)
        } else if self.size == BarSize::Compact {
            s(26)
        } else {
            s(34)
        };
        let band = Edge { side: self.side, thick }.inside(frame);
        let body = Edge { side: self.side, thick }.inner(frame);
        let width = (band.w() / 3).min(s(if icons { 38 } else { 182 }));
        let tabs = std::array::from_fn(|i| {
            let n = i as i32;
            if vertical {
                let h = (band.h() / 3).min(s(if self.size == BarSize::Compact { 26 } else { 34 }));
                Rect { t: band.t + n * h, b: band.t + (n + 1) * h, ..band }
            } else {
                dir.place(band, Rect { l: band.l + n * width, r: band.l + (n + 1) * width, ..band })
            }
        });
        (band, body, tabs)
    }

    pub fn paint(self, c: &mut Canvas, base: Theme, r: Rect, dir: Direction) {
        let th = base.for_bar(self.palette);
        let dpi = c.dpi;
        let s = |v| scale(v, dpi);
        let (band, body, tabs) = self.geometry(r, dpi, dir);
        c.fill(r, s(9), s(9), gfx::mix(base.bar, base.accent, 24));
        c.fill(body, 0, 0, th.tab);
        c.bar_background(band, self.side.vertical(), th);
        let active = self.sample.active;
        let accent = th.group_mark(None, self.sample.tints[active], th.tab, th.accent);
        let mid = (body.t + body.b) / 2;
        let logo = dir.place(body, Rect::new(body.l + s(12), mid - s(14), body.l + s(40), mid + s(14)));
        c.fill(logo, s(7), s(7), accent);
        c.text(APPS[active].0, logo, Face::Symbol, Align::Center, crate::platform::theme::ink_on(accent));
        for j in 0..3 {
            let left = body.l + s(50);
            let width = (body.r - left - s(12)).min(s(180)) * (5 - (j + active as i32) % 3) / 5;
            if width > 0 {
                let top = mid + s(j * 9 - 11);
                c.fill(
                    dir.place(body, Rect::new(left, top, left + width, top + s(4))),
                    s(2),
                    s(2),
                    gfx::mix(th.tab, if j == 0 { accent } else { th.dim }, 100),
                );
            }
        }
        for (n, tab) in tabs.into_iter().enumerate() {
            let (glyph, label) = APPS[n];
            let tab = Rect::new(tab.l + 1, tab.t + 1, tab.r - 1, tab.b - 1);
            if n == active {
                c.fill(tab, s(5), s(5), th.tab);
                let mid = (tab.t + tab.b) / 2;
                let mark = dir.place(tab, Rect::new(tab.l + s(3), mid - s(6), tab.l + s(6), mid + s(6)));
                c.fill(mark, s(1), s(1), accent);
            } else if self.hover == Some(n) {
                c.fill(tab, s(5), s(5), th.hover);
            }
            let icons = self.size == BarSize::Icons || tab.w() < s(68);
            let icon = if icons { tab } else { dir.place(tab, Rect { r: tab.l + s(34), ..tab }) };
            c.text(glyph, icon, Face::Symbol, Align::Center, if n == active { accent } else { th.dim });
            if !icons {
                c.text(
                    &bidi::name(label),
                    dir.place(tab, Rect { l: tab.l + s(34), ..tab }),
                    Face::Text,
                    Align::Start,
                    if n == active { th.text } else { th.dim },
                );
            }
            if let Some(color) = self.sample.tints[n] {
                c.fill(Edge { side: self.side, thick: s(3) }.inside(tab), 0, 0, color.rgb(th.is_dark()));
            }
        }
    }
}

impl Sheet<'_> {
    pub fn preview(&mut self, set: &Settings) {
        self.preview_palette(set, set.palette);
    }
    pub fn preview_palette(&mut self, set: &Settings, palette: Option<BarTheme>) {
        let mut sample = self.demo;
        if !self.try_colors {
            sample.tints = std::array::from_fn(|n| set.colored_apps().nth(n).and_then(|app| set.app_tint(app)));
        }
        let demo = Demo {
            palette,
            side: set.side,
            size: set.bar,
            column: set.column,
            sample,
            hover: (!self.try_colors).then_some((sample.active + 1) % 3),
        };
        let r = self.line(122);
        self.push(r, Look::Widget(Widget::Preview(demo)), "", None);
        let dir = Direction::current();
        let (_, _, tabs) = demo.geometry(r, self.s(96) as u32, dir);
        for (i, tab) in tabs.into_iter().enumerate() {
            self.push(
                dir.place(r, tab),
                Look::Widget(Widget::DemoTab(i, i == sample.active)),
                APPS[i].1,
                Some(Act::Demo(i)),
            );
        }
        self.gap(6);
    }
    pub fn switch(&mut self, label: &str, on: bool, act: Act) {
        self.switch_with_hint(label, String::new(), on, act);
    }
    /// The screen reader announces the hint after the switch state.
    pub fn switch_with_hint(&mut self, label: &str, hint: String, on: bool, act: Act) {
        let r = self.line(48);
        self.push(r, Look::Widget(Widget::Switch(on)), label, Some(act)).detail = hint;
        self.gap(5);
    }
    pub fn swatch(&mut self, label: &str, tint: Option<Tint>, act: Act) {
        let r = self.line(52);
        self.swatch_at(r, label, tint, act);
        self.gap(5);
    }
    pub fn swatch_at(&mut self, r: Rect, label: &str, tint: Option<Tint>, act: Act) {
        let item = self.push(r, Look::Widget(Widget::Swatch(tint)), label, Some(act));
        if let Some(t) = tint {
            item.detail = bidi::technical(&t.word()).into_owned();
        }
    }
    pub fn cards(&mut self, options: Vec<(&str, Sample, bool, Act)>) {
        let gap = self.s(8);
        let width = self.width - self.s(40);
        let min = options
            .iter()
            .map(|(label, sample, ..)| {
                ((self.measure)(label) + self.s(24)).max(self.s(if *sample == Sample::Plain { 92 } else { 128 }))
            })
            .max()
            .unwrap_or(1);
        let columns = ((width + gap) / (min + gap)).max(1) as usize;
        for row in options.chunks(columns) {
            let bounds = self.line(if row[0].1 == Sample::Plain { 44 } else { 108 });
            let n = row.len() as i32;
            for (k, (label, sample, on, act)) in row.iter().enumerate() {
                let x = |j: i32| bounds.l + (bounds.w() + gap) * j / n;
                let r = Rect { l: x(k as i32), r: x(k as i32 + 1) - gap, ..bounds };
                self.push(r, Look::Widget(Widget::Card(*sample, *on)), label, Some(act.clone()));
            }
            self.gap(7);
        }
    }
}
