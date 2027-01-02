//! Tab bar: layout, drawing, clicks and previews. Drag and drop is in [`drag`](super::drag), bars that hide in
//! [`hiding`](super::hiding).

use super::*;
use crate::model::bar::{Contents, LINE, reveal};
use crate::model::look::Tint;
use crate::model::selection::Pick;
use crate::model::settings::CloseButton;
use crate::model::stack::Stack;
use crate::model::tabs::Piece;
use crate::model::text;
use crate::platform::gfx::mix;
use std::ops::Range;
use windows_sys::Win32::System::SystemServices::{MK_CONTROL, MK_SHIFT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowTextW;

/// Around the text of the head of a stack: its arrow, and some air.
const HEAD_AROUND: i32 = 36;
/// Time the pointer rests on a tab before its preview appears.
const PREVIEW_MS: u32 = 450;

/// What the bar shows of a window.
#[derive(Debug, PartialEq)]
struct TabFace {
    win: Win,
    look: Option<registry::Shown>,
    tint: Option<Tint>,
    chosen: bool,
    /// On the screen beside the active one.
    seen: bool,
}

/// Everything the drawing of the bar depends on. Same as before: nothing to redraw.
#[derive(Debug, PartialEq)]
pub(super) struct Drawn {
    direction: text::Direction,
    size: (i32, i32, u32),
    theme: Theme,
    stance: Stance,
    out: bool,
    close: CloseButton,
    group_close: bool,
    square: bool,
    name: String,
    editing_width: Option<i32>,
    editing_stack: Option<u32>,
    look: Look,
    /// Its picture, as it can be shown now.
    sign: Option<Sign>,
    first: usize,
    mark: Option<(usize, Option<usize>)>,
    /// Tabs being carried away.
    lifted: bool,
    motion: Option<Vec<(usize, Rect)>>,
    hover: Option<Hit>,
    active: usize,
    pinned: usize,
    tabs: Vec<TabFace>,
    /// The stacks, and the places of their tabs.
    stacks: Vec<(Stack, Range<usize>)>,
}

/// Text of the head of a stack: its name, and how many tabs it has if they are not all shown, or if it has no name.
fn head_text(s: &Stack, count: usize) -> String {
    let name = bidi::name(&s.name);
    match (s.name.is_empty(), s.folded) {
        (true, _) => count.to_string(),
        (_, true) => format!("{name} ({})", count),
        _ => name.into_owned(),
    }
}

/// Shape of the head of a stack, and the part of it that shows its name.
pub(super) fn head_shape(r: Rect, cell: Rect, dpi: u32) -> (Rect, Rect) {
    let s = |x| scale(x, dpi);
    let (mid, half) = ((cell.t + cell.b) / 2, s(11).min(cell.h() / 2));
    let pill = Rect::new(r.l + s(4), mid - half, r.r - s(4), mid + half);
    let name = Rect { l: pill.l + s(20), r: pill.r - s(6), ..pill };
    (pill, text::Direction::current().place(pill, name))
}

/// Its color at rest, from the one of the stack.
pub(super) fn head_back(th: Theme, ink: u32, hover: bool) -> u32 {
    mix(th.bar, ink, if hover { 110 } else { 60 })
}

pub(super) fn bar_cell(r: Rect, stance: Stance, dpi: u32) -> Rect {
    let s = |x| scale(x, dpi);
    // In a compact bar, the space around the tabs shrinks first.
    let gap = s(if stance.size == BarSize::Compact { 2 } else { 5 });
    let (four, one) = (s(4), s(1));
    match stance.side {
        Side::Top => Rect { t: r.t + gap, ..r },
        Side::Bottom => Rect { b: r.b - gap, ..r },
        Side::Left => Rect::new(r.l + four, r.t + one, r.r, r.b - one),
        Side::Right => Rect::new(r.l, r.t + one, r.r - four, r.b - one),
    }
}

pub(super) fn group_label(cell: Rect, picture: bool, dpi: u32, dir: text::Direction) -> Rect {
    dir.place(
        cell,
        Rect {
            l: cell.l + scale(10, dpi) + if picture { scale(20, dpi) } else { 0 },
            r: cell.r - scale(6, dpi),
            ..cell
        },
    )
}

/// Text area, shared by the renderer and the native editor. On icon-only tabs
/// the icon temporarily gives way to the name.
pub(super) fn tab_label(cell: Rect, r: Rect, dpi: u32, dir: text::Direction, mark: bool) -> Rect {
    let s = |n| scale(n, dpi);
    let edge = if dir == text::Direction::Rtl { cell.r } else { r.r };
    let text = Rect::new(cell.l + s(36), cell.t, edge - s(if mark { 28 } else { 8 }), cell.b);
    dir.place(cell, if r.w() < s(56) { Rect { l: cell.l + s(4), r: cell.r - s(4), ..cell } } else { text })
}

fn close_area(r: Rect, dpi: u32, dir: text::Direction) -> Rect {
    dir.place(r, Rect { l: r.r - scale(28, dpi), ..r })
}

#[test]
fn close_hit_keeps_the_exclusive_edge_on_both_sides() {
    use text::Direction::*;
    let tab = Rect::new(13, 0, 173, 42);
    for dpi in [96, 120, 144, 192] {
        let w = scale(28, dpi);
        let left = close_area(tab, dpi, Rtl);
        let right = close_area(tab, dpi, Ltr);
        assert!(left.contains(tab.l, 10) && !left.contains(tab.l + w, 10));
        assert!(right.contains(tab.r - w, 10) && !right.contains(tab.r, 10));
        assert!(!right.contains(tab.l, 10) && !left.contains(tab.r - 1, 10));
    }
}

impl Group {
    pub(super) fn monitor(&self) -> Monitor {
        Monitor::at_rect(self.frame)
    }
    /// True while a thin line stands for the bar.
    pub(super) fn folded(&self) -> bool {
        self.stance.hiding == Hiding::Always && !self.out
    }
    /// Window under which the inactive ones of the group go.
    pub(super) fn floor(&self) -> Win {
        if self.out { self.lowest() } else { self.bar }
    }
    /// Clickable part of the bar, in its own coordinates.
    pub(super) fn strip(&self) -> (Rect, u32) {
        let m = self.monitor();
        let (w, h) = self.canvas.as_ref().map_or((0, 0), |c| (c.w, c.h));
        let all = Rect::new(0, 0, w, h);
        if self.out {
            return (all, m.dpi);
        }
        let n = self.stance.edge(m.dpi).thick;
        let part = match self.stance.side {
            Side::Top => Rect { b: n.min(h), ..all },
            Side::Bottom => Rect { t: (h - n).max(0), ..all },
            Side::Left => Rect { r: n.min(w), ..all },
            Side::Right => Rect { l: (w - n).max(0), ..all },
        };
        (part, m.dpi)
    }
    /// Width taken by the name and the icon, if the group has one of them.
    pub(super) fn name_width(&self) -> Option<i32> {
        let (strip, dpi) = self.strip();
        if let Some(w) = self.editing_width {
            return Some(w);
        }
        let c = self.canvas.as_ref().filter(|_| !self.name.is_empty() || self.look.picture.is_some())?;
        let icon = if self.look.picture.is_some() { scale(20, dpi) } else { 0 };
        Some((c.measure(&bidi::name(&self.name), Face::Strong) + icon + scale(20, dpi)).min(strip.w() / 4))
    }
    pub(super) fn layout(&self) -> BarLayout {
        let (strip, dpi) = self.strip();
        if self.folded() {
            return BarLayout::default();
        }
        Contents {
            count: self.tabs.len(),
            pinned: self.tabs.pinned(),
            active: self.tabs.active_index(),
            first: self.first,
            name: self.name_width(),
            vertical: self.stance.side.vertical(),
            size: self.stance.shown(self.out),
            pieces: &self.pieces(),
            heads: &self.head_widths(dpi),
        }
        .group_layout_for(strip, dpi, self.group_close, text::Direction::current())
    }
    /// What the bar shows after the pinned tabs, if there are stacks.
    pub(super) fn pieces(&self) -> Vec<Piece> {
        self.tabs.pieces(|w| self.split.is_some() && self.shows(w))
    }
    /// Width that the head of each stack asks for.
    pub(super) fn head_widths(&self, dpi: u32) -> Vec<i32> {
        let Some(c) = self.canvas.as_ref() else { return Vec::new() };
        let text = |s: &Stack| match &self.editing_stack {
            Some((id, width)) if *id == s.id => *width,
            _ => c.measure(&head_text(s, self.tabs.members(s.id).len()), Face::Strong) + scale(HEAD_AROUND, dpi),
        };
        self.tabs.stacks().iter().map(text).collect()
    }
    /// The tabs of each stack, and whether it is folded.
    pub(super) fn folds(&self) -> Vec<(Range<usize>, bool)> {
        self.tabs.stacks().iter().map(|s| (self.tabs.range(s.id), s.folded)).collect()
    }
    /// Number of tabs and heads before tab `i`, among those that scroll.
    fn rank(&self, i: usize, fixed: usize) -> usize {
        let pinned = self.tabs.pinned();
        let at = self.pieces().iter().position(|p| *p == Piece::Tab(i)).map_or(i, |p| p + pinned);
        at.saturating_sub(fixed)
    }
    /// True if tab `i`, shown at `r`, has room for a close button beside its icon and a part of its title.
    fn closable(&self, i: usize, r: Rect, dpi: u32) -> bool {
        r.w() > scale(80, dpi) && i >= self.tabs.pinned()
    }
    pub(super) fn hit(&self, x: i32, y: i32, close: CloseButton) -> Option<Hit> {
        let (strip, dpi) = self.strip();
        if !strip.contains(x, y) {
            return None;
        }
        let l = self.layout();
        if let Some(&(key, _)) = l.caption.iter().find(|(_, r)| r.contains(x, y)) {
            return Some(Hit::Caption(key));
        }
        let inside = |r: Option<Rect>| r.is_some_and(|r| r.contains(x, y));
        Some(if let Some((i, r)) = l.tab_at(x, y).and_then(|i| Some((i, l.tab(i)?))) {
            let cross = close != CloseButton::Never
                && self.closable(i, r, dpi)
                && close_area(r, dpi, text::Direction::current()).contains(x, y);
            if cross { Hit::Close(i) } else { Hit::Tab(i) }
        } else if let Some(k) = l.head_at(x, y) {
            Hit::Stack(k)
        } else if inside(l.name) {
            Hit::Name
        } else if inside(l.more) {
            Hit::More
        } else if inside(Some(l.plus)) {
            Hit::Plus
        } else if inside(l.menu) {
            Hit::Menu
        } else {
            Hit::Empty
        })
    }
    /// Place of the bar around the windows, which show at `under`.
    pub(super) fn bar_place(&self, under: Rect) -> Rect {
        let m = self.monitor();
        let edge = self.stance.edge(m.dpi);
        if !self.out {
            return edge.beside(under, scale(TUCK, m.dpi));
        }
        let out = self.stance.out(m.dpi);
        let beside = out.beside(under, 0);
        // Beside the windows if the screen has room there: over them, it would hide their own buttons. A column of icons
        // stays where it is, so that nothing slides under the pointer.
        if self.stance.hiding == Hiding::Always && m.work.covers(beside) {
            beside
        } else {
            out.inside(edge.outer(under))
        }
    }
}

impl App {
    // --- Bar ---------------------------------------------------------------------------------

    /// Shows or hides a bar. Bars exist on all desktops: this one is never shown without its active window.
    pub(super) fn show_bar(&mut self, g: usize, shown: bool) {
        let shown = shown && !self.groups[g].away && !self.groups[g].tabs.active().cloaked();
        if shown && !self.groups[g].bar_shown {
            self.groups[g].drawn = None;
        }
        self.groups[g].bar_shown = shown;
        let bar = self.groups[g].bar;
        if shown {
            self.refresh(g);
        } else {
            self.groups[g].out = false;
            if self.drag.is_none() {
                self.card = None;
            }
        }
        // SAFETY: window of this thread.
        unsafe { ShowWindow(bar.hwnd(), if shown { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        if shown {
            self.refresh(g);
        } else {
            self.sync_dividers(g);
            self.mind_tip();
        }
    }

    /// Puts the bar just behind the active window, and redraws it if its size changed.
    pub(super) fn refresh(&mut self, g: usize) {
        let gr = &self.groups[g];
        if !gr.bar_shown {
            return;
        }
        let active = gr.tabs.active();
        let mut under = gr.frame;
        if self.reg.rigid(active)
            && let Some(v) = active.visible_rect()
        {
            under = v;
        }
        let dpi = gr.monitor().dpi;
        let r = gr.bar_place(under);
        let (bar, out, floor) = (gr.bar, gr.out, gr.lowest());
        let resized = gr.canvas.as_ref().is_none_or(|c| (c.w, c.h, c.dpi) != (r.w(), r.h(), dpi));
        if resized {
            match self.groups[g].canvas.as_mut().filter(|c| c.dpi == dpi) {
                Some(c) => c.resize(r.w(), r.h()),
                None => self.groups[g].canvas = Some(Canvas::new(r.w(), r.h(), dpi)),
            }
        }
        // Resized, the bar takes its new place with its new image, then only its rank may change.
        self.draw(g, resized.then_some((r.l, r.t)));
        // Carried with the windows of a split group, it already has its place.
        if resized || !self.is_led(g) {
            bar.place_own(r, if out { ZOrder::Front } else { ZOrder::Below(floor) });
        }
        self.sync_dividers(g);
        self.follow_tip(g);
    }

    /// Keeps the neighbouring tab just under the active one: if the active application goes away, Windows
    /// picks that tab by itself, and nobody has to ask for the foreground.
    pub(super) fn stack_heir(&self, g: usize) {
        let gr = &self.groups[g];
        if gr.split.is_some() {
            // Another visible tab is already just under the active one.
            return;
        }
        if let Some(w) = gr.tabs.heir().filter(|w| gr.bar_shown && !w.minimized()) {
            w.stack_below(gr.floor());
        }
    }

    pub(super) fn render(&mut self, g: usize) {
        self.draw(g, None);
    }

    /// Color of a tab: its own, or that of its application.
    pub(super) fn tint_of(&self, w: Win) -> Option<Tint> {
        let m = self.reg.get(w)?;
        m.tint.or_else(|| self.settings.app_tint(&m.exe))
    }

    /// Draws the bar if it looks different from last time, and places it at `at` in the same step.
    pub(super) fn bar_theme(&self, g: usize) -> Theme {
        self.theme.for_bar(self.settings.bar_theme(&self.groups[g].look))
    }

    fn draw(&mut self, g: usize, at: Option<(i32, i32)>) {
        // Nobody sees it: `show_bar` draws it again. Some applications change their title many times a second.
        if !self.groups[g].bar_shown {
            return;
        }
        let th = self.bar_theme(g);
        let lifted = matches!(self.drag, Some(Drag::Tab { win, out: true, .. })
            if self.groups[g].tabs.position(win).is_some());
        let tabs: Vec<TabFace> = self.groups[g]
            .tabs
            .items()
            .iter()
            .map(|&win| TabFace {
                win,
                look: self.reg.get(win).map(Member::shown),
                tint: self.tint_of(win),
                chosen: self.selected.contains(win),
                seen: self.groups[g].split.is_some() && self.groups[g].shows(win),
            })
            .collect();
        let sign = self.sign_of(g);
        let gr = &mut self.groups[g];
        let (strip, dpi) = gr.strip();
        let active = gr.tabs.active_index();
        let Some(size) = gr.canvas.as_ref().map(|c| (c.w, c.h, dpi)) else { return };
        let mut layout = gr.layout();
        // The active tab is brought into view when it changes, not when the user scrolls away from it.
        if !gr.folded()
            && active >= layout.fixed
            && gr.drawn.as_ref().is_none_or(|d| (d.active, d.tabs.len(), d.size) != (active, tabs.len(), size))
        {
            gr.first = reveal(gr.first, layout.scrolled(), gr.rank(active, layout.fixed));
            layout = gr.layout();
            // The heads are not as wide as the tabs: a little further may be needed.
            while layout.tab(active).is_none() && layout.first == gr.first && gr.first < gr.rank(active, layout.fixed) {
                gr.first += 1;
                layout = gr.layout();
            }
        }
        if !gr.folded() {
            gr.first = layout.first;
        }
        let face = Drawn {
            direction: text::Direction::current(),
            size,
            theme: th,
            stance: gr.stance,
            out: gr.out,
            close: self.settings.close_button,
            group_close: gr.group_close,
            square: gr.maximized.is_some(),
            name: gr.name.clone(),
            editing_width: gr.editing_width,
            editing_stack: gr.editing_stack.map(|s| s.0),
            look: gr.look.clone(),
            sign,
            first: gr.first,
            mark: gr.mark,
            lifted,
            motion: self.slide.as_ref().and_then(|s| s.frame(gr.id, &layout, gr.tabs.items())),
            hover: gr.hover,
            active,
            pinned: gr.tabs.pinned(),
            tabs,
            stacks: gr.tabs.stacks().iter().map(|s| (s.clone(), gr.tabs.range(s.id))).collect(),
        };
        if at.is_none() && gr.drawn.as_ref() == Some(&face) {
            return;
        }
        self.stats.renders += 1;
        let icons: Vec<Option<&icon::Icon>> =
            face.tabs.iter().map(|t| self.reg.get(t.win).and_then(|m| m.icon.as_ref())).collect();
        let Some(c) = gr.canvas.as_mut() else { return };
        let mut pen = Pen { c, th, dpi, strip, face: &face, reg: &self.reg };
        if gr.stance.hiding == Hiding::Always && !gr.out {
            pen.line();
        } else {
            pen.bar(&layout, &icons);
        }
        pen.present(gr.bar, at);
        gr.drawn = Some(face);
        self.speak(g);
    }

    /// Gives the bar a text that screen readers find: they cannot read a drawing.
    fn speak(&mut self, g: usize) {
        let gr = &self.groups[g];
        let active = gr.tabs.active();
        let title = self.reg.get(active).map_or("", Member::called);
        let (i, n) = (gr.tabs.active_index() + 1, gr.tabs.len());
        let chosen = gr.tabs.items().iter().filter(|w| self.selected.contains(**w)).count();
        let mut parts = vec![ui_tr!("tabs.spoken", group = self.label(g), place = i, count = n)];
        parts.extend(gr.tabs.is_pinned(active).then(|| tr!("tabs.spoken.pinned").to_owned()));
        if let Some(s) = gr.tabs.stack_of(active) {
            let name = self.stack_label(g, s);
            parts.push(if s.folded {
                ui_tr!("stacks.spoken.folded", stack = name)
            } else {
                ui_tr!("stacks.spoken", stack = name)
            });
        }
        parts.extend((chosen > 0).then(|| ui_trn!("tabs.spoken.chosen", chosen)));
        parts.extend(self.spoken_split(g));
        parts.push(bidi::name(title).into_owned());
        let text = text::list(&parts);
        if gr.spoken != text {
            // SAFETY: zero-terminated text, window of this thread.
            unsafe { SetWindowTextW(gr.bar.hwnd(), wide(&text).as_ptr()) };
            self.groups[g].spoken = text;
        }
    }

    // --- Mouse -------------------------------------------------------------------------------

    /// `held`: keys and buttons held, as Windows gives them with the message.
    pub(super) fn on_bar(
        &mut self,
        m: u32,
        bar: Win,
        (x, y): (i32, i32),
        (cx, cy): (i32, i32),
        held: u32,
    ) -> Option<Menu> {
        if self.snap.as_ref().is_some_and(|p| p.win == bar) {
            self.on_snap(m, x, y);
            return None;
        }
        if self.tip.as_ref().is_some_and(|t| t.win == bar) {
            return self.on_tip(m, x, y);
        }
        if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN | WM_MOUSELEAVE) {
            self.caption_press = None;
            if m != WM_MOUSELEAVE {
                self.snap = None;
                self.native_snap = None;
            }
        }
        let g = self.groups.iter().position(|g| g.bar == bar)?;
        if self.pointer_on_bar(g, m) {
            return None;
        }
        let hit = self.groups[g].hit(x, y, self.settings.close_button);
        let gid = self.groups[g].id;
        if matches!(m, WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONUP) {
            self.pressed = None;
            self.card = None;
            if self.tour.is_none() {
                self.tip = None;
            }
            // Otherwise a preview still expected would cover the menu that opens.
            // SAFETY: timer of our control window; without effect if it is not running.
            unsafe { KillTimer(self.control.hwnd(), Shared::Preview as usize) };
            self.end_rename(true);
        }
        let pick = Pick::of(held & MK_CONTROL != 0, held & MK_SHIFT != 0);
        if m == WM_LBUTTONDOWN && (pick.is_some() || !matches!(hit, Some(Hit::Tab(_) | Hit::Name))) {
            self.named = None;
        }
        if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN) {
            let previous = self.empty_press.take();
            if m == WM_LBUTTONDOWN && hit == Some(Hit::Empty) && pick.is_none() {
                use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXDOUBLECLK, SM_CYDOUBLECLK};
                // SAFETY: read-only system input settings.
                let (delay, dx, dy) = unsafe {
                    (GetDoubleClickTime(), GetSystemMetrics(SM_CXDOUBLECLK), GetSystemMetrics(SM_CYDOUBLECLK))
                };
                if previous.is_some_and(|(b, t, (px, py))| {
                    b == bar
                        && t.elapsed() < Duration::from_millis(delay.into())
                        && (px - cx).abs() <= dx / 2
                        && (py - cy).abs() <= dy / 2
                }) {
                    let ctx = self.context_of(self.groups[g].tabs.active());
                    let ran = self.run(&Id::MaximizeGroup.into(), &ctx, Source::Menu);
                    return self.after(ran);
                }
                self.empty_press = Some((bar, Instant::now(), (cx, cy)));
            }
        }
        if m == WM_LBUTTONUP
            && let Some((id, key)) = self.caption_press.take()
        {
            if id != gid || hit != Some(Hit::Caption(key)) {
                return None;
            }
            let gr = &self.groups[g];
            let command = match key {
                Caption::Close => {
                    let wins = gr.tabs.items().to_vec();
                    if wins.len() > 1 {
                        self.to_close = wins;
                        return Some(Menu::Confirm);
                    }
                    return self.close_all(wins);
                }
                Caption::Minimize => Id::MinimizeGroup,
                Caption::Maximize => Id::MaximizeGroup,
            };
            let ctx = self.context_of(gr.tabs.active());
            let ran = self.run(&command.into(), &ctx, Source::Menu);
            return self.after(ran);
        }
        let tab = |i: usize| self.groups[g].tabs.items()[i];
        match (m, hit) {
            (WM_MOUSEMOVE | WM_MOUSELEAVE, _) => {
                bar.allow_activation(m == WM_MOUSEMOVE && shell_panel_in_front());
                self.hover(g, if m == WM_MOUSELEAVE { None } else { hit });
            }
            (WM_LBUTTONDOWN, Some(Hit::Caption(key))) => self.caption_press = Some((gid, key)),
            (WM_LBUTTONDOWN, Some(Hit::Tab(i) | Hit::Close(i))) if pick.is_some() => {
                let w = tab(i);
                pick.into_iter().for_each(|p| self.choose(w, p));
            }
            // As everywhere in Windows, the close button acts on release, and only if the press
            // started on it: a tab that slides under the pointer must not be closed.
            (WM_LBUTTONDOWN, Some(Hit::Close(i))) => self.pressed = Some(tab(i)),
            (WM_LBUTTONUP, Some(Hit::Close(i))) => {
                let w = tab(i);
                if self.pressed.take() == Some(w) && self.close_window(w, Asked::Cross) {
                    self.closing = Some(w);
                }
            }
            (WM_LBUTTONDOWN, Some(Hit::Plus)) => self.open_picker(Some(gid), &[]),
            (WM_RBUTTONUP, Some(Hit::Plus)) => return Some(Menu::Plus(gid)),
            (WM_LBUTTONDOWN | WM_RBUTTONUP, Some(Hit::Menu)) => return Some(Menu::Group(gid)),
            (WM_LBUTTONDOWN, Some(Hit::More)) => return Some(Menu::Tabs(gid)),
            (WM_LBUTTONDOWN, Some(Hit::Tab(i))) => {
                let win = tab(i);
                // Twice on a tab in use. If another window came to the front in between, the user is coming back to this one.
                let again = self.pressed_twice(win) && win::foreground() == win;
                // Pressed again, one of the chosen tabs may be about to take the others along.
                if !self.selected.contains(win) {
                    self.unselect();
                }
                self.parted = self.groups[g].split.clone();
                self.select(g, win);
                self.order = Some(self.groups[g].tabs.clone());
                self.start_drag(Drag::Tab { gid, win, stack: None, x: cx, y: cy, moving: false, out: false, again });
            }
            // Folded or unfolded on release, if it was not dragged.
            (WM_LBUTTONDOWN, Some(Hit::Stack(k))) => {
                let tabs = &self.groups[g].tabs;
                let (active, Some(id)) = (tabs.active(), tabs.stacks().get(k).map(|s| s.id)) else { return None };
                let win = tabs.members(id).iter().copied().find(|w| *w == active).unwrap_or(tabs.members(id)[0]);
                self.unselect();
                self.parted = self.groups[g].split.clone();
                if self.front_group() != Some(g) {
                    self.select(g, active);
                }
                self.order = Some(self.groups[g].tabs.clone());
                let stack = Some(id);
                self.start_drag(Drag::Tab { gid, win, stack, x: cx, y: cy, moving: false, out: false, again: false });
            }
            (WM_RBUTTONUP, Some(Hit::Stack(k))) => {
                self.unselect();
                let id = self.groups[g].tabs.stacks().get(k)?.id;
                return Some(Menu::Stack(gid, id));
            }
            (WM_LBUTTONDOWN, Some(h)) => {
                self.unselect();
                if h == Hit::Name && self.pressed_twice(bar) {
                    self.rename(g);
                    return None;
                }
                let active = self.groups[g].tabs.active();
                self.select(g, active);
                self.start_drag(Drag::Group {
                    gid,
                    x: cx,
                    y: cy,
                    from: self.groups[g].frame,
                    home: Home::of(&self.groups[g]),
                });
            }
            (WM_MBUTTONDOWN, Some(Hit::Tab(i) | Hit::Close(i))) => self.pressed = Some(tab(i)),
            (WM_MBUTTONUP, Some(Hit::Tab(i) | Hit::Close(i))) => {
                let w = tab(i);
                // Too easy to press by mistake for a tab the user wants to keep.
                if self.pressed.take() == Some(w) && !self.groups[g].tabs.is_pinned(w) {
                    self.close_window(w, Asked::MiddleClick);
                }
            }
            (WM_RBUTTONUP, Some(Hit::Tab(i) | Hit::Close(i))) => {
                let w = tab(i);
                if !self.selected.contains(w) {
                    self.unselect();
                }
                return Some(Menu::Tab(gid, w));
            }
            (WM_RBUTTONUP, _) => return Some(Menu::Tab(gid, self.groups[g].tabs.active())),
            _ => {}
        }
        None
    }

    /// True if `what`, a tab or the name of a bar, was already pressed a moment ago.
    pub(super) fn pressed_twice(&mut self, what: Win) -> bool {
        // SAFETY: call without argument.
        let quick = Duration::from_millis(unsafe { GetDoubleClickTime() }.into());
        let again = self.named.take().is_some_and(|(b, t)| b == what && t.elapsed() < quick);
        if !again {
            self.named = Some((what, Instant::now()));
        }
        again
    }

    fn hover(&mut self, g: usize, hover: Option<Hit>) {
        let gr = &mut self.groups[g];
        let before = mem::replace(&mut gr.hover, hover);
        if before == hover {
            return;
        }
        if before.is_none() {
            let bar = gr.bar;
            track_leave(bar);
        }
        self.render(g);
        if hover == Some(Hit::Caption(Caption::Maximize)) {
            let native = self.settings.use_native_snap(win::shift_held());
            self.arm_shared(Shared::Snap, if native { 100 } else { 450 });
        }
        match self.previewed(g) {
            // From one tab to the next, the preview follows at once.
            Some(_) if self.card.is_some() => self.preview(),
            Some(_) => self.arm_shared(Shared::Preview, PREVIEW_MS),
            None => self.card = None,
        }
    }

    /// Inactive tab under the pointer: the active one is already on screen.
    fn previewed(&self, g: usize) -> Option<(usize, Win)> {
        let gr = &self.groups[g];
        let Some(Hit::Tab(i) | Hit::Close(i)) = gr.hover else { return None };
        let w = *gr.tabs.items().get(i)?;
        (self.settings.previews && self.drag.is_none() && !gr.shows(w)).then_some((i, w))
    }

    /// The pointer has rested on a tab: shows its window in a card beside the bar.
    pub(super) fn preview(&mut self) {
        let Some((g, i, w)) = (0..self.groups.len()).find_map(|g| self.previewed(g).map(|(i, w)| (g, i, w))) else {
            return;
        };
        if self.card.as_ref().is_some_and(|c| c.about() == w) {
            return;
        }
        let gr = &self.groups[g];
        let (strip, dpi) = gr.strip();
        let (Some(bar), Some(r), Some(m)) = (gr.bar.rect(), gr.layout().tab(i), self.reg.get(w)) else { return };
        // The own title of a window named by the user is never lost.
        let note = bidi::name(if m.name.is_empty() { "" } else { &m.title });
        let card = Card::new(w, (m.icon.as_ref(), m.called()), &note, dpi, self.theme, Picture::Live);
        let (strip, r, (cw, ch)) = (strip.offset(bar.l, bar.t), r.offset(bar.l, bar.t), card.size());
        let gap = scale(6, dpi);
        let (x, y) = match gr.stance.side {
            Side::Top => (r.l, strip.b + gap),
            Side::Bottom => (r.l, strip.t - gap - ch),
            Side::Left => (strip.r + gap, r.t),
            Side::Right => (strip.l - gap - cw, r.t),
        };
        card.place(x, y);
        self.card = Some(card);
    }

    /// Mouse wheel over a bar too short for its tabs.
    pub(super) fn scroll(&mut self, bar: Win, up: i32) {
        let Some(g) = self.groups.iter().position(|g| g.bar == bar) else { return };
        let gr = &mut self.groups[g];
        if gr.folded() {
            return;
        }
        let last = gr.layout().rest;
        gr.first = if up > 0 { gr.first.saturating_sub(1) } else { (gr.first + 1).min(last) };
        self.card = None;
        self.render(g);
    }

    /// Group in use, for the keyboard: never one that is not on screen.
    pub(super) fn front_group(&self) -> Option<usize> {
        let front = root_owner(win::foreground());
        self.group_of(front).filter(|_| !front.cloaked())
    }
}

/// Asks Windows to say when the pointer leaves a bar.
pub(super) fn track_leave(bar: Win) {
    let size = mem::size_of::<TRACKMOUSEEVENT>() as u32;
    let mut t = TRACKMOUSEEVENT { cbSize: size, dwFlags: TME_LEAVE, hwndTrack: bar.hwnd(), dwHoverTime: 0 };
    // SAFETY: complete structure, window of this thread.
    unsafe { TrackMouseEvent(&mut t) };
}

/// Draws one bar.
struct Pen<'a> {
    c: &'a mut Canvas,
    th: Theme,
    dpi: u32,
    strip: Rect,
    face: &'a Drawn,
    reg: &'a Registry,
}

