//! Barre d'onglets : dessin, clics, glisser-déposer.

use super::*;

/// Tout ce dont dépend le dessin de la barre. Identique au précédent : rien à redessiner.
#[derive(Debug, PartialEq)]
pub(super) struct Drawn {
    size: (i32, i32, u32),
    theme: Theme,
    layout: (BarSize, bool, bool),
    hover: Option<Hit>,
    active: usize,
    tabs: Vec<(Win, Option<(String, Instant)>)>,
}

impl Group {
    pub(super) fn monitor(&self) -> Monitor {
        Monitor::at_rect(self.frame)
    }
    /// Zone sensible de la barre dans ses propres coordonnées.
    pub(super) fn strip(&self, bar: BarSize) -> (Rect, u32) {
        let dpi = self.monitor().dpi;
        let w = self.canvas.as_ref().map_or(0, |c| c.w);
        (Rect::new(0, 0, w, scale(bar.height(), dpi)), dpi)
    }
    pub(super) fn hit(&self, bar: BarSize, x: i32, y: i32) -> Option<Hit> {
        let (strip, dpi) = self.strip(bar);
        if !strip.contains(x, y) {
            return None;
        }
        let tabs = tab_rects(self.tabs.len(), strip, dpi);
        if let Some(i) = tabs.iter().position(|r| r.contains(x, y)) {
            let close = x >= tabs[i].r - scale(28, dpi) && tabs[i].w() > scale(80, dpi);
            return Some(if close { Hit::Close(i) } else { Hit::Tab(i) });
        }
        let end = tabs.last().map_or(0, |r| r.r);
        Some(if x < end + scale(40, dpi) && x >= end { Hit::Plus } else { Hit::Empty })
    }
}

impl App {
    // --- Barre -------------------------------------------------------------------------------

