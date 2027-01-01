//! Edges of the screen, for a group dragged by its bar: maximized at the top, half of the screen on the sides.
//!
//! Dragged by its title bar, a window is snapped by Windows itself. Windows does not offer this to a window moved by
//! another program: here TabSpace finds the edge, shows the place, then asks for a real maximized state or gives the
//! size. Snap layouts and Snap Assist remain those of Windows, with the title bar and with Win+arrows.

use super::panes::Lead;
use super::*;
use crate::model::geom::Dock;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    LWA_ALPHA, SPI_GETDOCKMOVING, SPI_GETWINARRANGING, SW_SHOWMAXIMIZED, SetLayeredWindowAttributes,
    SystemParametersInfoW, WS_EX_TRANSPARENT,
};

/// Where the released group must get to before its other windows come back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Goal {
    /// Last place asked by `steer`.
    Pointer,
    Frame(Rect),
    Maximized,
}

/// Group released by the user, on its way.
#[derive(Debug, Clone, Copy)]
pub(super) struct Landing {
    pub since: Instant,
    pub goal: Goal,
    /// Times its size was asked again.
    pub again: u8,
}

/// Group just arrived. Its application may still change its size, late, for the density of the screen it left.
#[derive(Debug, Clone, Copy)]
pub(super) struct Landed {
    pub win: Win,
    pub frame: Rect,
    pub at: Instant,
    /// Times its size was asked again.
    pub again: u8,
}

/// Group put on a half of the screen by its bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Docked {
    pub cell: Rect,
    /// Frame it had before, given back when it is pulled away.
    pub before: Rect,
}

/// State of a group when its bar was pressed, to come back to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Home {
    frame: Rect,
    maximized: Option<Maximized>,
    docked: Option<Docked>,
}

impl Home {
    pub fn of(g: &Group) -> Self {
        let docked = g.docked.filter(|d| d.cell.close_to(g.frame, 2));
        Self { frame: g.frame, maximized: g.maximized, docked }
    }
    /// Frame the group has when it is neither maximized nor on a half of the screen.
    pub(super) fn own(&self) -> Rect {
        self.maximized.map(|m| m.before).or(self.docked.map(|d| d.before)).unwrap_or(self.frame)
    }
    fn stretched(&self) -> bool {
        self.maximized.is_some() || self.docked.is_some()
    }
}

/// Place announced before the release, removed from the screen with its value.
#[derive(Debug)]
pub(super) struct Preview {
    win: Win,
    place: Rect,
}

impl Drop for Preview {
    fn drop(&mut self) {
        // SAFETY: window created by `Preview::new`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Preview {
    pub const fn win(&self) -> Win {
        self.win
    }
    pub(super) fn new(place: Rect, order: ZOrder) -> Self {
        let win =
            create_window("TabSpaceDock", WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT);
        // SAFETY: window of this thread, attribute of the announced size.
        unsafe {
            let round = DWMWCP_ROUND;
            DwmSetWindowAttribute(win.hwnd(), DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const round).cast(), 4);
            SetLayeredWindowAttributes(win.hwnd(), 0, 80, LWA_ALPHA);
            win.place_own(place, order);
            ShowWindow(win.hwnd(), SW_SHOWNOACTIVATE);
        }
        Self { win, place }
    }
}

/// True if the user lets Windows snap the windows dragged to an edge.
fn snapping_wanted() -> bool {
    [SPI_GETWINARRANGING, SPI_GETDOCKMOVING].into_iter().all(|what| {
        let mut on = 1i32;
        // SAFETY: both settings are written in a BOOL.
        unsafe { SystemParametersInfoW(what, 0, (&raw mut on).cast(), 0) };
        on != 0
    })
}

impl App {
    /// Place offered to group `g`, dragged by its bar, with the pointer at `at`.
    pub(super) fn dock_at(&self, g: usize, at: (i32, i32)) -> Option<(Dock, Monitor)> {
        let m = Monitor::at_point(at.0, at.1);
        let all = Monitor::all();
        let dock = Dock::at(at, m.full, |x, y| all.iter().any(|s| s.contains(x, y)))?;
        (self.groups[g].tabs.active().resizable() && snapping_wanted()).then_some((dock, m))
    }

    /// Shows where the group would go, or nothing any more.
    pub(super) fn preview_dock(&mut self, g: usize, to: Option<(Dock, Monitor)>) {
        const GAP: i32 = 8;
        let place = to.map(|(d, m)| {
            let (c, gap) = (d.cell(m.work), scale(GAP, m.dpi));
            Rect::new(c.l + gap, c.t + gap, c.r - gap, c.b - gap)
        });
        if self.dock.as_ref().map(|d| d.place) != place {
            self.dock = place.map(|p| Preview::new(p, ZOrder::Below(self.groups[g].bar)));
        }
    }

    /// Shows the place that a tab of group `g` would take inside it, or nothing any more.
    pub(super) fn preview_pane(&mut self, g: usize, place: Option<Rect>) {
        if self.dock.as_ref().map(|d| d.place) != place {
            self.dock = place.map(|p| Preview::new(p, ZOrder::Above(self.groups[g].tabs.active())));
        }
    }