impl Pen<'_> {
    fn s(&self, v: i32) -> i32 {
        scale(v, self.dpi)
    }
    fn whole(&self) -> Rect {
        Rect::new(0, 0, self.c.w, self.c.h)
    }
    /// A color chosen by the user, as it is seen best on this theme.
    fn ink(&self, t: Tint) -> u32 {
        t.rgb(self.th.is_dark())
    }

    /// Hidden bar.
    fn line(&mut self) {
        let color = self.face.look.tint.map_or(self.th.dim, |t| self.ink(t));
        self.c.fill(self.whole(), 0, 0, self.th.bar);
        // The part that feels the pointer.
        let all = Edge { side: self.face.stance.side, thick: self.s(LINE) }.inside(self.strip);
        let two = self.s(2);
        let inner = if self.face.stance.side.vertical() {
            Rect::new(all.l + two, all.t, all.r - two, all.b)
        } else {
            Rect::new(all.l, all.t + two, all.r, all.b - two)
        };
        self.c.fill(inner, 0, 0, color);
    }

    /// Part of `r` left once the air along the outer side of the bar is taken away.
    fn cell(&self, r: Rect) -> Rect {
        bar_cell(r, self.face.stance, self.dpi)
    }

    fn bar(&mut self, layout: &BarLayout, icons: &[Option<&icon::Icon>]) {
        let (th, face) = (self.th, self.face);
        self.c.bar_background(self.whole(), layout.vertical, th);
        if let Some(t) = face.look.tint {
            // The whole outer side: the group is seen from far, whatever its name.
            let edge = Edge { side: face.stance.side, thick: self.s(2) };
            let ink = self.ink(t);
            self.c.fill(edge.inside(self.strip), 0, 0, ink);
        }
        if let Some(r) = layout.name {
            self.name(r);
        }
        let spans =
            || face.stacks.iter().enumerate().filter_map(|(k, (s, range))| Some((k, s, layout.span(k, range)?)));
        // The stack where a drop would put something lights up, under its tabs.
        for (_, s, r) in spans().filter(|x| face.mark.is_some_and(|m| m.1 == Some(x.0))) {
            let (two, six) = (self.s(2), self.s(6));
            let back = mix(self.th.bar, self.stack_ink(s), 70);
            self.c.fill(Rect { l: r.l + two, r: r.r - two, ..self.cell(r) }, six, six, back);
        }
        for &(k, r) in &layout.heads {
            self.head(k, r);
        }
        for &(i, r) in face.motion.as_deref().unwrap_or(&layout.tabs) {
            self.tab(i, r, icons.get(i).copied().flatten());
        }
        for (_, s, r) in spans() {
            self.ribbon(s, r);
        }
        if layout.fixed > 0 && layout.fixed < face.tabs.len() {
            // End of the pinned tabs.
            let at = layout.tab(layout.fixed - 1).unwrap_or_default();
            let r = if layout.vertical {
                Rect::new(at.l + self.s(8), at.b - 1, at.r - self.s(8), at.b + 1)
            } else {
                let cell = self.cell(at);
                face.direction.place(at, Rect::new(at.r - 1, cell.t + self.s(4), at.r + 1, cell.b - self.s(4)))
            };
            self.c.fill(r, 0, 0, th.dim);
        }
        let buttons = [
            (layout.more, Hit::More, "\u{e70d}"),
            (Some(layout.plus), Hit::Plus, "\u{e710}"),
            (layout.menu, Hit::Menu, "\u{e712}"),
        ];
        for (r, hit, glyph) in buttons {
            let Some(r) = r.map(|r| self.button(r)) else { continue };
            if face.hover == Some(hit) {
                let five = self.s(5);
                self.c.fill(r, five, five, th.hover);
            }
            self.c.text(glyph, r, Face::Symbol, Align::Center, th.dim);
        }
        for &(key, r) in &layout.caption {
            let hot = face.hover == Some(Hit::Caption(key));
            let close = key == Caption::Close && hot;
            if hot {
                self.c.fill(r, 0, 0, if close { 0xc42b1c } else { th.hover });
            }
            let glyph = match key {
                Caption::Close => "\u{e8bb}",
                Caption::Maximize if face.square => "\u{e923}",
                Caption::Maximize => "\u{e922}",
                Caption::Minimize => "\u{e921}",
            };
            self.c.text(glyph, r, Face::Symbol, Align::Center, if close { 0xffffff } else { th.text });
        }
        if face.look.on_top {
            let (p, n) = (layout.menu.unwrap_or(layout.plus), self.s(24));
            let r = if layout.vertical {
                Rect { l: self.strip.l, r: self.strip.r, t: p.b, b: p.b + n }
            } else {
                face.direction.place(p, Rect { l: p.r, r: p.r + n, ..p })
            };
            let r = self.button(r);
            self.c.text("\u{e74a}", r, Face::Symbol, Align::Center, th.dim);
        }
        if let Some((i, _)) = face.mark {
            let (at, two, strip) = (layout.gap(i), self.s(2), self.strip);
            let r = if layout.vertical {
                let y = at.clamp(strip.t + two, strip.b - two);
                Rect::new(strip.l + self.s(4), y - two, strip.r - self.s(4), y + two)
            } else {
                let (x, cell) = (at.clamp(strip.l + two, strip.r - two), self.cell(strip));
                Rect::new(x - two, cell.t, x + two, cell.b - two)
            };
            self.c.fill(r, two, two, th.group_mark(face.look.tint, None, th.bar, th.accent));
        }
    }

    /// Everything is centered in the part of the tabs, not in the whole bar.
    fn button(&self, r: Rect) -> Rect {
        let (cell, six, half) = (self.cell(r), self.s(6), self.s(12));
        let mid = (cell.t + cell.b) / 2;
        Rect::new(r.l + six, mid - half, r.r - six, mid + half)
    }

    fn name(&mut self, r: Rect) {
        let (th, face) = (self.th, self.face);
        if face.editing_width.is_none() && face.hover == Some(Hit::Name) {
            let (cell, five, half) = (self.cell(r), self.s(5), self.s(12));
            let mid = (cell.t + cell.b) / 2;
            self.c.fill(Rect::new(r.l, mid - half, r.r, mid + half), five, five, th.hover);
        }
        let ink = face.look.tint.map_or(th.text, |t| th.name_ink(t));
        let cell = self.cell(r);
        if r.w() < self.s(60) && face.stance.side.vertical() {
            // No room for a name: its icon, or its first letter.
            return match (&face.sign, face.name.chars().next()) {
                (Some(sign), _) => sign.draw(self.c, self.reg, cell, self.s(16), ink),
                (None, Some(c)) => self.c.text(&c.to_uppercase().to_string(), cell, Face::Strong, Align::Center, ink),
                _ => {}
            };
        }
        let inner = Rect::new(cell.l + self.s(10), cell.t, cell.r - self.s(6), cell.b);
        if face.look.picture.is_some()
            && let Some(sign) = &face.sign
        {
            sign.draw(
                self.c,
                self.reg,
                face.direction.place(cell, Rect { r: inner.l + self.s(16), ..inner }),
                self.s(16),
                ink,
            );
        }
        if face.editing_width.is_none() {
            let label = group_label(cell, face.look.picture.is_some(), self.dpi, face.direction);
            self.c.text(&bidi::name(&face.name), label, Face::Strong, Align::Start, ink);
        }
    }

    /// Color of a stack: its own, or that of its group.
    fn stack_ink(&self, s: &Stack) -> u32 {
        s.tint.or(self.face.look.tint).map_or(self.th.dim, |t| self.ink(t))
    }

    /// Line along a stack, from its head to its last tab, on the side of the windows: the outer one is for the colors of
    /// the tabs.
    fn ribbon(&mut self, s: &Stack, r: Rect) {
        let (cell, ink, n) = (self.cell(r), self.stack_ink(s), self.s(2));
        let two = self.s(2);
        let line = match self.face.stance.side {
            Side::Top => Rect::new(r.l + two, cell.b - n, r.r - two, cell.b),
            Side::Bottom => Rect::new(r.l + two, cell.t, r.r - two, cell.t + n),
            Side::Left => Rect::new(cell.r - n, r.t + two, cell.r, r.b - two),
            Side::Right => Rect::new(cell.l, r.t + two, cell.l + n, r.b - two),
        };
        self.c.fill(line, 1, 1, ink);
    }

    /// Head of a stack: its arrow and its name, on its own color.
    fn head(&mut self, k: usize, r: Rect) {
        let (th, face, dpi) = (self.th, self.face, self.dpi);
        let s = |v| scale(v, dpi);
        let Some((stack, range)) = face.stacks.get(k) else { return };
        let cell = self.cell(r);
        let (pill, name) = head_shape(r, cell, dpi);
        self.c.fill(pill, s(6), s(6), head_back(th, self.stack_ink(stack), face.hover == Some(Hit::Stack(k))));
        let place = |part| face.direction.place(pill, part);
        let narrow = r.w() < s(52);
        if !narrow || stack.name.is_empty() {
            // Towards what comes next, or down: the same arrows as in the trees of Windows.
            let arrow = match (stack.folded, face.direction) {
                (false, _) => "\u{e70d}",
                (true, text::Direction::Ltr) => "\u{e76c}",
                (true, text::Direction::Rtl) => "\u{e76b}",
            };
            let at =
                if narrow { Rect { r: pill.l + pill.w() / 2, ..pill } } else { Rect { r: pill.l + s(20), ..pill } };
            self.c.text(arrow, place(at), Face::Symbol, Align::Center, th.text);
        }
        let label = if narrow && !stack.name.is_empty() {
            stack.name.chars().next().map_or_else(String::new, |c| c.to_uppercase().collect())
        } else {
            head_text(stack, range.len())
        };
        let (at, align) = match narrow {
            true if stack.name.is_empty() => (place(Rect { l: pill.l + pill.w() / 2, ..pill }), Align::Center),
            true => (pill, Align::Center),
            false => (name, Align::Start),
        };
        if face.editing_stack != Some(stack.id) {
            self.c.text(&label, at, Face::Strong, align, th.text);
        }
    }

    fn tab(&mut self, i: usize, r: Rect, icon: Option<&icon::Icon>) {
        let (th, face, dpi) = (self.th, self.face, self.dpi);
        let s = |v| scale(v, dpi);
        let t = &face.tabs[i];
        let (cell, vertical) = (self.cell(r), face.stance.side.vertical());
        let mid = (cell.t + cell.b) / 2;
        let place = |part| face.direction.place(cell, part);
        let (active, pinned) = (i == face.active, i < face.pinned);
        let hover = matches!(face.hover, Some(Hit::Tab(h) | Hit::Close(h)) if h == i);
        // The active tab goes on into its window.
        let (shape, top, bottom) = match face.stance.side {
            _ if !active => {
                let inner =
                    if vertical { cell } else { Rect::new(r.l + s(2), cell.t + s(1), r.r - s(2), cell.b - s(3)) };
                (inner, s(6), s(6))
            }
            Side::Top => (Rect { b: self.c.h, ..cell }, s(8), 0),
            Side::Bottom => (Rect { t: 0, ..cell }, 0, s(8)),
            Side::Left => (Rect { r: self.c.w + s(8), ..cell }, s(6), s(6)),
            Side::Right => (Rect { l: -s(8), ..cell }, s(6), s(6)),
        };
        let seen = t.seen && !active;
        let back = match (active, seen) {
            (true, _) => th.tab,
            (_, true) if !hover => mix(th.bar, th.tab, 130),
            _ => th.hover,
        };
        if t.chosen {
            // Its outline cannot be taken for the active tab nor for the one under the pointer.
            let accent = th.group_mark(face.look.tint, None, back, th.accent);
            self.c.fill(shape, top, bottom, accent);
            let n = s(1).max(1);
            let inner = Rect::new(shape.l + n, shape.t + n, shape.r - n, shape.b - n);
            self.c.fill(inner, (top - n).max(0), (bottom - n).max(0), mix(back, accent, 40));
        } else if active || hover || seen {
            self.c.fill(shape, top, bottom, back);
        } else if !vertical && i + 1 != face.active {
            self.c.fill(place(Rect::new(r.r - 1, mid - s(8), r.r, mid + s(8))), 0, 0, th.line);
        }
        if let Some(tint) = t.tint {
            // Along the outer side, where the mark of the active tab never is.
            let line = Edge { side: face.stance.side, thick: s(3) }.inside(cell);
            let line = if vertical {
                Rect { t: line.t + s(6), b: line.b - s(6), ..line }
            } else {
                Rect { l: line.l + s(8), r: line.r - s(8), ..line }
            };
            let ink = self.ink(tint);
            self.c.fill(line, 1, 1, ink);
        }
        let Some(look) = &t.look else { return };
        if active || seen {
            // Same mark as in the lists of Windows 11: a short line in the accent color. Grey for a tab that is on the
            // screen without having the keyboard.
            let ink = if active { th.group_mark(face.look.tint, t.tint, back, th.accent) } else { th.dim };
            self.c.fill(place(Rect::new(cell.l + s(4), mid - s(7), cell.l + s(7), mid + s(7))), 1, 1, ink);
        }
        // A tab reduced to its icon has it in the middle.
        let narrow = r.w() < s(56);
        let left = if narrow { cell.l + (cell.w() - s(16)) / 2 } else { cell.l + s(12) };
        let icon_x = place(Rect { l: left, r: left + s(16), ..cell }).l;
        self.c.icon(icon, icon_x, mid - s(8), s(16));
        let ink = if (active || seen) && !face.lifted { th.text } else { th.dim };
        if pinned {
            let at = if narrow {
                Rect::new(left + s(9), mid + s(1), left + s(21), mid + s(13))
            } else {
                Rect::new(cell.r - s(26), mid - s(10), cell.r - s(6), mid + s(10))
            };
            self.c.text("\u{e840}", place(at), Face::Symbol, Align::Center, ink);
        }
        if narrow {
            return;
        }
        let wide = !pinned && r.w() > s(80);
        let cross = wide
            && match face.close {
                CloseButton::Active => hover || active,
                CloseButton::Hover => hover,
                CloseButton::Never => false,
            };
        let label = tab_label(cell, r, dpi, face.direction, cross || pinned);
        let text = place(label);
        if look.name.is_empty() {
            self.c.text(&bidi::name(&look.title), label, Face::Text, Align::Start, ink);
        } else {
            self.c.text(&bidi::name(&look.name), label, Face::Strong, Align::Start, ink);
            // The own title of the window follows if there is room: nobody forgets what is behind a name.
            let after = text.l + self.c.measure(&bidi::name(&look.name), Face::Strong) + s(8);
            if text.r - after > s(48) {
                self.c.text(
                    &bidi::name(&look.title),
                    place(Rect { l: after, ..text }),
                    Face::Text,
                    Align::Start,
                    mix(back, th.dim, 200),
                );
            }
        }
        if cross {
            let x = face.direction.place(r, Rect::new(r.r - s(26), mid - s(10), r.r - s(6), mid + s(10)));
            if face.hover == Some(Hit::Close(i)) {
                self.c.fill(x, s(4), s(4), th.line);
            }
            self.c.text("\u{e711}", x, Face::Symbol, Align::Center, ink);
        }
    }

    fn present(&mut self, bar: Win, at: Option<(i32, i32)>) {
        let (all, n, face) = (self.whole(), self.s(8), self.face);
        if face.square || self.strip.w().min(self.strip.h()) <= n {
            return self.c.present(bar, at, all, 0, 0);
        }
        if face.out {
            return self.c.present(bar, at, all, n, n);
        }
        let (shape, top, bottom) = match face.stance.side {
            Side::Top => (all, n, 0),
            Side::Bottom => (all, 0, n),
            // Round on the outer side only: the other one goes under the windows.
            Side::Left => (Rect { r: all.r + n, ..all }, n, n),
            Side::Right => (Rect { l: all.l - n, ..all }, n, n),
        };
        self.c.present(bar, at, shape, top, bottom);
    }
}