    pub(super) fn show_bar(&mut self, g: usize, shown: bool) {
        if shown && !self.groups[g].bar_shown {
            self.groups[g].drawn = None;
        }
        self.groups[g].bar_shown = shown;
        let bar = self.groups[g].bar;
        if shown {
            self.refresh(g);
        }
        // SAFETY: fenêtre de ce fil.
        unsafe { ShowWindow(bar.hwnd(), if shown { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        if shown {
            self.refresh(g);
        }
    }

    /// Replace la barre juste derrière la fenêtre active et la redessine si sa taille a changé.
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
        let resized = gr.canvas.as_ref().is_none_or(|c| (c.w, c.h) != (r.w(), r.h()));
        gr.bar.place_own(r, ZOrder::Below(active));
        if resized {
            self.groups[g].canvas = Some(Canvas::new(r.w(), r.h(), dpi));
        }
        self.render(g);
    }

    /// Garde l'onglet voisin juste sous l'actif : si l'application active disparaît, Windows le
    /// choisit de lui-même, sans qu'on ait à lui demander le premier plan.
    pub(super) fn stack_heir(&self, g: usize) {
        let gr = &self.groups[g];
        if let Some(w) = gr.tabs.heir().filter(|w| gr.bar_shown && !w.minimized()) {
            w.stack_below(gr.bar);
        }
    }

    pub(super) fn render(&mut self, g: usize) {
        let th = self.theme;
        let gr = &mut self.groups[g];
        let (strip, dpi) = gr.strip(self.settings.bar);
        let s = |v| scale(v, dpi);
        // En barre compacte, l'espace au-dessus des onglets diminue en premier.
        let gap = if self.settings.bar == BarSize::Compact { 2 } else { 5 };
        let square = gr.maximized.is_some();
        let Some(c) = gr.canvas.as_mut() else { return };
        let face = Drawn {
            size: (c.w, c.h, dpi),
            theme: th,
            layout: (self.settings.bar, square, gr.drop_hint),
            hover: gr.hover,
            active: gr.tabs.active_index(),
            tabs: gr.tabs.items().iter().map(|w| (*w, self.reg.get(*w).map(Member::look))).collect(),
        };
        if gr.drawn.as_ref() == Some(&face) {
            return;
        }
        gr.drawn = Some(face);
        self.stats.renders += 1;
        let whole = Rect::new(0, 0, c.w, c.h);
        c.fill(whole, 0, 0, if gr.drop_hint { th.accent } else { th.bar });
        let rects = tab_rects(gr.tabs.len(), strip, dpi);
        let active = gr.tabs.active_index();
        for (i, (r, w)) in rects.iter().zip(gr.tabs.items()).enumerate() {
            let hover = matches!(gr.hover, Some(Hit::Tab(h) | Hit::Close(h)) if h == i);
            if i == active {
                c.fill(Rect::new(r.l, r.t + s(gap), r.r, c.h), s(8), 0, th.tab);
            } else if hover {
                c.fill(Rect::new(r.l + s(2), r.t + s(gap + 1), r.r - s(2), r.b - s(3)), s(6), s(6), th.hover);
            } else if i + 1 != active {
                c.fill(Rect::new(r.r - 1, r.t + s(gap + 6), r.r, r.b - s(9)), 0, 0, th.line);
            }
            let Some(look) = self.reg.get(*w) else { continue };
            let mid = r.t + s(gap) + (r.h() - s(gap)) / 2;
            if i == active {
                // Même repère que dans les listes de Windows 11 : un trait court, couleur d'accentuation.
                c.fill(Rect::new(r.l + s(4), mid - s(7), r.l + s(7), mid + s(7)), 1, 1, th.accent);
            }
            c.icon(look.icon.as_ref(), r.l + s(12), mid - s(8), s(16));
            let cross = r.w() > s(80) && (hover || i == active);
            let end = if cross { r.r - s(28) } else { r.r - s(8) };
            let ink = if i == active { th.text } else { th.dim };
            c.text(&look.title, Rect::new(r.l + s(36), r.t + s(gap), end, r.b), Face::Text, Align::Left, ink);
            if cross {
                let x = Rect::new(r.r - s(26), mid - s(10), r.r - s(6), mid + s(10));
                if gr.hover == Some(Hit::Close(i)) {
                    c.fill(x, s(4), s(4), th.line);
                }
                c.text("\u{e711}", x, Face::Symbol, Align::Center, ink);
            }
        }
        let end = rects.last().map_or(0, |r| r.r);
        let plus = Rect::new(end + s(6), strip.h() / 2 - s(10), end + s(32), strip.h() / 2 + s(12));
        if gr.hover == Some(Hit::Plus) {
            c.fill(plus, s(5), s(5), th.hover);
        }
        c.text("\u{e710}", plus, Face::Symbol, Align::Center, th.dim);
        c.present(gr.bar, whole, if square { 0 } else { s(8) }, 0);
    }

    pub(super) fn on_bar(&mut self, m: u32, bar: Win, x: i32, y: i32) -> Option<Menu> {
        let g = self.groups.iter().position(|g| g.bar == bar)?;
        let hit = self.groups[g].hit(self.settings.bar, x, y);
        let gid = self.groups[g].id;
        if matches!(m, WM_LBUTTONDOWN | WM_MBUTTONDOWN) {
            self.pressed = None;
        }
        let tab = |i: usize| self.groups[g].tabs.items()[i];
        match (m, hit) {
            (WM_MOUSEMOVE | WM_MOUSELEAVE, _) => {
                bar.allow_activation(m == WM_MOUSEMOVE && shell_panel_in_front());
                let hover = if m == WM_MOUSELEAVE { None } else { hit };
                if self.groups[g].hover.is_none() && hover.is_some() {
                    let size = mem::size_of::<TRACKMOUSEEVENT>() as u32;
                    let mut t =
                        TRACKMOUSEEVENT { cbSize: size, dwFlags: TME_LEAVE, hwndTrack: bar.hwnd(), dwHoverTime: 0 };
                    // SAFETY: structure complète, fenêtre de ce fil.
                    unsafe { TrackMouseEvent(&mut t) };
                }
                if self.groups[g].hover != hover {
                    self.groups[g].hover = hover;
                    self.render(g);
                }
            }
            // Comme partout dans Windows, la croix agit au relâchement, et seulement si le bouton a été
            // enfoncé sur elle : un onglet qui glisse sous le pointeur ne doit pas être fermé.
            (WM_LBUTTONDOWN, Some(Hit::Close(i))) => self.pressed = Some(tab(i)),
            (WM_LBUTTONUP, Some(Hit::Close(i))) => {
                let w = tab(i);
                if self.pressed.take() == Some(w) && self.reg.close(w, Asked::Cross) {
                    self.closing = Some(w);
                }
            }
            (WM_LBUTTONDOWN, Some(Hit::Plus)) => self.open_picker(Some(gid)),
            (WM_LBUTTONDOWN, Some(h)) => {
                let (cx, cy) = win::cursor();
                self.drag = Some(if let Hit::Tab(i) = h {
                    let win = tab(i);
                    self.select(g, win);
                    Drag::Tab { gid, win, x: cx, y: cy }
                } else {
                    let active = self.groups[g].tabs.active();
                    self.select(g, active);
                    Drag::Group { gid, x: cx, y: cy, from: self.groups[g].frame }
                });
                // SAFETY: fenêtre de ce fil ; elle reçoit la souris jusqu'au relâchement.
                unsafe { SetCapture(self.control.hwnd()) };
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

    pub(super) fn bar_at(&self, x: i32, y: i32) -> Option<usize> {
        self.groups.iter().position(|g| g.bar_shown && g.bar.rect().is_some_and(|r| r.contains(x, y)))
    }

    pub(super) fn hint(&mut self, target: Option<usize>) {
        for g in 0..self.groups.len() {
            if self.groups[g].drop_hint != (Some(g) == target) {
                self.groups[g].drop_hint = Some(g) == target;
                self.render(g);
            }
        }
    }

    pub(super) fn on_captured(&mut self, m: u32) {
        let Some(drag) = self.drag else { return };
        let (cx, cy) = win::cursor();
        if m != WM_MOUSEMOVE {
            self.drag = None;
            // SAFETY: rend la souris ; sans effet si elle est déjà rendue.
            unsafe { ReleaseCapture() };
            self.hint(None);
            match drag {
                Drag::Torn { win, .. } => {
                    if let Some(g) = self.bar_at(cx, cy) {
                        self.join(g, win);
                    }
                }
                Drag::Group { gid, x, y, from } => {
                    if let Some(g) = self.index(gid).filter(|&g| self.groups[g].interactive) {
                        // The active window may still have to obey: `settle` runs once it has.
                        self.groups[g].interactive = false;
                        self.groups[g].frame = from.offset(cx - x, cy - y);
                        self.align(g);
                        self.arm(g, Timer::Settle, SETTLE_MS);
                    }
                }
                Drag::Tab { .. } => self.save_session(),
            }
            return;
        }
        match drag {
            Drag::Tab { gid, win, x, y } => {
                let Some(g) = self.index(gid) else { return };
                let (strip, dpi) = self.groups[g].strip(self.settings.bar);
                if (cy - y).abs() > self.bar_height(dpi) {
                    let frame = self.groups[g].frame;
                    let dx = (x - frame.l).clamp(0, frame.w() - 1);
                    self.leave(win, Why::Detached);
                    win.activate();
                    self.drag = Some(Drag::Torn { win, dx, dy: scale(14, dpi) });
                    return self.on_captured(WM_MOUSEMOVE);
                }
                let local = cx - self.groups[g].frame.l;
                let rects = tab_rects(self.groups[g].tabs.len(), strip, dpi);
                if let Some(to) = rects.iter().position(|r| local >= r.l && local < r.r)
                    && (cx - x).abs() > scale(6, dpi)
                    && self.groups[g].tabs.reorder(win, to)
                {
                    self.render(g);
                }
            }
            Drag::Torn { win, dx, dy } => {
                if let Some(v) = win.visible_rect() {
                    win.place(Rect::new(0, 0, v.w(), v.h()).offset(cx - dx.min(v.w() - 1), cy - dy), ZOrder::Keep);
                }
                self.hint(self.bar_at(cx, cy));
            }
            Drag::Group { gid, x, y, from } => {
                let Some(g) = self.index(gid) else { return };
                if self.groups[g].maximized.is_none() && (cx, cy) != (x, y) {
                    self.groups[g].interactive = true;
                    self.groups[g].settling = false;
                    self.park(g);
                    // Only the active window is told. The bar follows what it really does, so that the
                    // two never come apart, even if the application is slow.
                    let (active, to) = (self.groups[g].tabs.active(), from.offset(cx - x, cy - y));
                    if let Some(v) = active.visible_rect().filter(|_| !active.hung()) {
                        active.place(Rect::new(to.l, to.t, to.l + v.w(), to.t + v.h()), ZOrder::Keep);
                    }
                }
            }
        }
    }
}
