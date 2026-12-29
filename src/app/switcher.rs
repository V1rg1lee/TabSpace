//! The switcher: groups and other windows, the last used first, to go to one of them in a moment.
//!
//! A group is one tile, whatever the number of its tabs, and its tabs can be reached from there. Much smaller than Mission
//! Control, which shows how everything is arranged: here nothing can be moved, renamed or closed.
//!
//! Two ways to use it. Opened by its shortcut, it takes the keyboard and stays until something is chosen. While keys are
//! held (Alt+Tab, or its own shortcut pressed again), letting them go chooses.

use super::*;
use crate::model::alt_tab::{Press, Tell, meaning};
use crate::model::bar::reveal;
use crate::model::history::Place;
use crate::model::overview::fit;
use crate::model::shortcut::Shortcut;
use crate::model::switcher::{Board, Go, Spot, TabsOf, opening};
use crate::model::text;
use crate::platform::icon::Icon;
use crate::platform::keyboard;
use crate::platform::window::Identity;
use overview::{CardOf, Tile};
use overview_view::{Shot, counted, framed};
use run::{Outcome, Ran};
use space::{Reply, precise};
use std::collections::{HashSet, VecDeque};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
use windows_sys::Win32::UI::Accessibility::NotifyWinEvent;
use windows_sys::Win32::UI::WindowsAndMessaging::{OBJID_CLIENT, SetWindowTextW, WA_INACTIVE, WS_EX_TOPMOST};

/// Tile, in logical pixels, like everything below.
const TILE: (i32, i32) = (208, 158);
/// Most columns and rows on screen. More tiles make it scroll.
const MOST: (usize, usize) = (6, 3);
const GAP: i32 = 8;
const PAD: i32 = 16;
/// Name of a tile, above its picture.
const HEAD: i32 = 32;
/// Tabs of the chosen group, or title of the chosen window.
const STRIP: i32 = 36;
const FOOT: i32 = 26;
const CHIP: i32 = 150;
/// Longest time spent at once on icons or on live images.
const SLICE: Duration = Duration::from_millis(20);
/// A short press on Alt+Tab goes to the last place without showing anything.
const HOLD_BACK_MS: u32 = 70;
/// Time between two looks at the keys that are held.
const KEYS_MS: u32 = 15;
/// Same, at the windows shown, while nothing is held.
const IDLE_MS: u32 = 300;

/// Until when it stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    /// Until something is chosen: it has the keyboard.
    No,
    /// Until these keys come up.
    Keys(Shortcut),
    /// Until Alt comes up. The window in use keeps the keyboard.
    Alt,
}

#[derive(Debug)]
struct Item {
    place: Place<Identity>,
    card: CardOf,
    /// Name of its Space, if it is not the one on screen.
    away: Option<String>,
}

#[derive(Debug)]
pub(super) struct Switcher {
    direction: text::Direction,
    pub win: Win,
    canvas: Canvas,
    screen: Monitor,
    items: Vec<Item>,
    spot: Spot,
    first: usize,
    /// Every Space, or the one on screen.
    all: bool,
    pub hold: Hold,
    shown: bool,
    images: bool,
    shots: Vec<Shot>,
    waiting: VecDeque<(Win, Rect)>,
    /// Icons of the windows outside any group.
    icons: HashMap<Win, Option<Icon>>,
    places: HashMap<Win, u128>,
    asked: HashSet<Win>,
    /// Last place of the pointer: Windows announces movements that did not happen.
    pointer: (i32, i32),
    /// Window in use before.
    from: Win,
    asked_at: Instant,
    /// Milliseconds before the first picture was on screen, for the bench.
    opened_in: f64,
}

