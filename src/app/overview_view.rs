//! Picture of Mission Control: places, drawing, and the live images that DWM composes over it.

use super::overview::{CardOf, FADE, Focus, Hit, Onto, Overview, Spot, Tile};
use super::*;
use crate::model::bar::reveal;
use crate::model::overview::{Grid, fit, miniature, strip};
use crate::model::text::Direction;
use crate::platform::gfx::mix;
use windows_sys::Win32::Foundation::{RECT, SIZE};
use windows_sys::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE, DwmQueryThumbnailSourceSize,
    DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{LWA_ALPHA, SetLayeredWindowAttributes};

/// Border of the whole screen, in logical pixels, like everything below.
const EDGE: i32 = 40;
const FIELD: (i32, i32) = (420, 36);
const TILE: (i32, i32) = (128, 216);
/// Name and count under the picture of a Space.
const UNDER: i32 = 44;
const HEAD: i32 = 36;
const FOOT: i32 = 40;
const CHIP: i32 = 28;
const ROW: i32 = 52;
/// Longest time spent on live images at once.
const IMAGES: Duration = Duration::from_millis(30);
/// Most windows in the picture of a Space.
const MINIS: usize = 8;

/// Live image of a window, given back with its value.
#[derive(Debug)]
pub(super) struct Shot {
    id: isize,
    pub of: Win,
    pub at: Rect,
}

impl Drop for Shot {
    fn drop(&mut self) {
        // SAFETY: registered by `new`, given back only once. Without effect if one of the windows is gone.
        unsafe { DwmUnregisterThumbnail(self.id) };
    }
}

impl Shot {
    /// `None` if the application keeps its content for itself, or if DWM refuses.
    pub fn new(host: Win, of: Win) -> Option<Self> {
        let mut id = 0;
        // SAFETY: windows of Windows, checked by the call; `id` is valid for writing.
        let ok = card::may_show(of) && unsafe { DwmRegisterThumbnail(host.hwnd(), of.hwnd(), &mut id) } >= 0;
        ok.then_some(Self { id, of, at: Rect::default() })
    }
    pub fn size(&self) -> Option<(i32, i32)> {
        let mut s = SIZE::default();
        // SAFETY: image registered by `new`; `s` is valid for writing.
        let ok = unsafe { DwmQueryThumbnailSourceSize(self.id, &mut s) } >= 0;
        (ok && s.cx > 0 && s.cy > 0).then_some((s.cx, s.cy))
    }
    pub fn show(&self, opacity: u8) {
        let r = self.at;
        let p = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
            rcDestination: RECT { left: r.l, top: r.t, right: r.r, bottom: r.b },
            opacity,
            fVisible: 1,
            ..Default::default()
        };
        // SAFETY: complete structure, image registered by `new`.
        unsafe { DwmUpdateThumbnailProperties(self.id, &p) };
    }
}

/// Where everything is, for the present contents.
#[derive(Debug)]
pub(super) struct View {
    pub direction: Direction,
    dpi: u32,
    field: Rect,
    /// Spaces; `None` for those that do not fit.
    pub tiles: Vec<Option<Rect>>,
    pub new: Rect,
    head: Rect,
    pub save: Rect,
    pub workspaces: Rect,
    pub main: Rect,
    foot: Rect,
    pub grid: Grid,
}

impl View {
    pub fn of(o: &Overview) -> Self {
        Self::layout(
            (o.canvas.w, o.canvas.h, o.canvas.dpi),
            (o.spaces.len(), o.at),
            (o.space().cards.len(), o.first_row),
            o.searching(),
            Direction::current(),
        )
    }

