//! The bar is a separate, non-activating window. Place the group, never the bar alone.
use super::*;
use crate::model::zones::{Layout, scale_zone};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};

// Physical edges in twelfths. Adjacent zones share exactly the same boundary, even on odd-sized screens.
type Tile = (i32, i32, i32, i32);
const LAYOUTS: [&[Tile]; 6] = [
    &[(0, 0, 6, 12), (6, 0, 12, 12)],
    &[(0, 0, 8, 12), (8, 0, 12, 12)],
    &[(0, 0, 4, 12), (4, 0, 8, 12), (8, 0, 12, 12)],
    &[(0, 0, 6, 12), (6, 0, 12, 6), (6, 6, 12, 12)],
    &[(0, 0, 6, 6), (6, 0, 12, 6), (0, 6, 6, 12), (6, 6, 12, 12)],
    &[(0, 0, 3, 12), (3, 0, 9, 12), (9, 0, 12, 12)],
];

fn zone(r: Rect, (l, t, right, b): Tile) -> Rect {
    let x = |n| r.l + r.w() * n / 12;
    let y = |n| r.t + r.h() * n / 12;
    Rect::new(x(l), y(t), x(right), y(b))
}

fn rows(n: usize) -> i32 {
    3 + n.div_ceil(2) as i32
}
fn popup(button: Rect, work: Rect, dpi: u32, custom: usize) -> Rect {
    let w = scale(270, dpi).min(work.w());
    let h = scale(44 + 74 * rows(custom), dpi).min(work.h());
    let x = ((button.l + button.r - w) / 2).clamp(work.l, work.r - w);
    let y = if button.b + h <= work.b { button.b } else { button.t - h }.clamp(work.t, work.b - h);
    Rect::new(x, y, x + w, y + h)
}

#[derive(Debug)]
struct ChoiceArea {
    sample: Rect,
    target: Rect,
    enabled: bool,
}

fn choices(bounds: Rect, work: Rect, dpi: u32, edge: Edge, least: (i32, i32), custom: &[Layout]) -> Vec<ChoiceArea> {
    let s = |v| scale(v, dpi);
    let mut list = Vec::new();
    for n in 0..custom.len() + LAYOUTS.len() {
        let (x, y) = (n as i32 % 2, n as i32 / 2);
        let col = |i| s(6) + i * (bounds.w() - s(12)) / 2;
        let row = |i| s(6) + i * (bounds.h() - s(44)) / rows(custom.len());
        let r = Rect::new(col(x) + s(5), row(y) + s(5), col(x + 1) - s(5), row(y + 1) - s(5));
        let cells: Vec<_> = if let Some(layout) = custom.get(n) {
            layout.cells().into_iter().map(|c| (scale_zone(c, r), scale_zone(c, work))).collect()
        } else {
            LAYOUTS[n - custom.len()].iter().map(|&tile| (zone(r, tile), zone(work, tile))).collect()
        };
        for (sample, target) in cells {
            let frame = edge.inner(target);
            let enabled = frame.w() >= least.0 && frame.h() >= least.1;
            list.push(ChoiceArea { sample, target, enabled });
        }
    }
    list
}

#[derive(Debug)]
pub(super) struct Flyout {
    pub win: Win,
    gid: u32,
    active: Win,
    bounds: Rect,
    anchor: Rect,
    work: Rect,
    canvas: Canvas,
    areas: Vec<ChoiceArea>,
    hot: Option<usize>,
    pressed: Option<usize>,
    preview: Option<dock::Preview>,
}