impl Drop for Switcher {
    fn drop(&mut self) {
        // The images first: they belong to the window.
        self.shots.clear();
        // SAFETY: window made by `make_switcher`, given back only once, from the same thread.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

/// What a point of the panel is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Under {
    Tile(usize),
    Tab(usize),
    Nothing,
}

fn tab_strip(bounds: Rect, dpi: u32, dir: text::Direction, n: usize, front: usize) -> Vec<(usize, Rect)> {
    let s = |v| scale(v, dpi);
    let room = bounds.w() - s(PAD * 2);
    let gap = s(4);
    let wide = ((room + gap) / n.max(1) as i32 - gap).clamp(s(44), s(CHIP));
    let shown = (((room + gap) / (wide + gap)).max(1) as usize).min(n);
    let first = reveal(0, shown, front).min(n - shown);
    let t = bounds.b - s(PAD + FOOT + STRIP) + s(6);
    let all = shown as i32 * (wide + gap) - gap;
    let l = bounds.l + (bounds.w() - all) / 2;
    let at = |k: usize| l + k as i32 * (wide + gap);
    (0..shown).map(|k| (first + k, dir.place(bounds, Rect::new(at(k), t, at(k) + wide, t + s(STRIP - 6))))).collect()
}

#[test]
fn switcher_tab_targets_follow_the_selected_index_in_both_directions() {
    use text::Direction::*;
    let bounds = Rect::new(0, 0, 791, 490);
    for dpi in [96, 120, 144, 192] {
        let a = tab_strip(bounds, dpi, Ltr, 39, 26);
        let b = tab_strip(bounds, dpi, Rtl, 39, 26);
        assert!(b.iter().any(|t| t.0 == 26));
        assert_eq!(a.len(), b.len());
        for ((i, r), (j, s)) in a.into_iter().zip(b) {
            assert_eq!(i, j);
            assert_eq!(Rtl.place(bounds, r), s);
            assert!(s.contains(bounds.r - 1 - r.l, r.t));
        }
    }
}

impl Switcher {
    const fn s(&self, v: i32) -> i32 {
        scale(v, self.screen.dpi)
    }
    fn board(&self) -> Board {
        let work = self.screen.work;
        let room = (work.w() - self.s(PAD * 2 + 40), work.h() - self.s(PAD * 2 + STRIP + FOOT + 60));
        Board::new(self.items.len(), room, MOST, (self.s(TILE.0), self.s(TILE.1)), self.s(GAP))
    }
    fn tabs(&self) -> Vec<TabsOf> {
        self.items.iter().map(|i| (i.card.tabs.len(), i.card.active)).collect()
    }
    fn chosen(&self) -> Option<(&Item, &Tile)> {
        let i = self.items.get(self.spot.item)?;
        Some((i, i.card.tabs.get(self.front(self.spot.item))?))
    }
    /// Tab whose picture tile `i` shows.
    fn front(&self, i: usize) -> usize {
        let active = self.items[i].card.active;
        self.spot.tab.filter(|_| self.spot.item == i).unwrap_or(active)
    }

    /// Pictures of tile `i` drawn in `r`: the tabs visible together, or the one that is chosen.
    fn panes(&self, i: usize, r: Rect) -> Vec<(usize, Rect)> {
        let low = self.s(if self.items[i].away.is_some() { 20 } else { 8 });
        let stage = Rect::new(r.l + self.s(8), r.t + self.s(HEAD), r.r - self.s(8), r.b - low);
        self.items[i].card.stages(self.front(i), stage, self.s(4))
    }

    /// Gives the panel the size of its contents, in the middle of its screen.
    fn measure(&mut self) {
        let (w, h) = self.board().size();
        // Room for the tabs of a group, however few tiles there are.
        let w = w.max(self.s(TILE.0 * 3 + GAP * 2)).min(self.screen.work.w() - self.s(PAD * 2));
        let (w, h) = (w + self.s(PAD * 2), h + self.s(PAD * 2 + STRIP + FOOT));
        if (self.canvas.w, self.canvas.h) != (w, h) {
            self.canvas.resize(w, h);
        }
        let m = self.screen.work;
        let (l, t) = (m.l + (m.w() - w) / 2, m.t + (m.h() - h) / 2);
        self.win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
    }

    fn tile(&self, i: usize) -> Option<Rect> {
        let b = self.board();
        // The tiles stay in the middle when the panel is wider than they are.
        let l = (self.canvas.w - b.size().0) / 2;
        b.place(i, self.first)
            .map(|r| self.direction.place(Rect::new(0, 0, self.canvas.w, self.canvas.h), r.offset(l, self.s(PAD))))
    }

    /// Tabs of the chosen group on screen, with their index.
    fn chips(&self) -> Vec<(usize, Rect)> {
        let Some(i) = self.items.get(self.spot.item).filter(|i| i.card.gid.is_some()) else { return Vec::new() };
        tab_strip(
            Rect::new(0, 0, self.canvas.w, self.canvas.h),
            self.screen.dpi,
            self.direction,
            i.card.tabs.len(),
            self.front(self.spot.item),
        )
    }

