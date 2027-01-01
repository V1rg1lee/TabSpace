//! Settings window and workspace manager. What it shows is in `pages`.
//!
//! A page is a list of elements, made again after each change: the same list serves the drawing, the mouse, the keyboard
//! and the tests. The window exists only while it is open, and is drawn only when an element changes.

use super::*;
use crate::model::profile::Profile;
use crate::model::text;
use pages::{Act, Page};
use preferences::Section;
use profiles::Stored;
use widgets::Widget;
use windows_sys::Win32::UI::Accessibility::NotifyWinEvent;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_BACK, VK_DELETE, VK_END, VK_ESCAPE, VK_F2, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RETURN,
    VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{HTCAPTION, OBJID_CLIENT, SetWindowTextW, WM_NCLBUTTONDOWN};

const WIDTH: i32 = 964;
const HEIGHT: i32 = 704;
/// Title and return button, always in view.
const HEAD: i32 = 64;
/// Main buttons, always in view.
const FOOT: i32 = 60;
const SIDE: i32 = 20;
/// In the high word of a key message: the key was already down.
const REPEATED: i32 = 0x4000;

/// How an element looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    Widget(Widget),
    /// Name of a part of the page.
    Head,
    Note,
    /// Line of a list: symbol, text, and a detail below.
    Row,
    /// Line of a report.
    Good,
    Bad,
    Busy,
    Button,
    /// The button that does what the page is for.
    Main,
    /// Small square with a symbol, chosen or not.
    Symbol(bool),
    Toggle(bool),
    /// What is typed to search, or what to type.
    Field,
    /// A main figure: its value in `keys`, its name in `text`.
    Figure,
    /// Bar cut in parts, by where each one ends in thousandths.
    Share([u16; resources::PARTS]),
    /// Line with its value in `keys`, and the color of its part in the bar.
    Part(Option<usize>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Item {
    /// Place in the page. Below [`Sheet::fixed`], it scrolls.
    pub r: Rect,
    pub look: Look,
    pub text: String,
    pub detail: String,
    pub symbol: &'static str,
    /// Shortcut, at the right end of a line.
    pub keys: String,
    pub act: Option<Act>,
    /// In the footer: it does not scroll.
    pub foot: bool,
}

/// Elements of a page, laid out from top to bottom.
pub(super) struct Sheet<'a> {
    pub title: String,
    pub detail: String,
    pub items: Vec<Item>,
    pub demo: widgets::Sandbox,
    pub try_colors: bool,
    pub(super) measure: &'a dyn Fn(&str) -> i32,
    dpi: u32,
    pub(super) width: i32,
    y: i32,
    foot: i32,
}

impl<'a> Sheet<'a> {
    pub(super) fn new(width: i32, dpi: u32, measure: &'a dyn Fn(&str) -> i32) -> Self {
        Self {
            title: String::new(),
            detail: String::new(),
            items: Vec::new(),
            demo: Default::default(),
            try_colors: false,
            measure,
            dpi,
            width,
            y: 0,
            foot: scale(SIDE, dpi),
        }
    }
    pub(super) const fn s(&self, v: i32) -> i32 {
        scale(v, self.dpi)
    }
    pub(super) fn line(&mut self, height: i32) -> Rect {
        let r = Rect::new(self.s(SIDE), self.y, self.width - self.s(SIDE), self.y + self.s(height));
        self.y = r.b;
        r
    }
    pub(super) fn push(&mut self, r: Rect, look: Look, text: &str, act: Option<Act>) -> &mut Item {
        let (text, detail) = (text.to_owned(), String::new());
        self.items.push(Item { r, look, text, detail, symbol: "", keys: String::new(), act, foot: false });
        self.items.last_mut().expect("element just added")
    }
    fn width_of(&self, e: &Extra) -> i32 {
        match e.look {
            Look::Symbol(_) => self.s(32),
            // Its box comes before the text.
            Look::Toggle(_) => (self.measure)(&e.text) + self.s(44),
            _ => (self.measure)(&e.text) + self.s(28),
        }
    }
    pub fn gap(&mut self, height: i32) {
        self.y += self.s(height);
    }
    pub fn head(&mut self, text: &str) {
        self.gap(8);
        let r = self.line(26);
        self.push(r, Look::Head, text, None);
    }
    /// A text on as many lines as it takes.
    pub fn note(&mut self, text: &str) {
        self.wrapped(Look::Note, text);
    }
    /// Something not known yet.
    pub fn pending(&mut self, text: &str) {
        self.wrapped(Look::Busy, text);
    }
    pub fn report(&mut self, ok: bool, text: &str) {
        self.wrapped(if ok { Look::Good } else { Look::Bad }, text);
    }
    fn wrapped(&mut self, look: Look, text: &str) {
        let width = self.width - self.s(2 * SIDE + 24);
        let lines = lines_of(text, |t| (self.measure)(t) <= width);
        for (i, l) in lines.iter().enumerate() {
            let r = self.line(20);
            // The mark of a report stands before its first line only.
            self.push(r, if i == 0 { look } else { Look::Note }, l, None);
        }
        self.gap(2);
    }
    /// What does not fit beside the title goes to the top of the page, on as many lines as it takes.
    fn unfold_detail(&mut self) {
        let detail = mem::take(&mut self.detail);
        let page = mem::take(&mut self.items);
        let end = mem::replace(&mut self.y, 0);
        self.gap(4);
        self.note(&detail);
        let down = self.y;
        self.items.extend(page.into_iter().map(|i| if i.foot { i } else { Item { r: i.r.offset(0, down), ..i } }));
        self.y = end + down;
    }
    /// Line of a list. `after`: small buttons at its right, from left to right.
    pub fn row(
        &mut self,
        symbol: &'static str,
        text: &str,
        detail: &str,
        act: Option<Act>,
        after: Vec<Extra>,
    ) -> &mut Item {
        let mut r = self.line(if detail.is_empty() { 34 } else { 50 });
        for e in after.into_iter().rev() {
            // The text of the line keeps its part, whatever the language.
            let w = self.width_of(&e).min(self.width / 3);
            let place = Rect::new(r.r - w, r.t + (r.h() - self.s(30)) / 2, r.r, r.t + (r.h() + self.s(30)) / 2);
            let i = self.push(place, e.look, &e.text, Some(e.act));
            i.symbol = e.symbol;
            r.r = place.l - self.s(6);
        }
        self.gap(4);
        let i = self.push(r, Look::Row, text, act);
        i.symbol = symbol;
        i.detail = detail.to_owned();
        i
    }
    /// What the user types is shown there. `hint`: what to type.
    pub fn field(&mut self, text: &str, hint: &str) {
        let r = self.line(36);
        self.push(r, Look::Field, text, None).detail = hint.to_owned();
        self.gap(6);
    }
    pub fn toggle(&mut self, on: bool, text: &str, detail: &str, act: Act) {
        let r = self.line(if detail.is_empty() { 32 } else { 46 });
        self.push(r, Look::Toggle(on), text, Some(act)).detail = detail.to_owned();
        self.gap(2);
    }
    /// Small buttons side by side, on as many lines as it takes.
    pub fn buttons(&mut self, all: Vec<Extra>) {
        let (left, gap) = (self.s(SIDE), self.s(6));
        let mut line = self.line(32);
        let mut x = left;
        for e in all {
            let w = self.width_of(&e).min(self.width - 2 * left);
            if x + w > self.width - left && x > left {
                self.gap(6);
                line = self.line(32);
                x = left;
            }
            self.push(Rect::new(x, line.t, x + w, line.b), e.look, &e.text, Some(e.act)).symbol = e.symbol;
            x += w + gap;
        }
        self.gap(6);
    }
    /// Button at the bottom of the window, from the right. All of them stay inside, whatever the language.
    pub fn foot(&mut self, look: Look, text: &str, act: Act) {
        let left = self.width - self.foot - self.s(SIDE);
        let w = ((self.measure)(text) + self.s(36)).min((self.width / 2).min(left).max(self.s(36)));
        let r = Rect::new(self.width - self.foot - w, self.s(13), self.width - self.foot, self.s(47));
        self.foot += w + self.s(8);
        self.push(r, look, text, Some(act)).foot = true;
    }
}