    fn layout(
        (w, h, dpi): (i32, i32, u32),
        (spaces, selected): (usize, usize),
        (cards, first_row): (usize, usize),
        searching: bool,
        direction: Direction,
    ) -> Self {
        let s = |v| scale(v, dpi);
        let field = Rect::new((w - s(FIELD.0)) / 2, s(20), (w + s(FIELD.0)) / 2, s(20 + FIELD.1));
        let (gap, plus) = (s(14), s(56));
        let row = Rect::new(s(EDGE), field.b + s(16), w - s(EDGE) - plus - gap, 0);
        let mut tiles = strip(row, spaces, selected, (s(TILE.0), s(TILE.1)), gap);
        // The picture of a Space has the shape of the screen, but a very narrow or tall one must leave room.
        let width = tiles.iter().flatten().next().map_or(s(TILE.0), |r| r.w());
        let bottom = row.t + (width * h / w.max(1)).min(h / 5) + s(UNDER);
        tiles.iter_mut().flatten().for_each(|r| r.b = bottom);
        let right = tiles.iter().flatten().last().map_or(row.l, |r| r.r) + gap;
        let new = Rect::new(right, row.t, right + plus, bottom - s(UNDER));
        let head = Rect::new(s(EDGE), bottom + s(14), w - s(EDGE), bottom + s(14 + HEAD));
        let main = Rect::new(s(EDGE), head.b + s(8), w - s(EDGE), h - s(FOOT + 8));
        let foot = Rect::new(s(EDGE), h - s(FOOT), w - s(EDGE), h - s(8));
        let grid = Grid::new(main, cards, dpi);
        // The heading starts where the cards do.
        let first = grid.place(first_row * grid.cols, first_row).filter(|_| !searching);
        let head = Rect { l: first.map_or(head.l, |r| r.l), ..head };
        // Two buttons at the end of the heading, if there is room for them and the name.
        let end = grid.place(grid.cols - 1, 0).map_or(head.r, |r| r.r.max(head.l + s(560))).min(w - s(EDGE));
        let workspaces = Rect::new(end - s(132), head.t, end, head.t + s(32));
        let save = Rect::new(workspaces.l - s(8 + 160), workspaces.t, workspaces.l - s(8), workspaces.b);
        let head = Rect { r: save.l - s(12), ..head };
        let place = |r| direction.place(main, r);
        for tile in tiles.iter_mut().flatten() {
            *tile = place(*tile);
        }
        Self {
            direction,
            dpi,
            field: place(field),
            tiles,
            new: place(new),
            head: place(head),
            save: place(save),
            workspaces: place(workspaces),
            main,
            foot,
            grid,
        }
    }

    /// Mirror the container only. Pane and monitor coordinates inside it are physical.
    pub fn card(&self, i: usize, first: usize) -> Option<Rect> {
        self.grid.place(i, first).map(|r| self.direction.place(self.main, r))
    }

    fn preview(&self) -> Rect {
        let r = self.main;
        self.direction.place(r, Rect { l: r.l + r.w() * 52 / 100, b: r.t + r.h() * 3 / 4, ..r })
    }

    fn picture(&self, tile: Rect) -> Rect {
        Rect { b: tile.b - scale(UNDER, self.dpi), ..tile }
    }

    pub fn space_name(&self, tile: Rect) -> Rect {
        let y = self.picture(tile).b;
        Rect::new(tile.l, y + scale(4, self.dpi), tile.r, y + scale(24, self.dpi))
    }

    fn title_line(&self, r: Rect) -> Rect {
        let s = |n| scale(n, self.dpi);
        Rect::new(r.l + s(14), r.t + s(8), r.r - s(14), r.t + s(36))
    }

    pub fn title_name(&self, r: Rect, icon: bool, side_width: i32) -> Rect {
        let line = self.title_line(r);
        let l = line.l + if icon { scale(24, self.dpi) } else { 0 };
        let end = line.r - side_width.min(line.w() / 3) - scale(10, self.dpi);
        self.direction.place(line, Rect { l, r: end, ..line })
    }

    pub fn chip_name(&self, chip: Rect, pinned: bool) -> Rect {
        let s = |n| scale(n, self.dpi);
        let (start, end) = if chip.w() < s(72) {
            (4, 4)
        } else if pinned {
            (28, 22)
        } else {
            (28, 6)
        };
        self.direction.place(chip, Rect { l: chip.l + s(start), r: chip.r - s(end), ..chip })
    }

    /// Tabs of card `i` drawn in `r`, with their index: all of them, or those around the one in front.
    pub fn chips(&self, o: &Overview, i: usize, r: Rect) -> Vec<(usize, Rect)> {
        let card = &o.space().cards[i];
        if card.gid.is_none() {
            return Vec::new();
        }
        self.tab_strip(r, card.tabs.len(), o.front(i))
    }

    fn tab_strip(&self, r: Rect, n: usize, front: usize) -> Vec<(usize, Rect)> {
        let s = |v| scale(v, self.dpi);
        let (gap, room) = (s(4), r.w() - s(20));
        let shown = (((room + gap) / (s(34) + gap)).max(1) as usize).min(n);
        let first = reveal(0, shown, front).min(n - shown);
        let w = ((room + gap) / shown as i32 - gap).min(s(168));
        let at = |k: usize| {
            let l = r.l + s(10) + k as i32 * (w + gap);
            (first + k, self.direction.place(r, Rect::new(l, r.b - s(10 + CHIP), l + w, r.b - s(10))))
        };
        (0..shown).map(at).collect()
    }