    fn under(&self, x: i32, y: i32) -> Under {
        let hit = |r: Rect| r.contains(x, y);
        if let Some((t, _)) = self.chips().into_iter().find(|c| hit(c.1)) {
            return Under::Tab(t);
        }
        let Some(i) = (0..self.items.len()).find(|&i| self.tile(i).is_some_and(hit)) else { return Under::Nothing };
        // In the picture of the chosen group, each pane can be chosen.
        let panes =
            if i == self.spot.item { self.tile(i).map_or_else(Vec::new, |r| self.panes(i, r)) } else { Vec::new() };
        let pane = panes.iter().find(|p| panes.len() > 1 && hit(p.1));
        pane.map_or(Under::Tile(i), |p| Under::Tab(p.0))
    }

    fn icon_of<'a>(&'a self, w: Win, reg: &'a Registry) -> Option<&'a Icon> {
        reg.get(w).map_or_else(|| self.icons.get(&w)?.as_ref(), |m| m.icon.as_ref())
    }

    /// Reads some of the icons that are missing. False if it lacked time.
    fn read_icons(&mut self, reg: &Registry) -> bool {
        let start = Instant::now();
        let loose = self.items.iter().filter(|i| i.card.gid.is_none()).flat_map(|i| &i.card.tabs).map(|t| t.win);
        let missing: Vec<Win> = loose.filter(|w| !self.icons.contains_key(w) && reg.get(*w).is_none()).collect();
        for w in missing {
            if start.elapsed() > SLICE {
                return false;
            }
            // A program that does not answer would make everybody wait.
            self.icons.insert(w, if w.hung() { None } else { Icon::of(w) });
        }
        true
    }

    fn draw(&mut self, th: Theme, reg: &Registry) {
        let rows = self.board();
        self.first =
            reveal(self.first, rows.shown, self.spot.item / rows.cols).min(rows.rows().saturating_sub(rows.shown));
        let mut c = mem::replace(&mut self.canvas, Canvas::new(1, 1, self.screen.dpi));
        let (w, h) = (c.w, c.h);
        // The places below are read from the canvas.
        (self.canvas.w, self.canvas.h) = (w, h);
        c.fill(Rect::new(0, 0, w, h), 0, 0, th.bar);
        let mut wanted = Vec::new();
        for i in 0..self.items.len() {
            if let Some(r) = self.tile(i) {
                self.draw_tile(&mut c, th, reg, i, r, &mut wanted);
            }
        }
        self.draw_strip(&mut c, th, reg);
        self.canvas = c;
        if self.images {
            self.plan(wanted);
        }
        if self.shown {
            self.canvas.copy_to(self.win);
            self.tell();
        }
    }

    fn draw_tile(&self, c: &mut Canvas, th: Theme, reg: &Registry, i: usize, r: Rect, wanted: &mut Vec<(Win, Rect)>) {
        let s = |v| self.s(v);
        let item = &self.items[i];
        let (card, front) = (&item.card, &item.card.tabs[self.front(i)]);
        if self.spot.item == i {
            framed(c, r, s(8), th.accent, th.tab, s(2));
        } else {
            c.fill(r, s(8), s(8), th.hover);
        }
        let ink = card.tint.map(|t| t.rgb(th.is_dark()));
        if let Some(ink) = ink {
            c.fill(Rect::new(r.l + s(10), r.t + s(3), r.r - s(10), r.t + s(5)), 0, 0, ink);
        }
        let line = Rect::new(r.l + s(10), r.t + s(4), r.r - s(10), r.t + s(HEAD));
        let icon = self.direction.place(line, Rect { r: line.l + s(16), ..line });
        match &card.sign {
            Some(sign) => sign.draw(c, reg, icon, s(16), ink.unwrap_or(th.text)),
            None => c.icon(self.icon_of(front.win, reg), icon.l, line.t + s(6), s(16)),
        }
        let count = if card.gid.is_some() { card.tabs.len().to_string() } else { String::new() };
        let wide = if count.is_empty() { 0 } else { c.measure(&count, Face::Strong) + s(14) };
        let name = if card.gid.is_some() { card.name.as_str() } else { front.app.as_str() };
        let room = Rect { l: line.l + s(24), r: line.r - wide - s(4), ..line };
        c.text(&bidi::name(name), self.direction.place(line, room), Face::Strong, Align::Start, th.text);
        if !count.is_empty() {
            let badge = self.direction.place(line, Rect::new(line.r - wide, line.t + s(5), line.r, line.t + s(23)));
            c.fill(badge, s(9), s(9), th.line);
            c.text(&count, badge, Face::Strong, Align::Center, th.text);
        }
        let panes = self.panes(i, r);
        let several = panes.len() > 1;
        for (t, stage) in panes {
            if several {
                let n = s(1).max(1);
                let around = Rect::new(stage.l - n, stage.t - n, stage.r + n, stage.b + n);
                framed(c, around, s(3), if t == self.front(i) { th.accent } else { th.line }, th.hover, n);
            }
            let (x, y) = ((stage.l + stage.r) / 2, (stage.t + stage.b) / 2);
            c.icon(self.icon_of(card.tabs[t].win, reg), x - s(16), y - s(16), s(32));
            wanted.push((card.tabs[t].win, stage));
        }
        if let Some(name) = &item.away {
            let at = Rect::new(r.l + s(8), r.b - s(20), r.r - s(8), r.b - s(1));
            c.text(&bidi::name(name), at, Face::Text, Align::ReadingCenter, th.dim);
        }
    }