    /// A group starts being dragged by its bar. Maximized or docked, it takes its own size back, hanging from the
    /// pointer by the same part of the bar. Gives its frame from now on.
    pub(super) fn lift(&mut self, g: usize, pressed: (i32, i32), at: (i32, i32), home: &Home) -> Rect {
        let frame = home.frame;
        if !home.stretched() {
            return frame;
        }
        let (own, m) = (self.freed(g, home.own()), Monitor::at_point(at.0, at.1));
        let gr = &mut self.groups[g];
        let to = gr.stance.edge(m.dpi).hang(frame, pressed, (own.w(), own.h()), at, m.work);
        let active = gr.tabs.active();
        gr.docked = None;
        gr.frame = to;
        let owner = gr.maximized.take().and_then(|x| x.owner).filter(|o| o.zoomed());
        if owner == Some(active) {
            gr.unzooming = Some(active);
            gr.regains = Some((to.w(), to.h()));
            self.reg.unzoom(active);
        } else {
            // The maximized window is behind, out of sight: `align` restores it at the end. Now, it would show.
            active.place(gr.slot(active), ZOrder::Keep);
        }
        to
    }

    /// The group was released on an edge.
    pub(super) fn dock(&mut self, gid: u32, (dock, m): (Dock, Monitor), home: &Home) {
        let Some(g) = self.index(gid).filter(|&g| self.groups[g].interactive) else { return };
        let before = home.own();
        match dock {
            Dock::Full => self.fill(g, m, before),
            Dock::Left | Dock::Right => {
                let cell = self.groups[g].stance.edge(m.dpi).inner(dock.cell(m.work));
                self.groups[g].docked = Some(Docked { cell, before });
                self.head_for(g, cell);
            }
        }
    }

    /// Escape: everything goes back to how it was when the bar was pressed.
    pub(super) fn go_home(&mut self, gid: u32, home: &Home) {
        let Some(g) = self.index(gid).filter(|&g| self.groups[g].interactive) else { return };
        let active = self.groups[g].tabs.active();
        if let Some(x) = home.maximized.filter(|x| x.owner.is_none_or(|o| o == active || !o.zoomed())) {
            return self.fill(g, Monitor::at_rect(home.frame), x.before);
        }
        self.groups[g].maximized = home.maximized;
        self.groups[g].docked = home.docked;
        self.head_for(g, home.frame);
    }

    /// Maximizes the active window, as its own button would, on screen `m`.
    pub(super) fn fill(&mut self, g: usize, m: Monitor, before: Rect) {
        let active = self.groups[g].tabs.active();
        self.groups[g].regains = None;
        if self.groups[g].split.is_some() {
            // Windows maximizes one window at a time: here the group takes the whole screen by itself.
            self.groups[g].maximized = Some(Maximized { owner: None, before });
            let full = self.groups[g].stance.edge(m.dpi).inner(m.work);
            return self.head_for(g, full);
        }
        // Windows maximizes a window on the screen that shows most of it.
        if active.visible_rect().is_none_or(|v| Monitor::at_rect(v).full != m.full) {
            active.place(bring_into(before, m.work), ZOrder::Keep);
        }
        active.show_async(SW_SHOWMAXIMIZED);
        self.groups[g].settled = before;
        self.release_to(g, Goal::Maximized);
    }

    fn head_for(&mut self, g: usize, frame: Rect) {
        if self.groups[g].split.is_some() {
            self.groups[g].frame = frame;
            self.carry_on(g, Lead::Pointer);
            return self.release_to(g, Goal::Pointer);
        }
        self.groups[g].tabs.active().place(frame, ZOrder::Keep);
        self.release_to(g, Goal::Frame(frame));
    }

    pub(super) fn release_to(&mut self, g: usize, goal: Goal) {
        if goal != Goal::Pointer {
            self.steer = None;
        }
        self.groups[g].interactive = false;
        self.groups[g].landing = Some(Landing { since: Instant::now(), goal, again: 0 });
        self.land(g);
    }

    /// End of a drag by the title bar. Windows knows nothing of a group docked by its bar: the size it had before is
    /// given back here. True if that is under way.
    pub(super) fn undocked_by_title(&mut self, g: usize, w: Win) -> bool {
        let gr = &mut self.groups[g];
        // A split group that fills the screen is unknown to Windows as well.
        let filled = gr.maximized.filter(|x| gr.split.is_some() && x.owner.is_none());
        let filled = filled.zip(gr.grip.as_ref()).map(|(x, grip)| Docked { cell: grip.frame, before: x.before });
        let Some(d) = gr.docked.take().or(filled) else { return false };
        let cell = gr.slot_in(w, d.cell);
        let Some(v) = w.visible_rect().filter(|v| !w.zoomed() && !w.arranged() && drag::moved(cell, *v)) else {
            return false;
        };
        let v = if gr.split.is_some() { gr.frame } else { v };
        if gr.split.is_some() {
            (gr.maximized, gr.grip) = (None, None);
        }
        let d = Docked { before: self.freed(g, d.before), ..d };
        let at = win::cursor();
        let grip = i64::from(at.0 - v.l) * i64::from(d.before.w()) / i64::from(v.w().max(1));
        let m = Monitor::at_point(at.0, at.1);
        self.head_for(g, under_pointer(at, (d.before.w(), d.before.h()), (grip as i32, at.1 - v.t), m.work));
        true
    }
}
