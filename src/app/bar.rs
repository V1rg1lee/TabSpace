//! Tab bar: layout, drawing, clicks and previews. Drag and drop is in [`drag`](super::drag).

use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowTextW;

/// Time the pointer rests on a tab before its preview appears.
const PREVIEW_MS: u32 = 450;

/// Everything the drawing of the bar depends on. Same as before: nothing to redraw.
#[derive(Debug, PartialEq)]
pub(super) struct Drawn {
    size: (i32, i32, u32),
    theme: Theme,
    bar: BarSize,
    square: bool,
    name: String,
    first: usize,
    mark: Option<usize>,
    /// Tab being carried away.
    lifted: Option<Win>,
    hover: Option<Hit>,
    active: usize,
    tabs: Vec<(Win, Option<(String, Instant)>)>,
}

impl Group {
    pub(super) fn monitor(&self) -> Monitor {
        Monitor::at_rect(self.frame)
    }
    /// Clickable part of the bar, in its own coordinates.
    pub(super) fn strip(&self, bar: BarSize) -> (Rect, u32) {
        let dpi = self.monitor().dpi;
        let w = self.canvas.as_ref().map_or(0, |c| c.w);
        (Rect::new(0, 0, w, scale(bar.height(), dpi)), dpi)
    }
    /// Width taken by the name, if the group has one.
    pub(super) fn name_width(&self, bar: BarSize) -> Option<i32> {
        let (strip, dpi) = self.strip(bar);
        let c = self.canvas.as_ref().filter(|_| !self.name.is_empty())?;
        Some((c.measure(&self.name, Face::Strong) + scale(20, dpi)).min(strip.w() / 4))
    }
    pub(super) fn layout(&self, bar: BarSize) -> BarLayout {
        let (strip, dpi) = self.strip(bar);
        bar_layout(self.tabs.len(), self.tabs.active_index(), self.first, self.name_width(bar), strip, dpi)
    }
    pub(super) fn hit(&self, bar: BarSize, x: i32, y: i32) -> Option<Hit> {
        let (strip, dpi) = self.strip(bar);
        if !strip.contains(x, y) {
            return None;
        }
        let l = self.layout(bar);
        let inside = |r: Option<Rect>| r.is_some_and(|r| r.contains(x, y));
        Some(if let Some((i, r)) = l.tab_at(x, y).and_then(|i| Some((i, l.tab(i)?))) {
            if closable(r, dpi) && x >= r.r - scale(28, dpi) { Hit::Close(i) } else { Hit::Tab(i) }
        } else if inside(l.name) {
            Hit::Name
        } else if inside(l.more) {
            Hit::More
        } else if inside(Some(l.plus)) {
            Hit::Plus
        } else {
            Hit::Empty
        })
    }
}

/// True if a tab has room for a close button beside its icon and a part of its title.
fn closable(tab: Rect, dpi: u32) -> bool {
    tab.w() > scale(80, dpi)
}

impl App {
    // --- Bar ---------------------------------------------------------------------------------