    /// The tabs of the chosen group, or the title of the chosen window, and what the keys do.
    fn draw_strip(&self, c: &mut Canvas, th: Theme, reg: &Registry) {
        let s = |v| self.s(v);
        let (w, h) = (c.w, c.h);
        let line = Rect::new(s(PAD), h - s(PAD + FOOT + STRIP) + s(4), w - s(PAD), h - s(PAD + FOOT));
        let chips = self.chips();
        match self.chosen() {
            None => c.text(tr!("switcher.no-window"), line, Face::Text, Align::ReadingCenter, th.dim),
            Some((_, t)) if chips.is_empty() => {
                c.text(&bidi::name(t.called()), line, Face::Text, Align::ReadingCenter, th.text)
            }
            Some((item, _)) => {
                for (k, r) in chips {
                    let (tab, on) = (&item.card.tabs[k], k == self.front(self.spot.item));
                    match (on, self.spot.tab.is_some()) {
                        (true, true) => framed(c, r, s(6), th.accent, th.tab, s(2)),
                        (true, false) => c.fill(r, s(6), s(6), th.tab),
                        _ => c.fill(r, s(6), s(6), th.hover),
                    }
                    let y = (r.t + r.b) / 2 - s(8);
                    let wide = r.w() > s(70);
                    let x = if wide { r.l + s(8) } else { (r.l + r.r) / 2 - s(8) };
                    c.icon(
                        self.icon_of(tab.win, reg),
                        self.direction.place(r, Rect { l: x, r: x + s(16), ..r }).l,
                        y,
                        s(16),
                    );
                    if wide {
                        let ink = if on { th.text } else { th.dim };
                        let room = Rect { l: x + s(22), r: r.r - s(6), ..r };
                        c.text(&bidi::name(tab.called()), self.direction.place(r, room), Face::Text, Align::Start, ink);
                    }
                    if let Some(t) = tab.tint {
                        c.fill(Rect::new(r.l + s(6), r.b - s(2), r.r - s(6), r.b), 0, 0, t.rgb(th.is_dark()));
                    }
                }
            }
        }
        let foot = Rect::new(s(PAD), h - s(FOOT + 8), w - s(PAD), h - s(8));
        let help = match self.spot.tab {
            Some(_) => tr!("switcher.help.tabs"),
            None => tr!("switcher.help"),
        };
        let scope = if self.all { tr!("switcher.every-space") } else { tr!("switcher.this-space") };
        let wide = c.measure(scope, Face::Text) + s(8);
        c.text(
            help,
            self.direction.place(foot, Rect { r: foot.r - wide - s(12), ..foot }),
            Face::Text,
            Align::Start,
            th.dim,
        );
        c.text(scope, self.direction.place(foot, Rect { l: foot.r - wide, ..foot }), Face::Text, Align::Start, th.dim);
    }

    /// Live images to put on these places. Those that are no longer shown go at once.
    fn plan(&mut self, wanted: Vec<(Win, Rect)>) {
        self.shots.retain(|s| wanted.iter().any(|w| w.0 == s.of));
        let (kept, new): (Vec<_>, Vec<_>) = wanted.into_iter().partition(|w| self.shots.iter().any(|s| s.of == w.0));
        for (w, stage) in kept {
            for s in self.shots.iter_mut().filter(|s| s.of == w) {
                s.at = s.size().map_or(s.at, |size| fit(size, stage));
                s.show(255);
            }
        }
        self.waiting = new.into();
    }