/// What stays in one piece on a line: a word, or a sign of Chinese and Japanese with its punctuation. With it, whether a
/// space comes before.
fn pieces(text: &str) -> Vec<(bool, String)> {
    const NEVER_FIRST: &str = "\u{3001}\u{3002}\u{ff0c}\u{ff0e}\u{ff01}\u{ff1f}\u{ff1a}\u{ff1b}\u{ff09}\u{300d}\u{300f}\u{3011}\u{3009}\u{300b}\u{201d}\u{2019}\u{30fc}\u{30fb}\u{3063}\u{3083}\u{3085}\u{3087}\u{30a1}\u{30a3}\u{30a5}\u{30a7}\u{30a9}\u{30c3}\u{30e3}\u{30e5}\u{30e7}";
    const NEVER_LAST: &str = "\u{ff08}\u{300c}\u{300e}\u{3010}\u{3008}\u{300a}\u{201c}\u{2018}";
    let unspaced = |c| matches!(c, '\u{3000}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}');
    let mut all: Vec<(bool, String)> = Vec::new();
    let mut before = ' ';
    for c in text.trim_start().chars() {
        if !c.is_whitespace() {
            let tied = NEVER_FIRST.contains(c) || NEVER_LAST.contains(before) || !(unspaced(c) || unspaced(before));
            match all.last_mut().filter(|_| tied && !before.is_whitespace()) {
                Some(piece) => piece.1.push(c),
                None => all.push((before.is_whitespace(), c.into())),
            }
        }
        before = c;
    }
    all
}

/// Cuts a text in lines that fit: between two pieces, or inside a piece that is too long by itself.
pub(super) fn lines_of(text: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for (space, word) in pieces(text) {
        let space = if space && !line.is_empty() { " " } else { "" };
        let longer = format!("{line}{space}{word}");
        if fits(&longer) {
            line = longer;
            continue;
        }
        if !line.is_empty() {
            lines.push(mem::take(&mut line));
        }
        for c in word.chars() {
            line.push(c);
            if line.chars().count() > 1 && !fits(&line) {
                line.pop();
                lines.push(mem::replace(&mut line, c.to_string()));
            }
        }
    }
    lines.push(line);
    bidi::balance(&mut lines, text::Direction::current());
    lines
}

/// Button of a line.
pub(super) struct Extra {
    look: Look,
    text: String,
    symbol: &'static str,
    act: Act,
}

impl Extra {
    pub fn button(text: impl Into<String>, act: Act) -> Self {
        Self { look: Look::Button, text: text.into(), symbol: "", act }
    }
    pub fn toggle(on: bool, text: impl Into<String>, act: Act) -> Self {
        Self { look: Look::Toggle(on), text: text.into(), symbol: "", act }
    }
    /// `text` says what the symbol does, to a screen reader and to the tests.
    pub fn symbol(on: bool, symbol: &'static str, text: &'static str, act: Act) -> Self {
        Self { look: Look::Symbol(on), text: text.into(), symbol, act }
    }
}