    /// Shows or hides a bar. Bars exist on all desktops: this one is never shown without its active window.
    pub(super) fn show_bar(&mut self, g: usize, shown: bool) {
        let shown = shown && !self.groups[g].tabs.active().cloaked();
        if shown && !self.groups[g].bar_shown {
            self.groups[g].drawn = None;
        }
        self.groups[g].bar_shown = shown;
        let bar = self.groups[g].bar;
        if shown {
            self.refresh(g);
        } else if self.drag.is_none() {
            self.card = None;
        }
        // SAFETY: window of this thread.
        unsafe { ShowWindow(bar.hwnd(), if shown { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        if shown {
            self.refresh(g);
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
        let r = Rect::new(under.l, under.t - self.bar_height(dpi), under.r, under.t + scale(TUCK, dpi));
        let bar = gr.bar;
        let resized = gr.canvas.as_ref().is_none_or(|c| (c.w, c.h, c.dpi) != (r.w(), r.h(), dpi));
        if resized {
            match self.groups[g].canvas.as_mut().filter(|c| c.dpi == dpi) {
                Some(c) => c.resize(r.w(), r.h()),
                None => self.groups[g].canvas = Some(Canvas::new(r.w(), r.h(), dpi)),
            }
        }
        // Resized, the bar takes its new place with its new image, then only its rank may change.
        self.draw(g, resized.then_some((r.l, r.t)));
        bar.place_own(r, ZOrder::Below(active));
    }

    /// Keeps the neighbouring tab just under the active one: if the active application goes away, Windows
    /// picks that tab by itself, and nobody has to ask for the foreground.
    pub(super) fn stack_heir(&self, g: usize) {
        let gr = &self.groups[g];
        if let Some(w) = gr.tabs.heir().filter(|w| gr.bar_shown && !w.minimized()) {
            w.stack_below(gr.bar);
        }
    }

    pub(super) fn render(&mut self, g: usize) {
        self.draw(g, None);
    }

    /// Draws the bar if it looks different from last time, and places it at `at` in the same step.
    fn draw(&mut self, g: usize, at: Option<(i32, i32)>) {
        let th = self.theme;
        let lifted = match self.drag {
            Some(Drag::Tab { win, out: true, .. }) => Some(win),
            _ => None,
        };
        let gr = &mut self.groups[g];
        let (strip, dpi) = gr.strip(self.settings.bar);
        let s = |v| scale(v, dpi);
        // In a compact bar, the space above the tabs shrinks first.
        let gap = if self.settings.bar == BarSize::Compact { 2 } else { 5 };
        let square = gr.maximized.is_some();
        let active = gr.tabs.active_index();
        let Some(size) = gr.canvas.as_ref().map(|c| (c.w, c.h, dpi)) else { return };
        // The active tab is brought into view when it changes, not when the user scrolls away from it.
        if gr.drawn.as_ref().is_none_or(|d| (d.active, d.tabs.len(), d.size) != (active, gr.tabs.len(), size)) {
            gr.first = reveal(gr.first, gr.layout(self.settings.bar).tabs.len(), active);
        }
        let layout = gr.layout(self.settings.bar);
        gr.first = layout.first;
        let face = Drawn {
            size,
            theme: th,
            bar: self.settings.bar,
            square,
            name: gr.name.clone(),
            first: gr.first,
            mark: gr.mark,
            lifted: lifted.filter(|&w| gr.tabs.position(w).is_some()),
            hover: gr.hover,
            active,
            tabs: gr.tabs.items().iter().map(|w| (*w, self.reg.get(*w).map(Member::look))).collect(),
        };
        if at.is_none() && gr.drawn.as_ref() == Some(&face) {
            return;
        }
        let lifted = face.lifted;
        gr.drawn = Some(face);
        self.stats.renders += 1;
        let Some(c) = gr.canvas.as_mut() else { return };
        let whole = Rect::new(0, 0, c.w, c.h);
        c.fill(whole, 0, 0, th.bar);
        // Everything is centered in the part of the tabs, not in the whole bar.
        let mid = s(gap) + (strip.h() - s(gap)) / 2;
        let button = |r: Rect| Rect::new(r.l + s(6), mid - s(12), r.r - s(6), mid + s(12));
        if let Some(r) = layout.name {
            if gr.hover == Some(Hit::Name) {
                c.fill(Rect::new(r.l, mid - s(12), r.r, mid + s(12)), s(5), s(5), th.hover);
            }
            let inner = Rect::new(r.l + s(10), r.t + s(gap), r.r - s(6), r.b);
            c.text(&gr.name, inner, Face::Strong, Align::Left, th.text);
        }
        for (i, r) in layout.tabs.iter().enumerate().map(|(i, r)| (i + layout.first, *r)) {
            let w = gr.tabs.items()[i];
            let hover = matches!(gr.hover, Some(Hit::Tab(h) | Hit::Close(h)) if h == i);
            if i == active {
                c.fill(Rect::new(r.l, r.t + s(gap), r.r, c.h), s(8), 0, th.tab);
            } else if hover {
                c.fill(Rect::new(r.l + s(2), r.t + s(gap + 1), r.r - s(2), r.b - s(3)), s(6), s(6), th.hover);
            } else if i + 1 != active {
                c.fill(Rect::new(r.r - 1, mid - s(8), r.r, mid + s(8)), 0, 0, th.line);
            }
            let Some(look) = self.reg.get(w) else { continue };
            if i == active {
                // Same mark as in the lists of Windows 11: a short line in the accent color.
                c.fill(Rect::new(r.l + s(4), mid - s(7), r.l + s(7), mid + s(7)), 1, 1, th.accent);
            }
            let wide = closable(r, dpi);
            // A tab reduced to its icon has it in the middle.
            let left = if r.w() < s(56) { r.l + (r.w() - s(16)) / 2 } else { r.l + s(12) };
            c.icon(look.icon.as_ref(), left, mid - s(8), s(16));
            let cross = wide && (hover || i == active);
            let end = if cross { r.r - s(28) } else { r.r - s(8) };
            let ink = if i == active && lifted != Some(w) { th.text } else { th.dim };
            c.text(&look.title, Rect::new(r.l + s(36), r.t + s(gap), end, r.b), Face::Text, Align::Left, ink);
            if cross {
                let x = Rect::new(r.r - s(26), mid - s(10), r.r - s(6), mid + s(10));
                if gr.hover == Some(Hit::Close(i)) {
                    c.fill(x, s(4), s(4), th.line);
                }
                c.text("\u{e711}", x, Face::Symbol, Align::Center, ink);
            }
        }
        for (r, hit, glyph) in [(layout.more, Hit::More, "\u{e70d}"), (Some(layout.plus), Hit::Plus, "\u{e710}")] {
            let Some(r) = r.map(button) else { continue };
            if gr.hover == Some(hit) {
                c.fill(r, s(5), s(5), th.hover);
            }
            c.text(glyph, r, Face::Symbol, Align::Center, th.dim);
        }
        if let Some(i) = gr.mark {
            let x = layout.gap(i).clamp(s(2), c.w - s(2));
            c.fill(Rect::new(x - s(2), s(gap), x + s(2), strip.b - s(2)), s(2), s(2), th.accent);
        }
        c.present(gr.bar, at, whole, if square { 0 } else { s(8) }, 0);
        self.speak(g);
    }

    /// Gives the bar a text that screen readers find: they cannot read a drawing.
    fn speak(&mut self, g: usize) {
        let gr = &self.groups[g];
        let title = self.reg.get(gr.tabs.active()).map_or("", |m| &m.title);
        let (i, n) = (gr.tabs.active_index() + 1, gr.tabs.len());
        let text = format!("TabSpace, {}: tab {i} of {n}, {title}", self.label(g));
        if gr.spoken != text {
            // SAFETY: zero-terminated text, window of this thread.
            unsafe { SetWindowTextW(gr.bar.hwnd(), wide(&text).as_ptr()) };
            self.groups[g].spoken = text;
        }
    }

    // --- Mouse -------------------------------------------------------------------------------

    pub(super) fn on_bar(&mut self, m: u32, bar: Win, (x, y): (i32, i32), (cx, cy): (i32, i32)) -> Option<Menu> {
        let g = self.groups.iter().position(|g| g.bar == bar)?;
        let hit = self.groups[g].hit(self.settings.bar, x, y);
        let gid = self.groups[g].id;
        if matches!(m, WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONUP) {
            self.pressed = None;
            self.card = None;
            // Otherwise a preview still expected would cover the menu that opens.
            // SAFETY: timer of our control window; without effect if it is not running.
            unsafe { KillTimer(self.control.hwnd(), Shared::Preview as usize) };
            self.end_rename(true);
        }
        let tab = |i: usize| self.groups[g].tabs.items()[i];
        match (m, hit) {
            (WM_MOUSEMOVE | WM_MOUSELEAVE, _) => {
                bar.allow_activation(m == WM_MOUSEMOVE && shell_panel_in_front());
                self.hover(g, if m == WM_MOUSELEAVE { None } else { hit });
            }
            // As everywhere in Windows, the close button acts on release, and only if the press
            // started on it: a tab that slides under the pointer must not be closed.
            (WM_LBUTTONDOWN, Some(Hit::Close(i))) => self.pressed = Some(tab(i)),
            (WM_LBUTTONUP, Some(Hit::Close(i))) => {
                let w = tab(i);
                if self.pressed.take() == Some(w) && self.reg.close(w, Asked::Cross) {
                    self.closing = Some(w);
                }
            }
            (WM_LBUTTONDOWN, Some(Hit::Plus)) => self.open_picker(Some(gid), &[]),
            (WM_LBUTTONDOWN, Some(Hit::More)) => return Some(Menu::Tabs(gid)),
            (WM_LBUTTONDOWN, Some(Hit::Tab(i))) => {
                let win = tab(i);
                self.select(g, win);
                self.start_drag(Drag::Tab { gid, win, x: cx, y: cy, home: i, moving: false, out: false });
            }
            (WM_LBUTTONDOWN, Some(h)) => {
                // SAFETY: call without argument.
                let quick = Duration::from_millis(unsafe { GetDoubleClickTime() }.into());
                let again = self.named.take().is_some_and(|(b, t)| b == bar && t.elapsed() < quick);
                if h == Hit::Name {
                    if again {
                        self.rename(g);
                        return None;
                    }
                    self.named = Some((bar, Instant::now()));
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
                if self.pressed.take() == Some(w) {
                    self.reg.close(w, Asked::MiddleClick);
                }
            }
            (WM_RBUTTONUP, Some(Hit::Tab(i) | Hit::Close(i))) => return Some(Menu::Tab(gid, tab(i))),
            (WM_RBUTTONUP, _) => return Some(Menu::Tab(gid, self.groups[g].tabs.active())),
            _ => {}
        }
        None
    }

    fn hover(&mut self, g: usize, hover: Option<Hit>) {
        let gr = &mut self.groups[g];
        let before = mem::replace(&mut gr.hover, hover);
        if before == hover {
            return;
        }
        if before.is_none() {
            let size = mem::size_of::<TRACKMOUSEEVENT>() as u32;
            let mut t = TRACKMOUSEEVENT { cbSize: size, dwFlags: TME_LEAVE, hwndTrack: gr.bar.hwnd(), dwHoverTime: 0 };
            // SAFETY: complete structure, window of this thread.
            unsafe { TrackMouseEvent(&mut t) };
        }
        self.render(g);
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
        (self.settings.previews && self.drag.is_none() && w != gr.tabs.active()).then_some((i, w))
    }

    /// The pointer has rested on a tab: shows its window in a card under the bar.
    pub(super) fn preview(&mut self) {
        let Some((g, i, w)) = (0..self.groups.len()).find_map(|g| self.previewed(g).map(|(i, w)| (g, i, w))) else {
            return;
        };
        if self.card.as_ref().is_some_and(|c| c.about() == w) {
            return;
        }
        let gr = &self.groups[g];
        let (strip, dpi) = gr.strip(self.settings.bar);
        let (Some(bar), Some(r), Some(m)) = (gr.bar.rect(), gr.layout(self.settings.bar).tab(i), self.reg.get(w))
        else {
            return;
        };
        let card = Card::new(w, (m.icon.as_ref(), &m.title), "", dpi, self.theme, Picture::Live);
        card.place(bar.l + r.l, bar.t + strip.h() + scale(6, dpi));
        self.card = Some(card);
    }

    /// Mouse wheel over a bar too short for its tabs.
    pub(super) fn scroll(&mut self, bar: Win, up: i32) {
        let Some(g) = self.groups.iter().position(|g| g.bar == bar) else { return };
        let gr = &mut self.groups[g];
        let last = gr.tabs.len() - gr.layout(self.settings.bar).tabs.len();
        gr.first = if up > 0 { gr.first.saturating_sub(1) } else { (gr.first + 1).min(last) };
        self.card = None;
        self.render(g);
    }

    /// The list of all the tabs of the group in use, for the keyboard.
    pub(super) fn list_tabs(&self) -> Option<Menu> {
        let g = self.group_of(root_owner(win::foreground()))?;
        Some(Menu::Tabs(self.groups[g].id))
    }
}