impl Drop for Flyout {
    fn drop(&mut self) {
        // SAFETY: this window is owned exclusively by the flyout on the UI thread.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Flyout {
    pub(super) fn dump(&self, out: &mut String) {
        for a in &self.areas {
            let r = a.sample.offset(self.bounds.l, self.bounds.t);
            let _ = writeln!(out, "snap {} {},{},{},{} {}", self.win.0, r.l, r.t, r.r, r.b, a.enabled);
        }
    }

    fn draw(&mut self, th: Theme) {
        let c = &mut self.canvas;
        let all = Rect::new(0, 0, c.w, c.h);
        let dpi = c.dpi;
        let s = |v| scale(v, dpi);
        let inset = |r: Rect, n| Rect::new(r.l + n, r.t + n, r.r - n, r.b - n);
        c.fill(all, 0, 0, th.line);
        c.fill(inset(all, 1), s(10), s(10), th.tab);
        for (i, area) in self.areas.iter().enumerate() {
            let r = inset(area.sample, s(2));
            let hot = self.hot == Some(i);
            let line = if hot {
                th.accent
            } else if area.enabled {
                th.dim
            } else {
                th.line
            };
            c.fill(r, s(5), s(5), line);
            let fill = if hot {
                th.accent
            } else if area.enabled {
                gfx::mix(th.tab, th.dim, 48)
            } else {
                th.tab
            };
            c.fill(inset(r, 1), s(4), s(4), fill);
        }
        let edit = Rect::new(s(6), all.b - s(33), all.r - s(6), all.b - s(4));
        c.fill(edit, s(5), s(5), if self.hot == Some(self.areas.len()) { th.hover } else { th.bar });
        c.text(tr!("zones.title"), edit, Face::Strong, Align::Center, th.text);
        c.present(self.win, None, all, s(10), s(10));
    }
}

/// A temporary, resizable top-level window gives Windows a real maximize hit target.
/// Never change the styles or message procedures of the user's applications.
#[derive(Debug)]
pub(super) struct Native {
    win: Win,
    gid: u32,
    active: Win,
    anchor: Rect,
    work: Rect,
    started: Instant,
}

impl Drop for Native {
    fn drop(&mut self) {
        // SAFETY: created and destroyed only on our UI thread.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
pub(super) unsafe extern "system" fn native_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HTMAXBUTTON, MINMAXINFO, WM_GETMINMAXINFO, WM_NCCALCSIZE, WM_NCHITTEST, WM_NCLBUTTONDOWN,
    };
    match m {
        WM_NCCALCSIZE => return 0,
        WM_GETMINMAXINFO => {
            // SAFETY: Windows passes a writable MINMAXINFO for the duration of this message.
            let limits = unsafe { &mut *(l as *mut MINMAXINFO) };
            limits.ptMinTrackSize.x = 1;
            limits.ptMinTrackSize.y = 1;
            return 0;
        }
        WM_NCHITTEST => return HTMAXBUTTON as LRESULT,
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_NCLBUTTONDOWN if w == HTMAXBUTTON as usize => {
            dispatch(Event::NativePress(Win::from_hwnd(h), low(l)));
            return 0;
        }
        WM_CLOSE => {
            // SAFETY: the timer drops the hidden window. Keep ownership with Native.
            unsafe { ShowWindow(h, SW_HIDE) };
            return 0;
        }
        _ => {}
    }
    // SAFETY: pass the original non-client hover messages to Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

impl Native {
    fn new(gr: &Group, anchor: Rect, work: Rect) -> Option<Self> {
        use windows_sys::Win32::UI::WindowsAndMessaging::{LWA_ALPHA, SetLayeredWindowAttributes, WS_OVERLAPPEDWINDOW};
        let class = wide("TabSpaceNativeSnap");
        let title = wide("TabSpace");
        // SAFETY: registered class, live strings and no borrowed window data.
        let h = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                anchor.l,
                anchor.t,
                anchor.w(),
                anchor.h(),
                ptr::null_mut(),
                ptr::null_mut(),
                GetModuleHandleW(ptr::null()),
                ptr::null(),
            )
        };
        if h.is_null() {
            return None;
        }
        let win = Win::from_hwnd(h);
        let proxy = Self { win, gid: gr.id, active: gr.tabs.active(), anchor, work, started: Instant::now() };
        // Zero alpha passes input through. One keeps the hit target without obscuring the caption.
        // SAFETY: our own layered window. Never activate it on hover.
        unsafe {
            if SetLayeredWindowAttributes(h, 0, 1, LWA_ALPHA) == 0 || win.rect() != Some(anchor) {
                return None;
            }
            win.place_own(anchor, ZOrder::Above(gr.bar));
            ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        (win.visible()
            && win.rect() == Some(anchor)
            && win::top_at(anchor.l + anchor.w() / 2, anchor.t + anchor.h() / 2, &[]) == Some(win))
        .then_some(proxy)
    }
}

/// Reject intermediate moves, stale monitor coordinates and undersized zones.
fn accepted_zone(work: Rect, target: Rect, edge: Edge, minimum: (i32, i32)) -> Option<Rect> {
    let cell = edge.inner(target);
    (work.covers(target) && cell.w() >= minimum.0 && cell.h() >= minimum.1).then_some(cell)
}

impl App {
    fn apply_zone(&mut self, g: usize, target: Rect) {
        let gr = &self.groups[g];
        let m = gr.monitor();
        let Some(cell) = accepted_zone(m.work, target, gr.stance.edge(m.dpi), self.snap_minimum(g)) else { return };
        let before = Home::of(gr).own();
        self.put(g, cell);
        self.groups[g].docked = Some(Docked { cell, before });
        self.save_session();
    }

    fn native_group(&self, n: &Native) -> Option<usize> {
        let g = self.index(n.gid)?;
        let gr = &self.groups[g];
        (self.snap_ready(g)
            && gr.tabs.active() == n.active
            && gr.monitor().work == n.work
            && self.snap_anchor(g) == Some(n.anchor))
        .then_some(g)
    }