#[derive(Debug)]
struct Header {
    back: Rect,
    close: Rect,
    title: Rect,
    detail: Rect,
}

impl Header {
    fn new(view: Rect, dpi: u32, has_back: bool, dir: text::Direction) -> Self {
        let s = |v| scale(v, dpi);
        let back = Rect::new(view.l + s(14), s(14), view.l + s(44), s(44));
        let close = Rect::new(view.r - s(44), s(12), view.r - s(14), s(42));
        let start = if has_back { back.r + s(8) } else { view.l + s(SIDE) };
        let title = Rect::new(start, s(8), close.l - s(8), s(36));
        let detail = Rect { t: s(36), b: s(56), ..title };
        Self {
            back: dir.place(view, back),
            close: dir.place(view, close),
            title: dir.place(view, title),
            detail: dir.place(view, detail),
        }
    }
}

fn item_place(view: Rect, scroll: i32, direction: text::Direction, r: Rect, foot: bool) -> Rect {
    direction.place(view, r).offset(0, if foot { view.b } else { view.t - scroll })
}

#[derive(Debug)]
pub(super) enum ColorRequest {
    Preview(usize),
    App(String),
    Theme(usize),
}

#[derive(Debug)]
pub(super) struct Manager {
    direction: text::Direction,
    pub win: Win,
    pub page: Page,
    pub query: String,
    pub demo: widgets::Sandbox,
    pub color_request: Option<ColorRequest>,
    previewing: bool,
    guide: Option<(usize, i32)>,
    last_theme: Option<Theme>,
    logo: Option<icon::Icon>,
    /// Saved workspaces, and how many files could not be read.
    pub shelf: Vec<Stored>,
    pub unreadable: usize,
    /// What is looked for in the list of the shortcuts, and which ones are listed.
    pub sought: String,
    pub only: key_pages::Only,
    title: String,
    detail: String,
    /// What a screen reader was told last.
    told: String,
    items: Vec<Item>,
    /// Element that has the focus.
    at: usize,
    scroll: i32,
    /// See `Navigator::pointer`.
    pointer: (i32, i32),
    canvas: Canvas,
}

