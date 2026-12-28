//! What the images composed by DWM can show, state by state, read on the screen itself.

use super::compare::pixel;
use super::spaces::Desktops;
use super::*;
use windows_sys::Win32::Foundation::{RECT, SIZE};
use windows_sys::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE, DwmQueryThumbnailSourceSize,
    DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WDA_EXCLUDEFROMCAPTURE, WDA_MONITOR, WDA_NONE, WM_APP, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

pub const FREEZE: u32 = WM_APP + 7;
pub const COLOR: u32 = WM_APP + 8;
const PROTECT: u32 = WM_APP + 9;
/// Place of the image on the screen.
const AT: Rect = Rect::new(1300, 120, 1700, 420);

/// Window of the bench where DWM draws the images.
pub struct Host(Win);

impl Host {
    pub fn new() -> Self {
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let null = std::ptr::null_mut();
        // SAFETY: class of Windows, zero-terminated; no pointer is kept.
        Self(Win::from_hwnd(unsafe {
            let class = win::wide("STATIC");
            let (name, style) = (class.as_ptr(), WS_POPUP | WS_VISIBLE);
            CreateWindowExW(ex, name, std::ptr::null(), style, AT.l, AT.t, AT.w(), AT.h(), null, null, null, null)
        }))
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        // SAFETY: window created by this thread.
        unsafe { DestroyWindow(self.0.hwnd()) };
    }
}

pub struct Seen {
    size: (i32, i32),
    /// Milliseconds before the expected color was on screen, `None` if it never came.
    pub after: Option<f64>,
}

/// Registers an image of `w` as an overview would, and waits for `color` in its middle.
pub fn look(host: &Host, w: Win, color: u32) -> Seen {
    let (mut id, mut size, t) = (0isize, SIZE::default(), Instant::now());
    // SAFETY: windows alive during the calls, structures complete; the image is given back below.
    unsafe {
        if DwmRegisterThumbnail(host.0.hwnd(), w.hwnd(), &mut id) < 0 {
            return Seen { size: (-1, -1), after: None };
        }
        DwmQueryThumbnailSourceSize(id, &mut size);
        let p = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE,
            rcDestination: RECT { left: 0, top: 0, right: AT.w(), bottom: AT.h() },
            fVisible: 1,
            ..Default::default()
        };
        DwmUpdateThumbnailProperties(id, &p);
    }
    let mut after = None;
    while after.is_none() && t.elapsed().as_millis() < 500 {
        after = (pixel((AT.l + AT.r) / 2, (AT.t + AT.b) / 2) == color).then(|| t.elapsed().as_secs_f64() * 1000.0);
    }
    // SAFETY: registered above.
    unsafe { DwmUnregisterThumbnail(id) };
    Seen { size: (size.cx, size.cy), after }
}

pub fn tell(w: &TestWindow, message: u32, value: u32) {
    // SAFETY: message understood by our own test windows only.
    unsafe { PostMessageW(w.win.hwnd(), message, value as usize, 0) };
}

pub fn states() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("19")?;
    let host = Host::new();
    let paint = |w: &TestWindow, color: u32| {
        tell(w, COLOR, color);
        pause(80);
    };
    let report = |state: &str, w: Win, color: u32| {
        let s = look(&host, w, color);
        let shown = s.after.map_or("not shown".to_owned(), |ms| format!("shown in {ms:.0} ms"));
        println!("    {state}: {shown}, source {} x {}", s.size.0, s.size.1);
        s.after.is_some()
    };
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    paint(&a, 0x30_60c0);
    ensure!(report("visible", a.win, 0x30_60c0), "even a visible window has no image");
    let cover = TestWindow::new("Cover", (100, 120, 1000, 760), &[]);
    report("covered", a.win, 0x30_60c0);
    paint(&a, 0x90_3020);
    report("covered, content changed since", a.win, 0x90_3020);
    a.win.show_async(SW_MINIMIZE);
    ensure!(until(|| a.win.minimized()), "not minimized");
    pause(500);
    report("minimized", a.win, 0x90_3020);
    a.win.show_async(SW_RESTORE);
    pause(500);
    drop(cover);

    // Inactive tab of a group, then the same on another desktop.
    let s = trio()?;
    paint(&s.b, 0x20_9040);
    report("inactive tab", s.b.win, 0x20_9040);
    order(&format!("space {} id {there:x}", s.a.win.0));
    ensure!(until(|| s.b.win.cloaked() && s.a.win.cloaked()), "group not moved");
    pause(400);
    report("inactive tab, other desktop", s.b.win, 0x20_9040);
    paint(&s.b, 0xa0_a020);
    report("other desktop, content changed since", s.b.win, 0xa0_a020);
    s.b.win.show_async(SW_MINIMIZE);
    pause(600);
    report("other desktop, minimized", s.b.win, 0xa0_a020);
    drop(s);
    // Never on screen before its image is asked for: opened over there.
    desks.go(there)?;
    let far = TestWindow::new("Far", (200, 240, 700, 460), &[]);
    paint(&far, 0x40_40d0);
    desks.go(desks.home())?;
    pause(300);
    report("opened on the other desktop", far.win, 0x40_40d0);

    raise(a.win);
    paint(&a, 0x30_60c0);
    tell(&a, FREEZE, 7000);
    pause(200);
    report("frozen", a.win, 0x30_60c0);
    pause(5200);
    println!("    Windows calls it frozen: {}", a.win.hung());
    report("frozen for 5 s", a.win, 0x30_60c0);
    pause(2500);
    for (name, how) in [("shown on a monitor only", WDA_MONITOR), ("left out of captures", WDA_EXCLUDEFROMCAPTURE)] {
        tell(&a, PROTECT, how);
        pause(200);
        report(name, a.win, 0x30_60c0);
    }
    tell(&a, PROTECT, WDA_NONE);
    drop(far);
    desks.restore()
}