    /// Room for the image of a card.
    fn stage(&self, card: &CardOf, r: Rect) -> Rect {
        let s = |v| scale(v, self.dpi);
        let bottom = if card.gid.is_some() { r.b - s(18 + CHIP) } else { r.b - s(10) };
        Rect::new(r.l + s(10), r.t + s(42), r.r - s(10), bottom)
    }

    /// Pictures of card `i` drawn in `r`: the tabs visible together, or the one that is chosen.
    pub fn panes(&self, o: &Overview, i: usize, r: Rect) -> Vec<(usize, Rect)> {
        let card = &o.space().cards[i];
        card.stages(o.front(i), self.stage(card, r), scale(4, self.dpi))
    }

    /// Tab whose picture is there, for a card that shows several.
    pub fn pane(&self, o: &Overview, i: usize, (x, y): (i32, i32)) -> Option<usize> {
        let all = self.panes(o, i, self.card(i, o.first_row)?);
        all.into_iter().find(|p| p.1.contains(x, y)).map(|p| p.0).filter(|_| o.space().cards[i].layout.is_some())
    }

    /// Results on screen, from the one that keeps the selection visible.
    pub fn hits(&self, o: &Overview) -> Vec<(usize, Rect)> {
        let at = if let Focus::Hit(i) = o.focus { i } else { 0 };
        self.results(o.hits.len(), at)
    }

    fn results(&self, count: usize, at: usize) -> Vec<(usize, Rect)> {
        let row = scale(ROW, self.dpi);
        let shown = (self.main.h() / row).max(1) as usize;

        let first = reveal(0, shown, at);
        let right = self.main.l + self.main.w() * 48 / 100;
        let place = |k: usize| {
            let t = self.main.t + k as i32 * row;
            self.direction.place(self.main, Rect::new(self.main.l, t, right, t + row))
        };
        (first..count).take(shown).enumerate().map(|(k, i)| (i, place(k))).collect()
    }

    pub fn spot(&self, o: &Overview, (x, y): (i32, i32)) -> Spot {
        let on = |r: &Rect| r.contains(x, y);
        if let Some(i) = self.tiles.iter().position(|r| r.as_ref().is_some_and(on)) {
            return Spot::Space(i);
        }
        if on(&self.new) {
            return Spot::New;
        }
        if o.searching() {
            return self.hits(o).into_iter().find(|h| on(&h.1)).map_or(Spot::Nothing, |h| Spot::Hit(h.0));
        }
        if on(&self.save) {
            return Spot::Save;
        }
        if on(&self.workspaces) {
            return Spot::Workspaces;
        }
        for i in 0..o.space().cards.len() {
            let Some(r) = self.card(i, o.first_row).filter(on) else { continue };
            let chip = self.chips(o, i, r).into_iter().find(|c| on(&c.1));
            return chip.map_or(Spot::Card(i), |c| Spot::Tab(i, c.0));
        }
        if y > self.head.t { Spot::Room } else { Spot::Nothing }
    }
}