impl Drop for Manager {
    fn drop(&mut self) {
        // SAFETY: window created by `open_manager`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Manager {
    fn new(win: Win, page: Page) -> Self {
        let (x, y) = win::cursor();
        let m = Monitor::at_point(x, y);
        let s = |v| scale(v, m.dpi);
        let (w, h) = (s(WIDTH).min(m.work.w()), s(HEIGHT).min(m.work.h()));
        let (l, t) = (m.work.l + (m.work.w() - w) / 2, m.work.t + (m.work.h() - h) / 2);
        win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
        let canvas = Canvas::new(w, h, m.dpi);
        let (shelf, unreadable) = profiles::shelf();
        Self {
            direction: text::Direction::current(),
            win,
            page,
            query: String::new(),
            demo: Default::default(),
            color_request: None,
            previewing: false,
            guide: None,
            last_theme: None,
            logo: icon::Icon::logo(s(24)),
            shelf,
            unreadable,
            sought: String::new(),
            only: key_pages::Only::default(),
            title: String::new(),
            detail: String::new(),
            told: String::new(),
            items: Vec::new(),
            at: 0,
            scroll: 0,
            pointer: (x, y),
            canvas,
        }
    }
    pub fn stored(&self, stem: &str) -> Option<&Profile> {
        self.shelf.iter().find(|s| s.stem == stem).map(|s| &s.profile)
    }
    const fn s(&self, v: i32) -> i32 {
        scale(v, self.canvas.dpi)
    }
    fn rail(&self) -> i32 {
        if self.canvas.w < self.s(820) { self.s(56) } else { self.s(226) }
    }
    fn has_back(&self) -> bool {
        !Section::is_root(&self.page)
    }
    /// Part of the window where the page scrolls.
    fn view(&self) -> Rect {
        let whole = Rect::new(0, self.s(HEAD), self.canvas.w, self.canvas.h - self.s(FOOT));
        self.direction.place(whole, Rect { l: self.rail(), ..whole })
    }
    fn place(&self, i: &Item) -> Rect {
        let view = self.view();
        if matches!(i.look, Look::Widget(Widget::Nav(_))) {
            return self.direction.place(Rect::new(0, 0, self.canvas.w, self.canvas.h), i.r);
        }
        item_place(view, self.scroll, self.direction, i.r.offset(view.l, 0), i.foot)
    }
    fn header(&self) -> Header {
        Header::new(self.view(), self.canvas.dpi, self.has_back(), self.direction)
    }
    fn item_at(&self, x: i32, y: i32) -> Option<usize> {
        let seen = |i: &Item| i.foot || self.view().contains(x, y);
        self.items.iter().position(|i| i.act.is_some() && seen(i) && self.place(i).contains(x, y))
    }
    /// Longest way down the page.
    fn depth(&self) -> i32 {
        let bottom = self.items.iter().filter(|i| !i.foot).map(|i| i.r.b).max().unwrap_or(0);
        (bottom + self.s(12) - self.view().h()).max(0)
    }
    fn reveal(&mut self) {
        let height = self.view().h();
        if let Some(i) = self.items.get(self.at).filter(|i| !i.foot) {
            // The first element brings the text above it back in view.
            let top = if self.items[..self.at].iter().all(|i| i.act.is_none()) { 0 } else { i.r.t - self.s(6) };
            self.scroll = self.scroll.min(top).max(i.r.b + self.s(6) - height);
        }
        self.scroll = self.scroll.clamp(0, self.depth());
    }
    /// Next element that does something, in the order of the page.
    fn next(&self, back: bool) -> usize {
        let n = self.items.len();
        let step = if back { n.saturating_sub(1) } else { 1 };
        (1..=n).map(|k| (self.at + k * step) % n).find(|&i| self.items[i].act.is_some()).unwrap_or(self.at)
    }
    /// Closest element in a direction.
    fn toward(&self, dx: i32, dy: i32) -> usize {
        let Some(from) = self.items.get(self.at).map(|i| self.place(i)) else { return self.at };
        let far = |i: &Item| {
            let r = self.place(i);
            let gap = |a: (i32, i32), b: (i32, i32)| (b.0 - a.1).max(a.0 - b.1).max(0);
            let (across, down) = (gap((from.l, from.r), (r.l, r.r)), gap((from.t, from.b), (r.t, r.b)));
            let ahead = if dx != 0 { (r.l + r.r - from.l - from.r) * dx } else { (r.t + r.b - from.t - from.b) * dy };
            let (along, aside) = if dx != 0 { (across, down) } else { (down, across) };
            // Two elements of the same line are never one above the other.
            let level = dy != 0 && down == 0 && across > 0;
            (ahead > 0 && !level).then_some(along + 3 * aside)
        };
        let all = self.items.iter().enumerate().filter(|(i, x)| *i != self.at && x.act.is_some());
        all.filter_map(|(i, x)| Some((far(x)?, i))).min().map_or(self.at, |x| x.1)
    }

    fn draw(&mut self, th: Theme) {
        let dpi = self.canvas.dpi;
        let s = |v| scale(v, dpi);
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        let view = self.view();
        let Header { close, back, title, detail } = self.header();
        let places: Vec<Rect> = self.items.iter().map(|i| self.place(i)).collect();
        let has_back = self.has_back();
        let rail = self.rail();
        self.last_theme = Some(th);
        let long = view.h() + self.depth();
        let c = &mut self.canvas;
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, whole.r - 1, whole.b - 1), s(10), s(10), th.bar);
        let shown = |r: &Rect| r.b > view.t && r.t < view.b;
        for (n, (i, r)) in self.items.iter().zip(&places).enumerate().filter(|(_, (i, r))| !i.foot && shown(r)) {
            if let Look::Widget(Widget::Preview(mut demo)) = i.look {
                if self.previewing
                    && let Some(Look::Widget(w)) = self.items.get(self.at).map(|i| i.look)
                {
                    demo.explore(w);
                }
                demo.paint(c, th, *r, self.direction);
                continue;
            }
            paint(c, th, i, *r, n == self.at, self.direction);
            if let Some((index, p)) = self.guide
                && index == n
                && let Look::Widget(Widget::Zone(vertical, len)) = i.look
                && let Some(cut) = crate::model::zones::cut_offset(len, p)
            {
                let w = s(1).max(1);
                let guide = if vertical {
                    let x = r.l + r.w() * cut / len;
                    Rect::new(x - w, r.t + s(4), x + w, r.b - s(4))
                } else {
                    let y = r.t + r.h() * cut / len;
                    Rect::new(r.l + s(4), y - w, r.r - s(4), y + w)
                };
                c.fill(guide, w, w, th.accent);
            }
        }
        // Over what scrolls.
        c.fill(Rect::new(1, 1, whole.r - 1, view.t), s(10), 0, th.bar);
        c.fill(Rect::new(1, view.b, whole.r - 1, whole.b - 1), 0, s(10), th.bar);
        c.fill(Rect::new(1, view.b, whole.r - 1, view.b + 1), 0, 0, th.line);
        let area = self.direction.place(whole, Rect::new(1, 1, rail, whole.b - 1));
        c.fill(area, s(9), s(9), gfx::mix(th.bar, th.tab, 104));
        let brand = Rect { t: s(10), b: s(55), ..area };
        if rail > s(80) {
            c.text(
                "TabSpace",
                self.direction.place(brand, Rect { l: brand.l + s(46), ..brand }),
                Face::Title,
                Align::Start,
                th.text,
            );
        }
        let size = s(24);
        let left = brand.l + (s(54) - size) / 2;
        let top = (brand.t + brand.b - size) / 2;
        let tile = self.direction.place(brand, Rect::new(left, top, left + size, top + size));
        c.icon(self.logo.as_ref(), tile.l, tile.t, size);
        if has_back {
            let arrow = if self.direction == text::Direction::Rtl { "\u{e72a}" } else { "\u{e72b}" };
            c.text(arrow, back, Face::Symbol, Align::Center, th.text);
        }
        c.text(&self.title, title, Face::Title, Align::Start, th.text);
        c.text(&self.detail, detail, Face::Text, Align::Start, th.dim);
        c.text("\u{e8bb}", close, Face::Symbol, Align::Center, th.dim);
        for (n, (i, r)) in self.items.iter().zip(&places).enumerate().filter(|(_, (i, _))| i.foot) {
            paint(c, th, i, *r, n == self.at, self.direction);
        }
        // How far the page is scrolled.
        if long > view.h() {
            let (h, t) = (view.h() * view.h() / long, view.h() * self.scroll / long);
            let bar = Rect::new(view.r - s(8), view.t + t, view.r - s(4), (view.t + t + h).min(view.b));
            c.fill(self.direction.place(view, bar), s(2), s(2), th.line);
        }
        c.present(self.win, None, whole, s(10), s(10));
        self.tell();
    }

    /// Says to a screen reader which element has the focus: the name of the window carries it.
    fn tell(&mut self) {
        let of = |i: &Item| {
            let state = match i.look {
                Look::Widget(widget) => {
                    widget.state().map(|on| if on { tr!("common.spoken.on") } else { tr!("common.spoken.off") })
                }
                Look::Toggle(true) | Look::Symbol(true) => Some(tr!("common.spoken.on")),
                Look::Toggle(false) => Some(tr!("common.spoken.off")),
                _ => None,
            };
            let text = state.map_or_else(|| i.text.clone(), |s| text::list(&[i.text.as_str(), s]));
            format!("{text}. {} {}", bidi::technical(&i.keys), i.detail)
        };
        let focus = self.items.get(self.at).filter(|i| i.act.is_some()).map(of).unwrap_or_default();
        let name = format!("{} \u{2014} {focus}", self.title);
        // A page that changes by itself is not read aloud again each time.
        if self.told == name {
            return;
        }
        self.told = name;
        let name = wide(&self.told);
        // SAFETY: text alive during the call; window of this thread.
        unsafe {
            SetWindowTextW(self.win.hwnd(), name.as_ptr());
            NotifyWinEvent(EVENT_OBJECT_NAMECHANGE, self.win.hwnd(), OBJID_CLIENT, 0);
        }
    }

    /// Elements that do something, for the tests.
    pub fn dump(&self, out: &mut String) {
        let at = self.win.rect().unwrap_or_default();
        let _ = writeln!(out, "manager {} scroll={} title={}", self.win.0, self.scroll, self.title);
        for (n, i) in self.items.iter().enumerate() {
            let r = self.place(i).offset(at.l, at.t);
            let kind = match i.look {
                Look::Toggle(on) => {
                    if on {
                        "on"
                    } else {
                        "off"
                    }
                }
                Look::Bad => "bad",
                _ if i.act.is_some() => "act",
                _ => "text",
            };
            if let Look::Widget(widget) = i.look
                && widget.state() == Some(true)
            {
                let _ = writeln!(out, "selected {}", i.text);
            }
            let focus = if n == self.at { "*" } else { "-" };
            let keys = if i.keys.is_empty() { String::new() } else { format!(" | {}", i.keys) };
            let _ =
                writeln!(out, "item {focus} {kind} {},{},{},{} {} | {}{keys}", r.l, r.t, r.r, r.b, i.text, i.detail);
        }
    }
}