    pub(super) fn native_press(&mut self, win: Win, (x, y): (i32, i32)) {
        let Some(n) = self.native_snap.as_ref().filter(|n| n.win == win) else { return };
        let group = self.native_group(n).filter(|_| n.anchor.contains(x, y));
        self.native_snap = None;
        // The real bar receives the release and checks both the group and the button.
        if let Some(g) = group {
            self.caption_press = Some((self.groups[g].id, Caption::Maximize));
        }
    }

    fn poll_native(&mut self, n: Native, x: i32, y: i32) {
        let Some(g) = self.native_group(&n) else { return };
        if !n.win.visible() || n.win.cloaked() || n.win.zoomed() {
            return;
        }
        if n.win.arranged() {
            let target = n.win.visible_rect();
            drop(n);
            if let Some(target) = target {
                self.apply_zone(g, target);
            }
            return;
        }
        let a = n.anchor;
        let dpi = self.groups[g].monitor().dpi;
        let s = |v| scale(v, dpi);
        // Allow travel from the button into the shell flyout, including above a bottom bar.
        let nearby = Rect::new(a.l - s(480), a.t - s(420), a.r + s(480), a.b + s(420));
        if !nearby.contains(x, y) || n.started.elapsed() > Duration::from_secs(15) || n.win.rect() != Some(a) {
            return;
        }
        self.native_snap = Some(n);
        self.arm_shared(Shared::Snap, 40);
    }

    fn snap_ready(&self, g: usize) -> bool {
        let gr = &self.groups[g];
        !self.menu_open
            && self.drag.is_none()
            && self.overview.is_none()
            && self.rename.is_none()
            && self.palette.is_none()
            && self.switcher.is_none()
            && self.picker.is_none()
            && gr.bar_shown
            && !gr.away
            && !gr.minimized
            && !gr.fullscreen
            && !gr.interactive
            && !gr.folded()
            && gr.bar.visible()
            && !gr.bar.cloaked()
            && !win::windows_key_down()
            && gr.tabs.active().resizable()
            && !self.reg.rigid(gr.tabs.active())
    }

    fn snap_anchor(&self, g: usize) -> Option<Rect> {
        let gr = &self.groups[g];
        let at = gr.bar.rect()?;
        gr.layout().caption.into_iter().find(|(k, _)| *k == Caption::Maximize).map(|(_, r)| r.offset(at.l, at.t))
    }

    pub(super) fn snap_timer(&mut self) {
        // SAFETY: read the current state without taking a key away from another application.
        let escape = unsafe { GetAsyncKeyState(VK_ESCAPE.into()) } < 0;
        let Some((x, y)) = win::pointer().filter(|_| !escape) else {
            self.snap = None;
            self.native_snap = None;
            return;
        };
        if let Some(n) = self.native_snap.take() {
            self.poll_native(n, x, y);
            return;
        }
        if let Some(f) = &self.snap {
            let staying = self.index(f.gid).is_some_and(|g| {
                self.snap_ready(g)
                    && self.groups[g].tabs.active() == f.active
                    && self.groups[g].monitor().work == f.work
                    && self.snap_anchor(g) == Some(f.anchor)
            });
            if !staying || !(f.bounds.contains(x, y) || f.anchor.contains(x, y)) {
                self.snap = None;
                return;
            }
            self.arm_shared(Shared::Snap, 80);
            return;
        }
        if win::mouse_held() {
            return;
        }
        let Some(g) = self.groups.iter().position(|gr| {
            gr.hover == Some(Hit::Caption(Caption::Maximize)) && gr.bar.rect().is_some_and(|r| r.contains(x, y))
        }) else {
            return;
        };
        if !self.snap_ready(g) {
            return;
        }
        let Some(anchor) = self.snap_anchor(g).filter(|r| r.contains(x, y)) else { return };
        let gr = &self.groups[g];
        if win::top_at(x, y, &[]) != Some(gr.bar) {
            return;
        }
        let m = gr.monitor();
        if self.settings.use_native_snap(win::shift_held())
            && let Some(n) = Native::new(gr, anchor, m.work)
        {
            self.native_snap = Some(n);
            self.arm_shared(Shared::Snap, 40);
            return;
        }
        let bounds = popup(anchor, m.work, m.dpi, self.settings.layouts.len());
        let least = self.snap_minimum(g);
        let areas = choices(bounds, m.work, m.dpi, gr.stance.edge(m.dpi), least, &self.settings.layouts);
        let Some(canvas) = Canvas::try_new(bounds.w(), bounds.h(), m.dpi) else { return };
        let win = create_window("TabSpaceSnap", WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE);
        if win.hwnd().is_null() {
            return;
        }
        let mut f = Flyout {
            win,
            gid: gr.id,
            active: gr.tabs.active(),
            bounds,
            anchor,
            work: m.work,
            canvas,
            areas,
            hot: None,
            pressed: None,
            preview: None,
        };
        win.place_own(bounds, ZOrder::Front);
        f.draw(self.theme);
        // SAFETY: this is our popup. Hover never takes focus from the active tab.
        unsafe { ShowWindow(win.hwnd(), SW_SHOWNOACTIVATE) };
        self.snap = Some(f);
        self.arm_shared(Shared::Snap, 80);
    }