    /// Places the images that wait, for a limited time. True if some are left.
    fn place_images(&mut self) -> bool {
        let start = Instant::now();
        while start.elapsed() < SLICE
            && let Some((w, stage)) = self.waiting.pop_front()
        {
            if let Some(mut shot) = Shot::new(self.win, w)
                && let Some(size) = shot.size()
            {
                shot.at = fit(size, stage);
                shot.show(255);
                self.shots.push(shot);
            }
        }
        !self.waiting.is_empty()
    }

    /// Says to a screen reader what is chosen: the name of the window carries it.
    fn tell(&self) {
        let what = self.chosen().map_or_else(
            || tr!("switcher.spoken.nothing").to_owned(),
            |(i, t)| {
                let text = match (i.card.gid, self.spot.tab) {
                    (Some(_), Some(k)) => {
                        return ui_tr!(
                            "switcher.spoken.tab",
                            tab = t.called(),
                            place = k + 1,
                            count = i.card.tabs.len()
                        );
                    }
                    (Some(_), None) => {
                        tr!("switcher.spoken.group", group = bidi::name(&i.card.name), content = counted(&i.card))
                    }
                    _ => text::list(&[bidi::name(&t.app), bidi::name(t.called())]),
                };
                i.away
                    .as_ref()
                    .map_or(text.clone(), |s| tr!("switcher.spoken.elsewhere", what = text, space = bidi::name(s)))
            },
        );
        let name = wide(&tr!("switcher.spoken", what = what));
        // SAFETY: text alive during the call; window of this thread.
        unsafe {
            SetWindowTextW(self.win.hwnd(), name.as_ptr());
            NotifyWinEvent(EVENT_OBJECT_NAMECHANGE, self.win.hwnd(), OBJID_CLIENT, 0);
        }
    }

    /// Puts the panel on screen.
    fn reveal(&mut self) {
        if mem::replace(&mut self.shown, true) {
            return;
        }
        self.pointer = win::cursor();
        // SAFETY: window of this thread.
        unsafe { ShowWindow(self.win.hwnd(), SW_SHOWNOACTIVATE) };
        self.canvas.copy_to(self.win);
        if self.hold == Hold::No {
            self.win.activate();
        }
        self.opened_in = self.asked_at.elapsed().as_secs_f64() * 1000.0;
        self.tell();
    }

    /// What it shows, for the tests.
    pub fn dump(&self, out: &mut String) {
        let r = self.win.rect().unwrap_or_default();
        let hold = match self.hold {
            Hold::No => "no",
            Hold::Keys(_) => "keys",
            Hold::Alt => "alt",
        };
        let _ = writeln!(
            out,
            "switcher {} rect={},{},{},{} items={} at={} tab={} all={} shown={} hold={hold} images={} opened={:.2}",
            self.win.0,
            r.l,
            r.t,
            r.r,
            r.b,
            self.items.len(),
            self.spot.item,
            self.spot.tab.map_or(-1, |t| t as i32),
            self.all,
            self.shown,
            self.shots.len(),
            self.opened_in
        );
        for (i, item) in self.items.iter().enumerate() {
            let mark = if i == self.spot.item { "*" } else { "-" };
            let p = self.tile(i).unwrap_or_default().offset(r.l, r.t);
            let _ = writeln!(
                out,
                "item {mark} {} {},{},{},{} win={} tabs={} away={}",
                item.card.gid.map_or_else(|| "window".to_owned(), |g| format!("group:{g}")),
                p.l,
                p.t,
                p.r,
                p.b,
                item.card.tabs[self.front(i)].win.0,
                item.card.tabs.len(),
                item.away.is_some()
            );
            for (t, p) in self.tile(i).map_or_else(Vec::new, |p| self.panes(i, p)) {
                let p = p.offset(r.l, r.t);
                let _ = writeln!(out, "sw-pane {} {},{},{},{}", item.card.tabs[t].win.0, p.l, p.t, p.r, p.b);
            }
        }
        for (k, p) in self.chips() {
            let p = p.offset(r.l, r.t);
            let _ = writeln!(out, "chip {k} {},{},{},{}", p.l, p.t, p.r, p.b);
        }
    }
}

impl App {
    /// Writes down that this window, or its group, is in use.
    pub(super) fn note_used(&mut self, w: Win) {
        let place = self.group_of(w).map(|g| Place::Group(self.groups[g].id)).or_else(|| {
            let ours = isolation::may_touch(w) && w.is_application();
            Identity::of(w).filter(|_| ours).map(Place::Window)
        });
        if let Some(p) = place {
            self.history.used(p);
        }
    }