/// Draws an element.
fn paint(c: &mut Canvas, th: Theme, i: &Item, r: Rect, focus: bool, dir: text::Direction) {
    let place = |part| dir.place(r, part);
    let dpi = c.dpi;
    let s = |v| scale(v, dpi);
    let (mid, live) = ((r.t + r.b) / 2, focus && i.act.is_some());
    let square = |l: i32, side: i32| Rect::new(l, mid - s(side) / 2, l + s(side), mid + s(side) / 2);
    match i.look {
        Look::Widget(widget) => widget.paint(c, th, i, r, live, dir),
        Look::Figure | Look::Share(_) | Look::Part(_) => resources::paint(c, th, i, r, dir),
        Look::Head => c.text(&i.text, r, Face::Strong, Align::Start, th.text),
        Look::Note | Look::Good | Look::Bad | Look::Busy => {
            let mark = place(Rect::new(r.l, r.t, r.l + s(20), r.b));
            match i.look {
                Look::Good => c.text("\u{e73e}", mark, Face::Symbol, Align::Center, th.accent),
                Look::Bad => c.text("\u{e7ba}", mark, Face::Symbol, Align::Center, th.text),
                Look::Busy => c.text("\u{e712}", mark, Face::Symbol, Align::Center, th.dim),
                _ => {}
            }
            let ink = if i.look == Look::Note { th.dim } else { th.text };
            c.text(&i.text, place(Rect::new(r.l + s(24), r.t, r.r, r.b)), Face::Text, Align::Start, ink);
        }
        Look::Row => {
            c.fill(r, s(6), s(6), if live { th.tab } else { th.hover });
            if live {
                c.fill(place(Rect::new(r.l, r.t + s(8), r.l + s(3), r.b - s(8))), 0, 0, th.accent);
            }
            let mut left = r.l + s(12);
            if !i.symbol.is_empty() {
                c.text(i.symbol, place(square(left, 24)), Face::Symbol, Align::Center, th.accent);
                left += s(34);
            }
            let mut right = r.r - s(8);
            if !i.keys.is_empty() {
                let w = c.measure(&bidi::technical(&i.keys), Face::Text) + s(16);
                let chip = Rect::new(right - w, mid - s(11), right, mid + s(11));
                c.fill(place(chip), s(4), s(4), th.line);
                c.text(&bidi::technical(&i.keys), place(chip), Face::Text, Align::Center, th.text);
                right = chip.l - s(8);
            }
            two_lines(c, th, i, place(Rect::new(left, r.t, right, r.b)));
        }
        Look::Field => {
            c.fill(r, s(6), s(6), th.line);
            c.fill(Rect::new(r.l + 1, r.t + 1, r.r - 1, r.b - 1), s(5), s(5), th.tab);
            c.text("\u{e721}", place(square(r.l + s(8), 20)), Face::Symbol, Align::Center, th.dim);
            let room = Rect::new(r.l + s(36), r.t, r.r - s(10), r.b);
            let x = c.query(&i.text, place(room), th.text, s(1));
            if i.text.is_empty() {
                c.text(
                    &i.detail,
                    place(Rect::new(room.l + s(5), room.t, room.r, room.b)),
                    Face::Text,
                    Align::Start,
                    th.dim,
                );
            }
            c.fill(Rect::new(x, r.t + s(9), x + s(1).max(1), r.b - s(9)), 0, 0, th.accent);
        }
        Look::Toggle(on) => {
            if live {
                c.fill(r, s(6), s(6), th.tab);
            }
            let b = square(r.l + s(8), 16);
            let label = place(Rect::new(b.r + s(10), r.t, r.r, r.b));
            let b = place(b);
            c.fill(b, s(3), s(3), if on { th.accent } else { th.dim });
            if on {
                c.text("\u{e73e}", b, Face::Symbol, Align::Center, th.on_accent);
            } else {
                let inner = Rect::new(b.l + 1, b.t + 1, b.r - 1, b.b - 1);
                c.fill(inner, s(3), s(3), if live { th.tab } else { th.bar });
            }
            two_lines(c, th, i, label);
        }
        Look::Button | Look::Main | Look::Symbol(_) => {
            let main = matches!(i.look, Look::Main | Look::Symbol(true));
            let within = |by: i32| Rect::new(r.l + by, r.t + by, r.r - by, r.b - by);
            c.fill(r, s(5), s(5), if live { th.accent } else { th.line });
            if live && main {
                // A ring apart from the button, or it could not be told from it.
                c.fill(within(s(2)), s(4), s(4), th.bar);
            }
            let edge = if !live {
                1
            } else if main {
                s(4)
            } else {
                s(2)
            };
            c.fill(within(edge), s(4), s(4), if main { th.accent } else { th.tab });
            let ink = if main { th.on_accent } else { th.text };
            if matches!(i.look, Look::Symbol(_)) {
                c.text(i.symbol, r, Face::Symbol, Align::Center, ink);
            } else {
                c.text(&i.text, r, if main { Face::Strong } else { Face::Text }, Align::ReadingCenter, ink);
            }
        }
    }
}