    pub(super) fn on_snap(&mut self, msg: u32, x: i32, y: i32) {
        let Some(f) = &mut self.snap else { return };
        let hit = f
            .areas
            .iter()
            .position(|a| a.enabled && a.sample.contains(x, y))
            .or_else(|| (y >= f.canvas.h - scale(33, f.canvas.dpi)).then_some(f.areas.len()));
        match msg {
            WM_MOUSEMOVE | WM_MOUSELEAVE => {
                if msg == WM_MOUSEMOVE {
                    bar::track_leave(f.win);
                }
                let hit = if msg == WM_MOUSELEAVE {
                    f.pressed = None;
                    None
                } else {
                    hit
                };
                if hit == f.hot {
                    return;
                }
                f.hot = hit;
                f.preview =
                    hit.and_then(|i| f.areas.get(i)).map(|a| dock::Preview::new(a.target, ZOrder::Below(f.win)));
                f.draw(self.theme);
            }
            WM_LBUTTONDOWN => f.pressed = hit,
            WM_LBUTTONUP => {
                let Some(i) = hit.filter(|_| hit == f.pressed.take()) else { return };
                if i == f.areas.len() {
                    self.snap = None;
                    self.open_manager(pages::Page::Layouts);
                    return;
                }
                let (gid, w, work, anchor, target) = (f.gid, f.active, f.work, f.anchor, f.areas[i].target);
                self.snap = None;
                self.sweep();
                let Some(g) = self.index(gid) else { return };
                let gr = &self.groups[g];
                let m = gr.monitor();
                if gr.tabs.active() != w || !self.snap_ready(g) || m.work != work || self.snap_anchor(g) != Some(anchor)
                {
                    return;
                }
                self.apply_zone(g, target);
            }
            WM_RBUTTONUP => self.snap = None,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_zones_reserve_the_bar_and_reject_invalid_group_sizes() {
        let work = Rect::new(-1600, 0, 0, 900);
        let zone = Rect::new(-1600, 0, -800, 900);
        for side in [Side::Top, Side::Left, Side::Right, Side::Bottom] {
            let edge = Edge { side, thick: 36 };
            let cell = accepted_zone(work, zone, edge, (600, 400)).unwrap();
            assert_eq!(edge.outer(cell), zone);
            assert_eq!(accepted_zone(work, zone.offset(-1, 0), edge, (600, 400)), None);
            assert_eq!(accepted_zone(work, zone, edge, (801, 600)), None);
        }
    }

    #[test]
    fn every_layout_tiles_the_work_area_exactly() {
        let work = Rect::new(-1919, -25, 0, 1016);
        for layout in LAYOUTS {
            let cells: Vec<_> = layout.iter().map(|&tile| zone(work, tile)).collect();
            for (i, r) in cells.iter().enumerate() {
                assert!(work.covers(*r));
                for q in &cells[..i] {
                    assert!(q.r <= r.l || r.r <= q.l || q.b <= r.t || r.b <= q.t);
                }
            }
            assert_eq!(cells.iter().map(|c| c.w() * c.h()).sum::<i32>(), work.w() * work.h());
        }
    }
    #[test]
    fn popup_and_targets_stay_on_screen_and_respect_minimum_sizes() {
        let work = Rect::new(-1920, 0, 0, 1040);
        for dpi in [96, 120, 144, 192] {
            for y in [0, 1000] {
                let b = popup(Rect::new(-96, y, -48, y + 40), work, dpi, 1);
                assert!(work.covers(b));
                let edge = Edge { side: Side::Top, thick: scale(36, dpi) };
                let cells = choices(b, work, dpi, edge, (800, 500), &[Layout::parse("0:x:18").unwrap()]);
                assert_eq!(cells[0].target.w(), 576);
                assert_eq!(cells[1].target.w(), 1344);
                assert!(cells.iter().any(|c| c.enabled));
                assert!(cells.iter().any(|c| !c.enabled));
                for c in cells {
                    assert!(Rect::new(0, 0, b.w(), b.h()).covers(c.sample));
                    let r = edge.inner(c.target);
                    assert_eq!(c.enabled, r.w() >= 800 && r.h() >= 500);
                }
            }
        }
    }
}