/// From 0 to 1, fast at first.
pub(super) fn eased(since: Instant) -> f64 {
    let t = (since.elapsed().as_secs_f64() / FADE.as_secs_f64()).min(1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Opacity of the whole window, images included.
pub(super) fn set_opacity(w: Win, part: f64) {
    // SAFETY: layered window of this program; without effect once it is gone.
    unsafe { SetLayeredWindowAttributes(w.hwnd(), 0, (part * 255.0) as u8, LWA_ALPHA) };
}

impl Overview {
    /// Shows the images as they must be at this moment of their transition.
    pub fn fade(&mut self) {
        let part = self.changed.map_or(1.0, eased);
        self.shots.iter().for_each(|s| s.show((part * 255.0) as u8));
        self.changed = self.changed.filter(|_| part < 1.0);
    }

    /// Live images to put on these places. Those that are no longer shown go at once.
    fn plan_shots(&mut self, wanted: Vec<(Win, Rect)>) {
        self.shots.retain(|s| wanted.iter().any(|w| w.0 == s.of));
        let (kept, new): (Vec<_>, Vec<_>) = wanted.into_iter().partition(|w| self.shots.iter().any(|s| s.of == w.0));
        for (w, stage) in kept {
            for s in self.shots.iter_mut().filter(|s| s.of == w) {
                s.at = s.size().map_or(s.at, |size| fit(size, stage));
            }
        }
        self.waiting = new.into();
    }

    /// Places the images that wait, for a limited time: DWM may take a whole picture of the screen for each of them.
    /// The rest comes at the next step.
    pub fn place_images(&mut self) {
        let start = Instant::now();
        let late = || start.elapsed() > IMAGES;
        while let Some((w, stage)) = (!late()).then(|| self.waiting.pop_front()).flatten() {
            if let Some(mut shot) = Shot::new(self.win, w)
                && let Some(size) = shot.size()
            {
                shot.at = fit(size, stage);
                self.shots.push(shot);
            }
        }
        while let Some((w, at)) = (!late()).then(|| self.waiting_minis.pop_front()).flatten() {
            if let Some(mut shot) = Shot::new(self.win, w) {
                shot.at = at;
                shot.show(255);
                self.minis.push(shot);
            }
        }
        self.fade();
    }

    /// True while something has to be done at the next step.
    pub fn moving(&self) -> bool {
        self.changed.is_some() || !self.waiting.is_empty() || !self.waiting_minis.is_empty()
    }

    /// The small pictures of the Spaces: each window where it is on its own screen, the one in front last.
    fn plan_minis(&mut self, v: &View) {
        let mut wanted: Vec<(Win, Rect)> = Vec::new();
        for (space, tile) in self.spaces.iter().zip(&v.tiles) {
            let Some(tile) = tile else { continue };
            let pad = scale(3, v.dpi);
            let p = v.picture(*tile);
            let into = Rect::new(p.l + pad, p.t + pad, p.r - pad, p.b - pad);
            let shown = |c: &CardOf| -> Vec<(Win, Rect)> {
                c.visible().into_iter().filter_map(|t| Some((c.tabs[t].win, c.tabs[t].at?))).collect()
            };
            let mut all: Vec<(Win, Rect)> = space.cards.iter().flat_map(shown).take(MINIS).collect();
            // Windows of the present Space are known from the top to the bottom, after the groups.
            all.reverse();
            let mini = |(w, at): (Win, Rect)| Some((w, miniature(at, Monitor::at_rect(at).full, into)?));
            wanted.extend(all.into_iter().filter_map(mini));
        }
        if wanted != self.planned_minis {
            // The last registered one is on top: all of them again, in order.
            self.minis.clear();
            self.waiting_minis = wanted.iter().copied().collect();
            self.planned_minis = wanted;
        }
    }

    /// Draws everything in the image, and plans the live ones. The caller copies the image into the window, then
    /// places them.
    pub fn draw(&mut self, th: Theme, reg: &Registry) {
        let v = View::of(self);
        let mut c = match Canvas::try_new(1, 1, self.canvas.dpi) {
            Some(small) => mem::replace(&mut self.canvas, small),
            None => return,
        };
        // Quiet behind the windows, and different from the cards in both themes.
        let ground = mix(th.bar, th.text, 8);
        c.fill(Rect::new(0, 0, c.w, c.h), 0, 0, ground);
        self.draw_field(&mut c, &v, th);
        self.draw_strip(&mut c, &v, th, reg);
        let mut wanted = Vec::new();
        if self.searching() {
            self.draw_hits(&mut c, &v, th, reg, &mut wanted);
        } else {
            self.draw_cards(&mut c, &v, th, reg, &mut wanted);
        }
        let help = if self.searching() { tr!("mission-control.help.search") } else { tr!("mission-control.help") };
        c.text(self.note.as_deref().unwrap_or(help), v.foot, Face::Text, Align::ReadingCenter, th.dim);
        self.canvas = c;
        self.plan_shots(wanted);
        self.plan_minis(&v);
    }

    fn icon_of<'a>(&'a self, w: Win, reg: &'a Registry) -> Option<&'a icon::Icon> {
        reg.get(w).map_or_else(|| self.icons.get(&w).and_then(Option::as_ref), |m| m.icon.as_ref())
    }

    fn draw_field(&self, c: &mut Canvas, v: &View, th: Theme) {
        let s = |x| scale(x, v.dpi);
        let r = v.field;
        framed(c, r, s(8), if self.searching() { th.accent } else { th.line }, th.tab, s(1).max(1));
        c.text(
            "\u{e721}",
            v.direction.place(r, Rect::new(r.l + s(8), r.t, r.l + s(36), r.b)),
            Face::Symbol,
            Align::Center,
            th.dim,
        );
        let room = v.direction.place(r, Rect::new(r.l + s(38), r.t, r.r - s(12), r.b));
        if self.searching() {
            let x = c.query(&self.query, room, th.text, s(2));
            c.fill(Rect::new(x, r.t + s(10), x + s(1).max(1), r.b - s(10)), 0, 0, th.text);
        } else {
            c.text(tr!("mission-control.search"), room, Face::Text, Align::Start, th.dim);
        }
    }

    fn draw_strip(&self, c: &mut Canvas, v: &View, th: Theme, reg: &Registry) {
        let s = |x| scale(x, v.dpi);
        for (i, (space, r)) in self.spaces.iter().zip(&v.tiles).enumerate() {
            let Some(r) = *r else { continue };
            let p = v.picture(r);
            let (chosen, target) = (i == self.at, self.drop == Some(Onto::Space(space.id)));
            let (edge, width) = match () {
                () if target => (th.accent, s(4)),
                () if chosen && self.focus == Focus::Space => (th.accent, s(3)),
                () if chosen => (mix(th.line, th.accent, 150), s(2)),
                () if self.hover == Spot::Space(i) => (th.dim, s(1).max(1)),
                () => (th.line, s(1).max(1)),
            };
            framed(c, p, s(8), edge, if target { mix(th.hover, th.accent, 60) } else { th.hover }, width);
            // Without any window to show in miniature, an icon for each card.
            let bare = space.cards.iter().all(|k| k.tabs[k.active].at.is_none());
            let icons: Vec<Win> = space.cards.iter().filter(|_| bare).take(5).map(|k| k.tabs[k.active].win).collect();
            let l = (p.l + p.r - icons.len() as i32 * s(24)) / 2;
            for (k, w) in icons.into_iter().enumerate() {
                let x = l + k as i32 * s(24) + s(4);
                c.icon(
                    self.icon_of(w, reg),
                    v.direction.place(p, Rect { l: x, r: x + s(16), ..p }).l,
                    (p.t + p.b) / 2 - s(8),
                    s(16),
                );
            }
            let here = space.id == self.current || space.shown;
            let name = v.space_name(r);
            let mut label = bidi::name(&space.name).into_owned();
            if here {
                // A dot, and not only a color.
                label.insert_str(0, "\u{25cf} ");
            }
            c.text(&label, name, Face::Strong, Align::ReadingCenter, if here || chosen { th.text } else { th.dim });
            let count = Rect::new(r.l, p.b + s(22), r.r, p.b + s(40));
            c.text(&space.count(), count, Face::Text, Align::ReadingCenter, th.dim);
        }
        let on = self.focus == Focus::New || self.drop == Some(Onto::NewSpace);
        let edge = if on { th.accent } else { th.line };
        let back = if on || self.hover == Spot::New { th.tab } else { th.hover };
        framed(c, v.new, s(8), edge, back, if on { s(3) } else { s(1).max(1) });
        c.text("\u{e710}", v.new, Face::Symbol, Align::Center, th.text);
    }

    fn draw_cards(&self, c: &mut Canvas, v: &View, th: Theme, reg: &Registry, wanted: &mut Vec<(Win, Rect)>) {
        let s = |x| scale(x, v.dpi);
        let space = self.space();
        let here = if space.shown {
            Some(tr!("mission-control.on-its-screen"))
        } else if space.id == self.current {
            Some(tr!("mission-control.current-space"))
        } else {
            None
        };
        c.text(&bidi::name(&space.name), v.head, Face::Title, Align::Start, th.text);
        let x = v.head.l + c.measure(&bidi::name(&space.name), Face::Title) + s(14);
        let (hidden, sub) = (v.grid.rows().saturating_sub(v.grid.shown), Rect { l: x, t: v.head.t + s(5), ..v.head });
        let more = (hidden > 0).then(|| {
            let last = (self.first_row + v.grid.shown).min(v.grid.rows());
            ui_tr!("mission-control.rows", first = self.first_row + 1, last = last, all = v.grid.rows())
        });
        let parts: Vec<String> = [Some(space.count()), here.map(str::to_owned), more].into_iter().flatten().collect();
        c.text(&parts.join(" \u{b7} "), v.direction.place(v.head, sub), Face::Text, Align::Start, th.dim);
        for (r, spot, text) in [
            (v.save, Spot::Save, tr!("mission-control.save")),
            (v.workspaces, Spot::Workspaces, tr!("mission-control.workspaces")),
        ] {
            let hover = self.hover == spot;
            framed(
                c,
                r,
                s(6),
                if hover { th.dim } else { th.line },
                if hover { th.tab } else { th.hover },
                s(1).max(1),
            );
            c.text(text, r, Face::Text, Align::ReadingCenter, th.text);
        }
        if space.cards.is_empty() {
            let on = matches!(self.drop, Some(Onto::Space(id)) if id == space.id);
            let mid = (v.main.t + v.main.b) / 2;
            let line = |t| Rect::new(v.main.l, mid + s(t), v.main.r, mid + s(t + 26));
            let ink = if on { th.accent } else { th.text };
            c.text(tr!("mission-control.nothing-open"), line(-30), Face::Title, Align::ReadingCenter, ink);
            let hint = tr!("mission-control.nothing-open.detail");
            c.text(hint, line(4), Face::Text, Align::ReadingCenter, th.dim);
        }
        for (i, card) in space.cards.iter().enumerate() {
            let Some(r) = v.card(i, self.first_row) else { continue };
            let focused = matches!(self.focus, Focus::Card(f, _) if f == i);
            let target = self.drop == Some(Onto::Card(i));
            let (edge, width) = match () {
                () if target => (th.accent, s(4)),
                () if focused => (th.accent, s(2)),
                () => (th.line, s(1).max(1)),
            };
            framed(c, r, s(10), edge, if focused || target { th.tab } else { th.hover }, width);
            let front = &card.tabs[self.front(i)];
            self.draw_title(c, v, th, reg, card, front, r);
            let panes = v.panes(self, i, r);
            let several = panes.len() > 1;
            for (t, stage) in panes {
                if several {
                    // The pane in use has a border: the keyboard goes there.
                    let n = s(2);
                    let around = Rect::new(stage.l - n, stage.t - n, stage.r + n, stage.b + n);
                    framed(c, around, s(4), if t == self.front(i) { th.accent } else { th.line }, th.hover, n);
                }
                self.draw_stand_in(c, v, th, reg, &card.tabs[t], stage);
                wanted.push((card.tabs[t].win, stage));
            }
            let chips = v.chips(self, i, r);
            // The tabs of a stack share a ground of its color.
            for run in chips.chunk_by(|a, b| {
                let of = |t: usize| card.tabs[t].stack.as_ref().map(|s| s.id);
                of(a.0).is_some() && of(a.0) == of(b.0)
            }) {
                let Some(stack) = &card.tabs[run[0].0].stack else { continue };
                let ground = run.iter().fold(run[0].1, |a, b| a.with(b.1));
                let n = s(3);
                let ground = Rect::new(ground.l - n, ground.t - n, ground.r + n, ground.b + n);
                let ink = stack.tint.map_or(th.dim, |t| t.rgb(th.is_dark()));
                c.fill(ground, s(6), s(6), mix(th.hover, ink, 45));
            }
            for (t, chip) in chips {
                let tab = &card.tabs[t];
                if self.chosen.contains(&tab.win) {
                    let n = s(2);
                    let around = Rect::new(chip.l - n, chip.t - n, chip.r + n, chip.b + n);
                    c.fill(around, s(6), s(6), th.accent);
                    c.fill(chip, s(5), s(5), mix(th.hover, th.accent, 60));
                }
                let (on, used) = (self.focus == Focus::Card(i, t), t == card.active);
                if on || used {
                    c.fill(chip, s(5), s(5), if on { th.accent } else { th.line });
                }
                if card.layout.is_some() && card.shows(t) {
                    // Visible in the group, with others.
                    c.fill(Rect::new(chip.l + s(6), chip.t, chip.r - s(6), chip.t + s(2)), 0, 0, th.accent);
                }
                let ink = if on { th.on_accent } else { th.text };
                let wide = chip.w() >= s(72);
                let x = if wide { chip.l + s(7) } else { (chip.l + chip.r) / 2 - s(8) };
                c.icon(
                    self.icon_of(tab.win, reg),
                    v.direction.place(chip, Rect { l: x, r: x + s(16), ..chip }).l,
                    chip.t + s(6),
                    s(16),
                );
                if wide {
                    let room = v.chip_name(chip, tab.pinned);
                    let face = if tab.name.is_empty() { Face::Text } else { Face::Strong };
                    c.text(&bidi::name(tab.called()), room, face, Align::Start, ink);
                }
                if tab.pinned {
                    let l = if wide { chip.r - s(20) } else { x + s(9) };
                    let at = Rect::new(l, chip.b - s(17), l + s(14), chip.b - s(3));
                    c.text("\u{e840}", v.direction.place(chip, at), Face::Symbol, Align::Center, ink);
                }
                if let Some(t) = tab.tint {
                    let line = Rect::new(chip.l + s(6), chip.b - s(2), chip.r - s(6), chip.b);
                    c.fill(line, 0, 0, t.rgb(th.is_dark()));
                }
                if self.drop == Some(Onto::Slot(i, t)) {
                    // On the side where the tab will slip in.
                    let after =
                        self.held().and_then(|w| card.tabs.iter().position(|x| x.win == w)).is_some_and(|k| k < t);
                    let x = if after { chip.r } else { chip.l - s(4) };
                    c.fill(
                        v.direction.place(chip, Rect::new(x, chip.t - s(3), x + s(4), chip.b + s(3))),
                        s(2),
                        s(2),
                        th.accent,
                    );
                }
            }
        }
    }

    /// First line of a card: the group and its count, or the window and its application.
    #[expect(clippy::too_many_arguments, reason = "drawing context shared by the parts of a card")]
    fn draw_title(&self, c: &mut Canvas, v: &View, th: Theme, reg: &Registry, card: &CardOf, front: &Tile, r: Rect) {
        let s = |x| scale(x, v.dpi);
        let line = v.title_line(r);
        let (name, side) = if card.gid.is_some() {
            let l = line.l;
            if let Some(sign) = &card.sign {
                let ink = card.tint.map_or(th.text, |t| t.rgb(th.is_dark()));
                sign.draw(c, reg, v.direction.place(line, Rect { r: l + s(16), ..line }), s(16), ink);
            }
            (card.name.as_str(), counted(card))
        } else {
            c.icon(
                self.icon_of(front.win, reg),
                v.direction.place(line, Rect { r: line.l + s(16), ..line }).l,
                line.t + s(6),
                s(16),
            );
            (front.called(), bidi::name(&front.app).into_owned())
        };
        if let Some(t) = card.tint {
            // The whole width: a Space with many groups is read at a glance.
            c.fill(Rect::new(r.l + s(14), r.t + s(3), r.r - s(14), r.t + s(6)), 0, 0, t.rgb(th.is_dark()));
        }
        let w = c.measure(&side, Face::Text).min(line.w() / 3);
        c.text(
            &bidi::name(name),
            v.title_name(r, card.gid.is_none() || card.sign.is_some(), w),
            Face::Strong,
            Align::Start,
            th.text,
        );
        c.text(&side, v.direction.place(line, Rect { l: line.r - w, ..line }), Face::Text, Align::Start, th.dim);
    }

    /// Seen when there is no live image, and covered by it otherwise.
    fn draw_stand_in(&self, c: &mut Canvas, v: &View, th: Theme, reg: &Registry, of: &Tile, stage: Rect) {
        let s = |x| scale(x, v.dpi);
        let (x, y) = ((stage.l + stage.r) / 2, (stage.t + stage.b) / 2);
        c.icon(self.icon_of(of.win, reg), x - s(16), y - s(16), s(32));
        if !card::may_show(of.win) && stage.h() > s(110) {
            let line = Rect::new(stage.l, y + s(22), stage.r, y + s(44));
            c.text(tr!("mission-control.hides-content"), line, Face::Text, Align::ReadingCenter, th.dim);
        }
    }

    fn draw_hits(&self, c: &mut Canvas, v: &View, th: Theme, reg: &Registry, wanted: &mut Vec<(Win, Rect)>) {
        let s = |x| scale(x, v.dpi);
        let n = self.hits.len();
        let head = match n {
            0 => tr!("common.nothing-found").to_owned(),
            n => ui_trn!("mission-control.results", n),
        };
        c.text(&head, v.head, Face::Title, Align::Start, th.text);
        if n == 0 {
            let line = Rect { b: v.main.t + s(30), ..v.main };
            c.text(tr!("mission-control.search.advice"), line, Face::Text, Align::Start, th.dim);
        }
        for (i, r) in v.hits(self) {
            let on = self.focus == Focus::Hit(i);
            if on {
                framed(c, Rect { b: r.b - s(4), ..r }, s(8), th.accent, th.tab, s(2));
            }
            let line = |t, b| v.direction.place(r, Rect::new(r.l + s(52), r.t + s(t), r.r - s(12), r.t + s(b)));
            let (name, sub) = match self.hits[i] {
                Hit::Space(k) => {
                    let mark = Rect::new(r.l + s(12), r.t + s(8), r.l + s(44), r.t + s(40));
                    c.text("\u{e7c4}", v.direction.place(r, mark), Face::Symbol, Align::Center, th.text);
                    (
                        bidi::name(&self.spaces[k].name).into_owned(),
                        tr!("mission-control.result.space", content = self.spaces[k].count()),
                    )
                }
                h @ Hit::Tab(k, card, _) => {
                    let Some(t) = self.tile(h) else { continue };
                    c.icon(
                        self.icon_of(t.win, reg),
                        v.direction.place(r, Rect { l: r.l + s(16), r: r.l + s(16) + s(24), ..r }).l,
                        r.t + s(12),
                        s(24),
                    );
                    let card = &self.spaces[k].cards[card];
                    let mut group =
                        if card.gid.is_some() { format!("{} \u{b7} ", bidi::name(&card.name)) } else { String::new() };
                    if let Some(s) = &t.stack {
                        group = format!("{group}{} \u{b7} ", s.name);
                    }
                    (
                        format!("{} \u{2014} {}", bidi::name(&t.app), bidi::name(t.called())),
                        format!("{group}{}", bidi::name(&self.spaces[k].name)),
                    )
                }
            };
            c.text(&name, line(5, 25), Face::Strong, Align::Start, th.text);
            c.text(&sub, line(24, 44), Face::Text, Align::Start, th.dim);
        }
        // The chosen window, large, beside the list.
        if let Focus::Hit(i) = self.focus
            && let Some(t) = self.hits.get(i).and_then(|&h| self.tile(h))
        {
            let stage = v.preview();
            self.draw_stand_in(c, v, th, reg, t, stage);
            wanted.push((t.win, stage));
        }
    }
}

/// "3 tabs", or "3 tabs, 2 visible".
pub(super) fn counted(card: &CardOf) -> String {
    match card.visible().len() {
        1 => ui_trn!("count.tabs", card.tabs.len()),
        n => ui_tr!("mission-control.tabs-visible", count = card.tabs.len(), visible = n),
    }
}

/// Rounded rectangle with a border of `width` pixels.
pub(super) fn framed(c: &mut Canvas, r: Rect, radius: i32, edge: u32, inside: u32, width: i32) {
    c.fill(r, radius, radius, edge);
    let r = Rect::new(r.l + width, r.t + width, r.r - width, r.b - width);
    let radius = (radius - width).max(0);
    c.fill(r, radius, radius, inside);
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    #[test]
    fn cards_tabs_and_space_actions_keep_their_indices_when_mirrored() {
        for dpi in [96, 120, 144, 192] {
            let layout = |dir| View::layout((1919, 1080, dpi), (24, 17), (39, 1), false, dir);
            let (a, b) = (layout(Ltr), layout(Rtl));
            let flip = |r| Rtl.place(a.main, r);
            assert_eq!(b.tiles, a.tiles.iter().map(|r| r.map(flip)).collect::<Vec<_>>());
            assert!(b.tiles[17].is_some());
            assert_eq!(
                (b.new, b.save, b.workspaces, b.head),
                (flip(a.new), flip(a.save), flip(a.workspaces), flip(a.head))
            );
            for i in 0..39 {
                assert_eq!(b.card(i, 1), a.card(i, 1).map(flip));
            }
            let r = a.card(a.grid.cols, 1).unwrap();
            let tabs = b.tab_strip(flip(r), 45, 32);
            assert!(tabs.iter().any(|t| t.0 == 32));
            assert_eq!(tabs, a.tab_strip(r, 45, 32).into_iter().map(|(i, r)| (i, flip(r))).collect::<Vec<_>>());
            assert!(tabs.windows(2).all(|p| p[1].1.r < p[0].1.l));
        }
    }

    #[test]
    fn inline_names_cover_the_label_without_hiding_counts_or_icons() {
        for dpi in [96, 120, 144, 192] {
            let s = |n| scale(n, dpi);
            let layout = |dir| View::layout((1919, 1080, dpi), (3, 1), (4, 1), false, dir);
            let (a, b) = (layout(Ltr), layout(Rtl));
            let card = Rect::new(-1200, 40, -1200 + s(740), 40 + s(300));
            let name = a.title_name(card, true, s(60));
            assert!(name.w() > s(180));
            assert_eq!(name.l, card.l + s(14) + s(24));
            assert_eq!(name.r, card.r - s(14) - s(60) - s(10));
            assert_eq!(b.title_name(card, true, s(60)), Rtl.place(card, name));
            let tile = a.tiles[1].unwrap();
            assert!(a.space_name(tile).t > a.picture(tile).b);
            assert!(a.space_name(tile).b < tile.b);
            for chip in [Rect::new(0, 0, s(34), s(28)), Rect::new(0, 0, s(145), s(28))] {
                assert!(chip.covers(a.chip_name(chip, true)));
                assert_eq!(b.chip_name(chip, true), Rtl.place(chip, a.chip_name(chip, true)));
            }
        }
    }

    #[test]
    fn selected_search_result_stays_visible_opposite_the_preview() {
        for dir in [Ltr, Rtl] {
            let v = View::layout((1439, 900, 120), (3, 1), (0, 0), true, dir);
            let hits = v.results(88, 64);
            let &(i, r) = hits.last().unwrap();
            assert_eq!(i, 64);
            assert!(v.main.covers(r));
            let preview = v.preview();
            assert!(if dir == Rtl { preview.r < r.l } else { r.r < preview.l });
        }
    }
}