pub(super) fn two_lines(c: &mut Canvas, th: Theme, i: &Item, r: Rect) {
    if i.detail.is_empty() {
        return c.text(&i.text, r, Face::Text, Align::Start, th.text);
    }
    let (mid, h) = ((r.t + r.b) / 2, scale(19, c.dpi));
    c.text(&i.text, Rect::new(r.l, mid - h, r.r, mid), Face::Strong, Align::Start, th.text);
    c.text(&i.detail, Rect::new(r.l, mid, r.r, mid + h), Face::Text, Align::Start, th.dim);
}

impl App {
    /// Opens the manager on a page, or brings it back in front.
    pub(super) fn open_manager(&mut self, page: Page) {
        self.close_picker();
        self.navigator = None;
        self.palette = None;
        self.end_rename(true);
        self.close_overview();
        self.layout = Layout::read();
        if self.manager.is_none() {
            let w = create_window("TabSpaceManager", WS_EX_LAYERED);
            self.manager = Some(Manager::new(w, page.clone()));
        }
        self.turn_to(page);
        if let Some(m) = &self.manager {
            // SAFETY: window of this thread.
            unsafe { ShowWindow(m.win.hwnd(), SW_SHOWNOACTIVATE) };
            m.win.activate();
        }
    }

    pub(super) fn close_manager(&mut self) {
        self.stop_listening(false);
        if self.manager.take().is_some() {
            self.draft = None;
            self.read_resources();
            self.refocus();
        }
    }

    /// Shows another page, from its top.
    pub(super) fn turn_to(&mut self, page: Page) {
        self.listen(false);
        let Some(m) = self.manager.as_mut() else { return };
        if page == Page::Language || (page == Page::GENERAL && self.languages.is_empty()) {
            self.languages = language_page::offered();
        }
        if page != Page::Preferences(Section::Search) {
            m.query.clear();
        }
        m.page = page;
        m.guide = None;
        m.previewing = false;
        (m.at, m.scroll) = (usize::MAX, 0);
        m.items.clear();
        self.read_resources();
        self.refresh_manager();
    }

    /// Gives the focus to the element that does this, if the page has it.
    pub(super) fn focus_on(&mut self, act: &Act) {
        self.focus_where(|i| i.act.as_ref() == Some(act));
    }
    pub(super) fn focus_first_row(&mut self) {
        self.focus_where(|i| i.look == Look::Row && i.act.is_some());
    }
    /// The button that keeps what is on the page, if it is safe to press it at once.
    pub(super) fn focus_main(&mut self) {
        self.focus_where(|i| i.look == Look::Main);
    }
    fn focus_where(&mut self, wanted: impl Fn(&Item) -> bool) {
        let th = self.theme;
        let Some(m) = self.manager.as_mut() else { return };
        if let Some(at) = m.items.iter().position(wanted) {
            m.at = at;
            m.reveal();
            m.draw(th);
        }
    }