    /// Groups that the keys go through: those of this Space, or all of them.
    fn groups_in_reach(&self) -> Vec<u32> {
        let (all, here) = (self.settings.switch_all, self.here());
        let near = |g: &&Group| all || here == 0 || g.space == 0 || g.space == here;
        self.groups.iter().filter(near).map(|g| g.id).collect()
    }

    /// The group in use before the present one.
    pub(super) fn last_group(&self) -> Option<u32> {
        let (reach, now) = (self.groups_in_reach(), self.front_group().map(|g| self.groups[g].id));
        let other = |g: u32| Some(g) != now && reach.contains(&g);
        // One that was never in front comes last.
        self.history.last_group(other).or_else(|| reach.iter().copied().find(|&g| other(g)))
    }

    /// The group after or before the present one, in an order that never changes by itself.
    pub(super) fn group_beside(&self, back: bool) -> Option<u32> {
        let reach = self.groups_in_reach();
        let now = self.front_group().map(|g| self.groups[g].id);
        let Some(at) = now.and_then(|now| reach.iter().position(|&g| g == now)) else { return self.last_group() };
        Some(reach[opening(reach.len(), Some(at), back)]).filter(|&g| Some(g) != now)
    }

    pub(super) fn go_to_group(&mut self, gid: Option<u32>) -> Ran {
        let Some(g) = gid.and_then(|g| self.index(g)) else { return Err(tr!("groups.no-other").into()) };
        self.go_to_window(self.groups[g].tabs.active())
    }

    /// Everything that can be gone to, the last used first.
    fn switcher_items(&self, all: bool, places: &HashMap<Win, u128>) -> Vec<Item> {
        let (spaces, here) = self.spaces_of(places);
        let alone = spaces.len() < 2;
        let front: Vec<Win> = win::applications();
        let mut out: Vec<(usize, usize, Item)> = Vec::new();
        for s in spaces.into_iter().filter(|s| all || alone || s.id == here) {
            for card in s.cards {
                let Some(w) = card.tabs.get(card.active).map(|t| t.win) else { continue };
                let window = || Identity::of(w).map(Place::Window);
                let Some(place) = card.gid.map(Place::Group).or_else(window) else { continue };
                if !all && self.is_away(w) {
                    continue;
                }
                let room = self.away_in(w);
                let away = (s.id != here && !alone).then(|| s.name.clone()).or(room);
                // Never used since TabSpace started: as they are on screen, from the front to the back.
                let depth = front.iter().position(|f| *f == w).unwrap_or(usize::MAX);
                out.push((self.history.rank(place), depth, Item { place, card, away }));
            }
        }
        out.sort_by_key(|x| (x.0, x.1));
        out.into_iter().map(|x| x.2).collect()
    }

    /// Opens the switcher, or goes on if it is there.
    pub(super) fn open_switcher(&mut self, hold: Hold, back: bool) {
        let step = if back { Go::Previous } else { Go::Next };
        if let Some(sw) = self.switcher.as_mut() {
            // Its shortcut again: from now on, letting the keys go chooses.
            sw.hold = if sw.hold == Hold::Alt { Hold::Alt } else { hold };
            self.arm_shared(Shared::Switch, KEYS_MS);
            return self.switcher_told(Tell::Go(step));
        }
        let asked_at = Instant::now();
        self.palette = None;
        self.close_picker();
        self.navigator = None;
        self.card = None;
        self.end_rename(true);
        self.close_overview();
        self.layout = Layout::read();
        let from = root_owner(win::foreground());
        self.note_used(from);
        let (groups, history) = (&self.groups, &mut self.history);
        history.keep(|p| match *p {
            Place::Group(id) => groups.iter().any(|g| g.id == id),
            Place::Window(id) => id.holds(),
        });
        let all = self.settings.switch_all;
        let items = self.switcher_items(all, &HashMap::new());
        let used = items.iter().position(|i| i.card.tabs.iter().any(|t| t.win == from));
        let screen = self.screen_in_use();
        let quiet = if hold == Hold::Alt { WS_EX_NOACTIVATE } else { 0 };
        let win = create_window("TabSpaceSwitcher", WS_EX_TOPMOST | WS_EX_TOOLWINDOW | quiet);
        let round = DWMWCP_ROUND;
        // SAFETY: window just made, value alive during the call, of the size given.
        unsafe {
            DwmSetWindowAttribute(win.hwnd(), DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const round).cast(), 4);
        }
        let mut sw = Switcher {
            direction: text::Direction::current(),
            win,
            canvas: Canvas::new(1, 1, screen.dpi),
            screen,
            spot: Spot { item: opening(items.len(), used, back), tab: None },
            items,
            first: 0,
            all,
            // Pressed once, it stays. The keys count from the second time.
            hold: if hold == Hold::Alt { hold } else { Hold::No },
            shown: false,
            images: self.settings.switch_images,
            shots: Vec::new(),
            waiting: VecDeque::new(),
            icons: HashMap::new(),
            places: HashMap::new(),
            asked: HashSet::new(),
            pointer: win::cursor(),
            from,
            asked_at,
            opened_in: 0.0,
        };
        sw.measure();
        sw.read_icons(&self.reg);
        sw.draw(self.theme, &self.reg);
        let later = sw.hold == Hold::Alt;
        if !later {
            sw.reveal();
        }
        self.switcher = Some(sw);
        self.arm_shared(Shared::Switch, if later { HOLD_BACK_MS } else { 1 });
        if all {
            self.locate_for_switcher();
        }
    }

