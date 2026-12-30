//! Animate only DWM pictures. The applications receive their final positions once.
use super::*;
use overview_view::Shot;
use windows_sys::Win32::UI::WindowsAndMessaging::{LWA_ALPHA, SetLayeredWindowAttributes, WS_EX_TRANSPARENT};

#[derive(Debug)]
pub(super) struct Exchange {
    win: Win,
    gid: u32,
    frame: Rect,
    images: Vec<(Shot, Rect, Rect)>,
    start: Instant,
}

impl Drop for Exchange {
    fn drop(&mut self) {
        self.images.clear();
        // SAFETY: this overlay belongs to the UI thread, and no thumbnails still refer to it.
        unsafe {
            DestroyWindow(self.win.hwnd());
        }
    }
}

fn between(a: Rect, b: Rect, t: f64) -> Rect {
    let f = t * t * (3.0 - 2.0 * t);
    let at = |x: i32, y: i32| x + ((y - x) as f64 * f).round() as i32;
    Rect::new(at(a.l, b.l), at(a.t, b.t), at(a.r, b.r), at(a.b, b.b))
}

impl Exchange {
    fn draw(&mut self, t: f64) {
        for (shot, from, to) in &mut self.images {
            shot.at = between(*from, *to, t);
            shot.show(255);
        }
    }
}

impl App {
    pub(super) fn animate_swap(&mut self, g: usize, old: Vec<(Win, Rect)>) {
        self.exchange = None;
        let gr = &self.groups[g];
        if !self.settings.animations
            || !overview::windows_animates()
            || gr.away
            || gr.minimized
            || self.overview.is_some()
            || !gr.bar_shown
            || gr.bar.cloaked()
            || old.is_empty()
            || gr.split.as_ref().is_none_or(|s| s.is_expanded())
        {
            return;
        }
        let frame = gr.frame;
        if old.iter().any(|(_, r)| !frame.covers(*r)) {
            return;
        }
        let Some(mut canvas) = Canvas::try_new(frame.w(), frame.h(), gr.monitor().dpi) else { return };
        let win =
            create_window("TabSpaceDock", WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE);
        if win.hwnd().is_null() {
            return;
        }
        let mut fx = Exchange { win, gid: gr.id, frame, images: Vec::new(), start: Instant::now() };
        for (w, r) in old {
            let Some(shot) = Shot::new(win, w) else {
                return;
            };
            fx.images.push((shot, r.offset(-frame.l, -frame.t), gr.slot(w).offset(-frame.l, -frame.t)));
        }
        let all = Rect::new(0, 0, frame.w(), frame.h());
        canvas.fill(all, 0, 0, self.bar_theme(g).bar);
        win.place_own(frame, ZOrder::Above(gr.bar));
        fx.draw(0.0);
        // SAFETY: a private click-through window. It cannot activate or capture the mouse.
        unsafe {
            if SetLayeredWindowAttributes(win.hwnd(), 0, 255, LWA_ALPHA) == 0 {
                return;
            }
            ShowWindow(win.hwnd(), SW_SHOWNOACTIVATE);
            windows_sys::Win32::Graphics::Gdi::UpdateWindow(win.hwnd());
        }
        canvas.copy_to(win);
        self.exchange = Some(fx);
        self.arm_shared(Shared::Exchange, 16);
    }

    pub(super) fn advance_exchange(&mut self) {
        let Some(mut fx) = self.exchange.take() else { return };
        let t = fx.start.elapsed().as_secs_f64() / 0.18;
        if t >= 1.0 || self.drag.is_some() || self.overview.is_some() {
            return;
        }
        let Some(g) = self.index(fx.gid) else { return };
        let gr = &self.groups[g];
        if gr.frame != fx.frame
            || !gr.bar_shown
            || gr.away
            || gr.minimized
            || fx.images.iter().any(|(s, _, to)| !gr.shows(s.of) || gr.slot(s.of) != to.offset(fx.frame.l, fx.frame.t))
        {
            return;
        }
        fx.draw(t);
        self.exchange = Some(fx);
        self.arm_shared(Shared::Exchange, 16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pictures_meet_halfway_and_stop_at_exact_boundaries() {
        let a = Rect::new(0, 0, 300, 600);
        let b = Rect::new(310, 0, 1000, 600);
        assert_eq!(between(a, b, 0.0), a);
        assert_eq!(between(a, b, 0.5), between(b, a, 0.5));
        assert_eq!(between(a, b, 1.0), b);
    }
}