    /// Makes the page again, and draws it if something changed. The focus stays on the same action.
    pub(super) fn refresh_manager(&mut self) {
        let Some(m) = &self.manager else { return };
        let measure = |t: &str| m.canvas.measure(t, Face::Strong);
        let mut sheet = Sheet::new(m.view().w(), m.canvas.dpi, &measure);
        sheet.demo = m.demo;
        sheet.try_colors = m.page == Page::Preferences(Section::Appearance);
        self.fill_page(m, &mut sheet);
        sheet.navigation(&m.page, m.rail(), m.canvas.h);
        let direction = text::Direction::current();
        if m.canvas.measure(&sheet.detail, Face::Text) > m.header().detail.w() {
            sheet.unfold_detail();
        }
        let Sheet { title, detail, items, .. } = sheet;
        if m.last_theme == Some(self.theme)
            && direction == m.direction
            && items == m.items
            && title == m.title
            && detail == m.detail
        {
            return;
        }
        let th = self.theme;
        let Some(m) = self.manager.as_mut() else { return };
        let kept = m.items.get(m.at).and_then(|i| i.act.clone());
        let same = kept.and_then(|a| items.iter().position(|i| i.act.as_ref() == Some(&a)));
        // On a new page, the main button is the first choice, then the first element that does something.
        let main = || items.iter().position(|i| i.look == Look::Main);
        let first = || items.iter().position(|i| i.act.is_some());
        let near = Some(m.at).filter(|&at| items.get(at).is_some_and(|i| i.act.is_some()));
        m.at = same.or(near).or_else(main).or_else(first).unwrap_or(0);
        m.direction = direction;
        (m.title, m.detail, m.items) = (title, detail, items);
        m.reveal();
        m.draw(th);
    }

    pub(super) fn on_manager(&mut self, msg: u32, w: usize, x: i32, y: i32) {
        let th = self.theme;
        let Some(m) = self.manager.as_mut() else { return };
        let before = (m.at, m.scroll, m.previewing, m.guide);
        if msg != WM_MOUSEMOVE {
            m.guide = None;
        }
        match msg {
            WM_MOUSEMOVE => {
                if mem::replace(&mut m.pointer, win::cursor()) != win::cursor() {
                    let hit = m.item_at(x, y);
                    m.guide = hit.and_then(|i| {
                        if let Look::Widget(Widget::Zone(v, _)) = m.items[i].look {
                            bar::track_leave(m.win);
                            Some((i, zones::percent(m.place(&m.items[i]), v, x, y)))
                        } else {
                            None
                        }
                    });
                    if matches!(m.page, Page::Preferences(_) | Page::ThemeEditor(_)) {
                        if !m.previewing {
                            bar::track_leave(m.win);
                        }
                        m.previewing = hit.is_some();
                    }
                    m.at = hit.unwrap_or(m.at);
                }
            }
            WM_MOUSELEAVE => m.previewing = false,
            WM_LBUTTONDOWN if y < m.s(HEAD) => {
                let button = m.header().close.contains(x, y) || m.has_back() && m.header().back.contains(x, y);
                if !button {
                    // By its title, the window moves as any other. Posted: Windows runs its own loop meanwhile.
                    // SAFETY: calls without pointer on a window of this thread.
                    unsafe {
                        ReleaseCapture();
                        PostMessageW(m.win.hwnd(), WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                    }
                }
            }
            WM_LBUTTONUP => {
                if m.header().close.contains(x, y) {
                    return self.close_manager();
                }
                if m.has_back() && m.header().back.contains(x, y) {
                    return self.act(Act::Back);
                }
                if let Some(i) = m.item_at(x, y) {
                    m.at = i;
                    if let Some(Act::Zone(zones::Edit::Cut(index))) = m.items[i].act
                        && let Look::Widget(Widget::Zone(v, _)) = m.items[i].look
                    {
                        let p = zones::percent(m.place(&m.items[i]), v, x, y);
                        return self.edit_layout(zones::Edit::Cut(index), p);
                    }
                    return self.press_item(i);
                }
            }
            WM_MOUSEWHEEL => {
                let step = m.s(if (w >> 16) as i16 > 0 { -60 } else { 60 });
                m.scroll = (m.scroll + step).clamp(0, m.depth());
            }
            // Held down, the key that asked for new keys is not one of them.
            WM_KEYDOWN | WM_SYSKEYDOWN if key_pages::listening() => {
                if y & REPEATED == 0 {
                    self.hear(w as u16);
                }
                return;
            }
            WM_KEYDOWN => return self.manager_key(w as u16),
            WM_CHAR if m.page == Page::Preferences(Section::Search) => {
                if let Some(q) =
                    char::from_u32(w as u32).and_then(|c| crate::model::search::append(&m.query, c, 60, m.direction))
                {
                    m.query = q;
                    m.at = usize::MAX;
                    m.scroll = 0;
                    self.refresh_manager();
                }
                return;
            }
            WM_CHAR if m.page == Page::Keys => {
                if let Some(next) =
                    char::from_u32(w as u32).and_then(|c| crate::model::search::append(&m.sought, c, 60, m.direction))
                {
                    self.seek_keys(|q| *q = next);
                }
                return;
            }
            WM_ACTIVATE => return self.stop_listening(true),
            WM_CLOSE => return self.close_manager(),
            _ => {}
        }
        if (m.at, m.scroll, m.previewing, m.guide) != before {
            m.draw(th);
        }
    }

    fn press_item(&mut self, i: usize) {
        if let Some(act) = self.manager.as_ref().and_then(|m| m.items.get(i)).and_then(|i| i.act.clone()) {
            self.act(act);
        }
    }

    fn manager_key(&mut self, vk: u16) {
        let th = self.theme;
        let Some(m) = self.manager.as_mut() else { return };
        // SAFETY: call without pointer.
        let shift = unsafe { GetKeyState(i32::from(VK_SHIFT)) } < 0;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_F};
        // SAFETY: reads the keyboard state of the calling thread.
        if vk == VK_F && unsafe { GetKeyState(i32::from(VK_CONTROL)) } < 0 {
            return self.turn_to(Page::Preferences(Section::Search));
        }
        let page = m.view().h() - m.s(40);
        match vk {
            VK_BACK | VK_ESCAPE if m.page == Page::Preferences(Section::Search) && !m.query.is_empty() => {
                m.query = if vk == VK_BACK {
                    crate::model::search::backspace(&m.query, m.direction).unwrap_or_default()
                } else {
                    String::new()
                };
                m.at = usize::MAX;
                m.scroll = 0;
                return self.refresh_manager();
            }
            VK_SPACE if m.page == Page::Preferences(Section::Search) => return,
            VK_BACK if m.page == Page::Keys => {
                if let Some(next) = crate::model::search::backspace(&m.sought, m.direction) {
                    self.seek_keys(|q| *q = next);
                }
                return;
            }
            VK_ESCAPE if m.page == Page::Keys && !m.sought.is_empty() => return self.seek_keys(String::clear),
            // Written by the message that follows.
            VK_SPACE if m.page == Page::Keys && !m.sought.is_empty() => return,
            VK_ESCAPE | VK_BACK if m.has_back() => return self.act(Act::Back),
            VK_ESCAPE => return self.close_manager(),
            VK_RETURN | VK_SPACE => {
                let at = m.at;
                return self.press_item(at);
            }
            VK_F2 | VK_DELETE => {
                let on = m.items.get(m.at).and_then(|i| i.act.clone());
                return self.shortcut_on(vk == VK_DELETE, on);
            }
            VK_TAB => m.at = m.next(shift),
            VK_DOWN => m.at = m.toward(0, 1),
            VK_UP => m.at = m.toward(0, -1),
            VK_RIGHT => m.at = m.toward(1, 0),
            VK_LEFT => m.at = m.toward(-1, 0),
            VK_HOME => m.at = m.items.iter().position(|i| i.act.is_some()).unwrap_or(0),
            VK_END => m.at = m.items.iter().rposition(|i| i.act.is_some()).unwrap_or(0),
            VK_NEXT | VK_PRIOR => {
                m.scroll = (m.scroll + if vk == VK_NEXT { page } else { -page }).clamp(0, m.depth());
                return m.draw(th);
            }
            _ => return,
        }
        m.previewing = true;
        m.reveal();
        m.draw(th);
    }