    /// Closes it without going anywhere.
    pub(super) fn close_switcher(&mut self) {
        let Some(sw) = self.switcher.take() else { return };
        self.alt_tab_closed();
        let had_keyboard = win::foreground() == sw.win;
        let from = sw.from;
        if had_keyboard && from.exists() && from.visible() && !from.cloaked() && !from.minimized() {
            from.activate();
        }
        drop(sw);
        if had_keyboard {
            self.refocus();
        }
    }

    /// Asks where the windows of the other Spaces are, once for each.
    fn locate_for_switcher(&mut self) {
        let Some(sw) = self.switcher.as_mut().filter(|_| self.spaces_ok) else { return };
        let known = |w: &Win| self.reg.get(*w).is_some() || !isolation::may_touch(*w);
        let elsewhere = win::applications_elsewhere().into_iter().filter(|w| !known(w));
        let new: Vec<Win> = elsewhere.filter(|w| sw.asked.insert(*w)).collect();
        if !new.is_empty() {
            self.ask(move || {
                let at = Helper::locate(&new);
                Reply::Placed(at.map(|at| new.into_iter().zip(at).collect()))
            });
        }
    }

    pub(super) fn placed_for_switcher(&mut self, at: &[(Win, u128)]) {
        if let Some(sw) = self.switcher.as_mut() {
            sw.places.extend(at.iter().copied().filter(|x| precise(x.1)));
            self.reread_switcher();
        }
    }

    /// Reads everything again. What was chosen stays chosen, if it is still there.
    fn reread_switcher(&mut self) {
        let Some((all, places)) = self.switcher.as_ref().map(|s| (s.all, s.places.clone())) else { return };
        let items = self.switcher_items(all, &places);
        let Some(sw) = self.switcher.as_mut() else { return };
        let before = sw.items.get(sw.spot.item).map(|i| i.place);
        let same = before.and_then(|p| items.iter().position(|i| i.place == p));
        let item = same.unwrap_or_else(|| sw.spot.item.min(items.len().saturating_sub(1)));
        let tabs = items.get(item).map_or(0, |i| i.card.tabs.len());
        sw.spot = Spot { item, tab: sw.spot.tab.filter(|&t| same.is_some() && t < tabs && tabs > 1) };
        sw.items = items;
        sw.measure();
        sw.read_icons(&self.reg);
        sw.draw(self.theme, &self.reg);
        self.arm_shared(Shared::Switch, 1);
    }

    /// Next look at the keys that are held, the icons, the live images and the windows shown.
    pub(super) fn step_switcher(&mut self) {
        let Some(sw) = self.switcher.as_mut() else { return };
        match sw.hold {
            // Alt that comes up is announced before. If it was not, the user is elsewhere: another session, or the
            // screen that locks the computer.
            Hold::Alt if !keyboard::held_now().alt => return self.close_switcher(),
            Hold::Keys(s) if !win::still_held(s) => return self.accept_switcher(),
            _ => {}
        }
        sw.reveal();
        let known = sw.icons.len();
        let busy = !sw.read_icons(&self.reg) | sw.place_images();
        if sw.icons.len() != known {
            sw.draw(self.theme, &self.reg);
        }
        let gone = sw.items.iter().flat_map(|i| &i.card.tabs).any(|t| !t.win.exists());
        let wait = if busy {
            1
        } else if sw.hold == Hold::No {
            IDLE_MS
        } else {
            KEYS_MS
        };
        self.arm_shared(Shared::Switch, wait);
        if gone {
            self.reread_switcher();
        }
    }