    /// Edit the name itself, even when F2 was pressed on an adjacent action.
    pub(super) fn manager_field(&mut self) -> Option<(rename::Label, u32)> {
        let m = self.manager.as_mut()?;
        let at = m.win.rect()?;
        let th = self.theme;
        let label = if matches!(m.page, Page::Detail(_)) {
            rename::Label {
                face: Face::Title,
                ..rename::Label::new(m.header().title.offset(at.l, at.t), th.bar, th.text)
            }
        } else {
            if let Some(Act::Prepare(stem)) = &m.items.get(m.at)?.act {
                m.at =
                    m.items.iter().position(|i| matches!(&i.act, Some(Act::Show(Page::Detail(id))) if id == stem))?;
            }
            m.reveal();
            m.draw(th);
            let i = m.items.get(m.at)?;
            let r = m.place(i);
            let left = r.l + m.s(12) + if i.symbol.is_empty() { 0 } else { m.s(34) };
            let mid = (r.t + r.b) / 2;
            let name = Rect::new(left, mid - m.s(19), r.r - m.s(8), mid);
            rename::Label::new(m.direction.place(r, name).offset(at.l, at.t), th.tab, th.text)
        };
        Some((label, m.canvas.dpi))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_and_scrolling_items_share_the_same_horizontal_bounds() {
        use text::Direction::*;
        let view = Rect::new(0, 64, 701, 480);
        for dpi in [96, 120, 144, 192] {
            for back in [false, true] {
                let a = Header::new(view, dpi, back, Ltr);
                let b = Header::new(view, dpi, back, Rtl);
                assert_eq!(b.close, Rtl.place(view, a.close));
                assert_eq!(b.back, Rtl.place(view, a.back));
                assert_eq!(b.detail.w(), a.detail.w());
                assert!(b.close.r < b.title.l && (!back || b.title.r < b.back.l));
            }
        }
        let button = Rect::new(20, 30, 120, 60);
        let body = item_place(view, 12, Rtl, button, false);
        assert_eq!(body, Rect::new(581, 82, 681, 112));
        assert!(body.contains(680, 90) && !body.contains(20, 90));
        assert_eq!(item_place(view, 12, Ltr, button, false), button.offset(0, 52));
        assert_eq!(item_place(view, 12, Rtl, button, true), item_place(view, 0, Rtl, button, true));
    }

    #[test]
    fn a_text_is_cut_where_it_must() {
        let cut = |t: &str| lines_of(t, |l| l.chars().count() <= 8);
        assert_eq!(cut("one two three"), ["one two", "three"]);
        assert_eq!(cut("\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}\u{516b}\u{4e5d}\u{5341}").len(), 2);
        assert_eq!(cut("a unbelievable b"), ["a", "unbeliev", "able b"]);
        assert_eq!(cut(""), [""]);
        // Chinese and Japanese follow a word on its line, and punctuation stays with the sign that it closes or opens.
        assert_eq!(
            cut("Tab \u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}"),
            ["Tab \u{4e00}\u{4e8c}\u{4e09}\u{56db}", "\u{4e94}"]
        );
        let closed = "\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}\u{516b}\u{3002}\u{4e5d}";
        assert_eq!(
            cut(closed),
            ["\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}\u{516d}\u{4e03}", "\u{516b}\u{3002}\u{4e5d}"]
        );
        assert_eq!(
            cut("\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94} Tab-1"),
            ["\u{4e00}\u{4e8c}\u{4e09}\u{56db}\u{4e94}", "Tab-1"]
        );
        assert_eq!(lines_of("ab", |_| false), ["a", "b"], "even where nothing fits");
    }
}