    /// A key, whoever read it.
    pub(super) fn switcher_told(&mut self, t: Tell) {
        let Some(sw) = self.switcher.as_mut() else { return };
        match t {
            Tell::Open { .. } => {}
            Tell::Accept => return self.accept_switcher(),
            Tell::Cancel => return self.close_switcher(),
            Tell::Tab(n) => {
                let tabs = sw.items.get(sw.spot.item).map_or(1, |i| i.card.tabs.len());
                sw.spot.tab = Some(usize::from(n).clamp(1, tabs) - 1);
                return self.accept_switcher();
            }
            Tell::Everywhere => {
                sw.all = !sw.all;
                self.reread_switcher();
                if self.switcher.as_ref().is_some_and(|s| s.all) {
                    self.locate_for_switcher();
                }
                return;
            }
            Tell::Arrow(arrow) => {
                let to = arrow.go(sw.direction);
                return self.switcher_told(Tell::Go(to));
            }
            Tell::Go(to) => {
                let (tabs, cols) = (sw.tabs(), sw.board().cols);
                sw.spot = sw.spot.go(to, &tabs, cols);
            }
        }
        sw.draw(self.theme, &self.reg);
        sw.reveal();
        self.arm_shared(Shared::Switch, 1);
    }

    /// Goes to what is chosen. The panel leaves once the window is there: nothing else shows in between.
    fn accept_switcher(&mut self) {
        let Some(sw) = self.switcher.take() else { return };
        self.alt_tab_closed();
        let goal = sw.chosen().and_then(|(i, t)| match i.place {
            // The tab in use may have changed since.
            Place::Group(gid) if sw.spot.tab.is_none() => self.index(gid).map(|g| self.groups[g].tabs.active()),
            Place::Group(_) => self.group_of(t.win).map(|_| t.win),
            Place::Window(id) => id.verified().then_some(id.win),
        });
        if sw.hold != Hold::No {
            // The window in use has the keyboard, and Windows would only let it give its place.
            win::claim_front();
        }
        let ran = match goal {
            Some(w) => self.go_to_window(w),
            None if sw.items.is_empty() => Ok(Outcome::Done),
            None => Err(tr!("windows.gone").into()),
        };
        let had_keyboard = win::foreground() == sw.win;
        drop(sw);
        if had_keyboard && ran != Ok(Outcome::Started) {
            self.refocus();
        }
        self.after(ran);
    }

    pub(super) fn on_switcher(&mut self, m: u32, w: usize, x: i32, y: i32) {
        let Some(sw) = self.switcher.as_mut() else { return };
        match m {
            WM_PAINT => sw.canvas.copy_to(sw.win),
            // The user went somewhere else: the keyboard is already there.
            WM_ACTIVATE if w as u32 & 0xffff == WA_INACTIVE && sw.hold != Hold::Alt => {
                self.switcher = None;
            }
            WM_MOUSEMOVE if mem::replace(&mut sw.pointer, win::cursor()) != win::cursor() => {
                let to = match sw.under(x, y) {
                    Under::Tile(item) if item != sw.spot.item => Spot { item, tab: None },
                    Under::Tab(t) => Spot { tab: Some(t), ..sw.spot },
                    _ => return,
                };
                if to != sw.spot {
                    sw.spot = to;
                    sw.draw(self.theme, &self.reg);
                    self.arm_shared(Shared::Switch, 1);
                }
            }
            WM_LBUTTONUP => {
                match sw.under(x, y) {
                    Under::Tile(item) if item != sw.spot.item => sw.spot = Spot { item, tab: None },
                    Under::Tile(_) => {}
                    Under::Tab(t) => sw.spot.tab = Some(t),
                    Under::Nothing => return,
                }
                self.accept_switcher();
            }
            WM_MOUSEWHEEL => {
                let back = (w >> 16) as i16 > 0;
                self.switcher_told(Tell::Go(if back { Go::Previous } else { Go::Next }));
            }
            WM_KEYDOWN => {
                let shift = keyboard::held().shift;
                if let Some(t) = meaning(Press { key: w as u16, down: true, shift, ..Press::default() }) {
                    self.switcher_told(t);
                }
            }
            _ => {}
        }
    }
}
