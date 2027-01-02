//! Prototype of a split group: how can several windows of different programs be seen moving as one?
//!
//! Outside TabSpace on purpose, so that only the method differs (docs/research/split-view.md). Two or three test
//! windows stand side by side before a green backdrop. A place that changes every 4 ms plays the pointer, and each
//! [`Way`] tries to follow it. One row of the screen is read at each composed frame: at rest, the windows cover a known
//! width; wider or narrower, a window is ahead of another.
//!
//! `BENCH_WAY` picks one way, `BENCH_COUNT` 2 or 3 windows, `BENCH_SLOW` options for the last window, `BENCH_HANG` freezes
//! it for so many milliseconds, `BENCH_WINDOWS` uses windows opened on purpose, `BENCH_SEAM` moves the separator instead
//! of the group.

use super::*;
use std::sync::{Barrier, Condvar};
use tabspace::model::geom::Margins;
use tabspace::platform::carrier::{Carrier, Told};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_RECTSOURCE, DWM_TNP_VISIBLE, DwmFlush,
    DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties,
};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDC, HDC, ReleaseDC, SRCCOPY, SelectObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, SWP_ASYNCWINDOWPOS, SWP_NOSENDCHANGING, SWP_NOZORDER,
    WM_APP, WS_EX_TOPMOST,
};

/// Space between two panes, where the separator will be.
const GAP: i32 = 8;
const LENGTH: f64 = 4.0;

/// One row of the screen, read through GDI. Used because the duplication of the desktop gives black pictures on some
/// computers. The way [`Way::One`] says what this measure is worth: a single window cannot be apart from itself.
pub struct Glance {
    screen: HDC,
    memory: HDC,
    bitmap: *mut std::ffi::c_void,
    pixels: *const u32,
    at: Rect,
}

impl Glance {
    pub fn open(at: Rect) -> Result<Self, String> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: at.w(),
                biHeight: -at.h(),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: the description is complete, `bits` receives the address of the pixels, freed by `drop`.
        unsafe {
            let screen = GetDC(std::ptr::null_mut());
            let memory = CreateCompatibleDC(screen);
            let bitmap = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                return Err("no picture of the screen".into());
            }
            SelectObject(memory, bitmap);
            Ok(Self { screen, memory, bitmap, pixels: bits.cast(), at })
        }
    }
    pub fn row(&mut self) -> &[u32] {
        // SAFETY: both contexts live as long as `self`; the bitmap holds exactly `at.w() * at.h()` pixels.
        unsafe {
            BitBlt(self.memory, 0, 0, self.at.w(), self.at.h(), self.screen, self.at.l, self.at.t, SRCCOPY);
            std::slice::from_raw_parts(self.pixels, (self.at.w() * self.at.h()) as usize)
        }
    }
    /// First and last pixels that are not backdrop, and the widest stretch of backdrop between them.
    fn span(&mut self) -> Option<(i32, i32, i32)> {
        let left = self.at.l;
        let row = self.row();
        let first = row.iter().position(|&p| !is_backdrop(p))?;
        let last = row.iter().rposition(|&p| !is_backdrop(p))?;
        let (mut hole, mut widest) = (0, 0);
        for &p in &row[first..=last] {
            hole = if is_backdrop(p) { hole + 1 } else { 0 };
            widest = widest.max(hole);
        }
        Some((left + first as i32, left + last as i32 + 1, widest))
    }
}

impl Drop for Glance {
    fn drop(&mut self) {
        // SAFETY: objects made by `open`, given back once.
        unsafe {
            DeleteDC(self.memory);
            DeleteObject(self.bitmap);
            ReleaseDC(std::ptr::null_mut(), self.screen);
        }
    }
}

/// How the windows are brought along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// One window only. What the measure sees when nothing can be apart.
    One,
    /// A request to each window at each move of the pointer, without waiting (A).
    Async,
    /// The same requests in one batch of Windows, `DeferWindowPos` (A).
    Batch,
    /// One request at a time for each window, always for the latest place (B).
    Worker,
    /// The same, and no window starts the next step before the others are done, within a limit (B).
    Pair,
    /// The batch on a thread of its own, left behind if an application freezes: what TabSpace does (A and B).
    Carrier,
    /// Live pictures composed by Windows in a window of our own, the real ones waiting out of the screen (C).
    Picture,
    /// The first window for real, live pictures of the others hung to it (C, for a window dragged by its title bar).
    Lead,
}

const WAYS: [(&str, Way); 8] = [
    ("one", Way::One),
    ("async", Way::Async),
    ("batch", Way::Batch),
    ("worker", Way::Worker),
    ("pair", Way::Pair),
    ("carrier", Way::Carrier),
    ("picture", Way::Picture),
    ("lead", Way::Lead),
];

/// Longest wait for a window that is late, in `Way::Pair`.
const LATE: Duration = Duration::from_millis(60);

/// Window with its invisible borders, read once at rest: read during a movement, they would be wrong.
#[derive(Clone, Copy)]
struct Pane {
    win: Win,
    edge: Margins,
}

fn put(w: Pane, visible: Rect, extra: u32) {
    let r = w.edge.around(visible);
    let flags = SWP_NOACTIVATE | SWP_NOZORDER | extra;
    // SAFETY: window of the bench, or opened on purpose; no pointer.
    unsafe { SetWindowPos(w.win.hwnd(), std::ptr::null_mut(), r.l, r.t, r.w(), r.h(), flags) };
}

/// Latest wanted places, read by the threads that ask for them.
#[derive(Default)]
struct Want {
    /// Number of the step, then the visible place of each window.
    step: Mutex<(u64, Vec<Rect>)>,
    changed: Condvar,
    end: AtomicBool,
    /// Requests sent and not answered yet, and the most there ever was.
    flying: std::sync::atomic::AtomicI32,
    most: std::sync::atomic::AtomicI32,
    asked: std::sync::atomic::AtomicU32,
    /// Longest single call, in microseconds.
    longest: std::sync::atomic::AtomicU64,
}

impl Want {
    fn set(&self, to: &[Rect]) {
        let mut s = self.step.lock().expect("no panic while held");
        *s = (s.0 + 1, to.to_vec());
        self.changed.notify_all();
    }
    /// Waits for a step later than `seen`.
    fn after(&self, seen: u64) -> Option<(u64, Vec<Rect>)> {
        let mut s = self.step.lock().expect("no panic while held");
        while s.0 <= seen {
            if self.end.load(Ordering::Relaxed) {
                return None;
            }
            s = self.changed.wait_timeout(s, Duration::from_millis(20)).expect("no panic while held").0;
        }
        Some(s.clone())
    }
    fn timed(&self, call: impl FnOnce()) {
        let n = self.flying.fetch_add(1, Ordering::Relaxed) + 1;
        self.most.fetch_max(n, Ordering::Relaxed);
        self.asked.fetch_add(1, Ordering::Relaxed);
        let t = Instant::now();
        call();
        self.longest.fetch_max(t.elapsed().as_micros() as u64, Ordering::Relaxed);
        self.flying.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Window of ours that shows live pictures of the panes.
struct Stand {
    win: Win,
    pictures: Vec<isize>,
}

impl Stand {
    /// Must be created, moved and destroyed on one thread.
    fn new(of: &[Pane], over: Rect, inside: &[Rect]) -> Result<Self, String> {
        /// # Safety
        /// Called by Windows only, with the parameters of a message for a window of this class.
        unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
            // SAFETY: arguments passed through unchanged.
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        let name = win::wide("TabSpaceTestStand");
        let none = std::ptr::null_mut();
        // SAFETY: class and window belong to this thread; the pointers live during the calls.
        let win = unsafe {
            let brush = CreateSolidBrush(0x0060_6060);
            let c = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hbrBackground: brush,
                lpszClassName: name.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&c);
            let (n, r) = (name.as_ptr(), over);
            // Asked for later, the front place is refused to a program that is not the active one.
            let ex = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
            Win::from_hwnd(CreateWindowExW(
                ex,
                n,
                n,
                WS_POPUP,
                r.l,
                r.t,
                r.w(),
                r.h(),
                none,
                none,
                none,
                std::ptr::null(),
            ))
        };
        let mut it = Self { win, pictures: Vec::new() };
        for w in of {
            let mut id = 0isize;
            // SAFETY: `id` receives the picture, given back by `drop`.
            if unsafe { DwmRegisterThumbnail(win.hwnd(), w.win.hwnd(), &mut id) } < 0 {
                return Err("no live picture".into());
            }
            it.pictures.push(id);
        }
        it.arrange(of, inside, over);
        // SAFETY: window of this thread, shown just above the real ones.
        unsafe {
            SetWindowPos(
                win.hwnd(),
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        Ok(it)
    }
    /// Shows each window at `inside`, given on the screen, without its invisible borders.
    fn arrange(&self, of: &[Pane], inside: &[Rect], over: Rect) {
        for ((&id, &w), r) in self.pictures.iter().zip(of).zip(inside) {
            let (Some(full), Some(seen)) = (w.win.rect(), w.win.visible_rect()) else { continue };
            let to = r.offset(-over.l, -over.t);
            let from = seen.offset(-full.l, -full.t);
            let raw = |r: Rect| RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
            let p = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
                rcDestination: raw(to),
                rcSource: raw(from),
                opacity: 255,
                fVisible: 1,
                fSourceClientAreaOnly: 0,
            };
            // SAFETY: picture made by `new`, structure complete.
            unsafe { DwmUpdateThumbnailProperties(id, &p) };
        }
    }
    fn pump() {
        let mut m = MSG::default();
        // SAFETY: messages of this thread only.
        unsafe {
            while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                windows_sys::Win32::UI::WindowsAndMessaging::DispatchMessageW(&m);
            }
        }
    }
}

impl Drop for Stand {
    fn drop(&mut self) {
        // SAFETY: made by `new` on this thread, given back once.
        unsafe {
            self.pictures.iter().for_each(|&id| {
                DwmUnregisterThumbnail(id);
            });
            DestroyWindow(self.win.hwnd());
        }
    }
}

fn hull(of: &[Rect]) -> Rect {
    of.iter().skip(1).fold(of[0], |a, b| Rect::new(a.l.min(b.l), a.t.min(b.t), a.r.max(b.r), a.b.max(b.b)))
}

fn flush(times: u32) {
    for _ in 0..times {
        // SAFETY: call without arguments.
        unsafe { DwmFlush() };
    }
}

/// Out of the screen, where the pictures of a window go on living.
fn away(home: &[Rect]) -> i32 {
    let right = Monitor::all().iter().map(|m| m.r).max().unwrap_or(0);
    right + 100 - home[0].l
}

/// Starts the threads that move `wins` after `want`. Each ends with `want.end`, the real windows in the last place.
fn follow(way: Way, wins: &[Pane], home: &[Rect], want: &Arc<Want>) -> Vec<JoinHandle<Result<(), String>>> {
    let (all, home) = (wins.to_vec(), home.to_vec());
    match way {
        Way::Async | Way::Batch => {
            let want = want.clone();
            vec![spawn(move || {
                urgent();
                let mut seen = 1;
                while let Some((step, to)) = want.after(seen) {
                    seen = step;
                    if way == Way::Async {
                        for (&w, &r) in all.iter().zip(&to) {
                            want.timed(|| put(w, r, SWP_ASYNCWINDOWPOS));
                        }
                    } else {
                        // SAFETY: the batch is made and ended here; a null handle stops it.
                        want.timed(|| unsafe {
                            let mut h = BeginDeferWindowPos(all.len() as i32);
                            for (&w, &v) in all.iter().zip(&to) {
                                let (r, none) = (w.edge.around(v), std::ptr::null_mut());
                                let flags = SWP_NOACTIVATE | SWP_NOZORDER;
                                if !h.is_null() {
                                    h = DeferWindowPos(h, w.win.hwnd(), none, r.l, r.t, r.w(), r.h(), flags);
                                }
                            }
                            if !h.is_null() {
                                EndDeferWindowPos(h);
                            }
                        });
                    }
                }
                Ok(())
            })]
        }
        Way::One | Way::Worker => (0..all.len())
            .map(|i| {
                let (want, w) = (want.clone(), all[i]);
                spawn(move || {
                    urgent();
                    let mut seen = 1;
                    while let Some((step, to)) = want.after(seen) {
                        seen = step;
                        want.timed(|| put(w, to[i], SWP_NOSENDCHANGING));
                    }
                    Ok(())
                })
            })
            .collect(),
        Way::Pair => {
            let want = want.clone();
            vec![spawn(move || {
                urgent();
                let lanes: Vec<_> = all
                    .iter()
                    .map(|&w| {
                        let (tx, rx) = channel::<Rect>();
                        let (done, answer) = channel::<()>();
                        let want = want.clone();
                        spawn(move || {
                            urgent();
                            for r in rx {
                                want.timed(|| put(w, r, SWP_NOSENDCHANGING));
                                let _ = done.send(());
                            }
                        });
                        (tx, answer, std::cell::Cell::new(false))
                    })
                    .collect();
                let mut seen = 1;
                while let Some((step, to)) = want.after(seen) {
                    seen = step;
                    // A window still busy with an older step is left out of this one.
                    let mut sent = Vec::new();
                    for (lane, &r) in lanes.iter().zip(&to) {
                        while lane.1.try_recv().is_ok() {
                            lane.2.set(false);
                        }
                        if !lane.2.replace(true) {
                            let _ = lane.0.send(r);
                            sent.push(lane);
                        }
                    }
                    // Only those asked just now: a frozen window makes the others wait once, not at each step.
                    let limit = Instant::now() + LATE;
                    for lane in sent {
                        if lane.1.recv_timeout(limit.saturating_duration_since(Instant::now())).is_ok() {
                            lane.2.set(false);
                        }
                    }
                }
                // The last place, for those left out.
                let to = want.step.lock().expect("no panic while held").1.clone();
                for (lane, &r) in lanes.iter().zip(&to) {
                    let _ = lane.0.send(r);
                }
                Ok(())
            })]
        }
        Way::Carrier => {
            let want = want.clone();
            vec![spawn(move || {
                let carrier = Carrier::start(Told { win: Win(0), message: 0 });
                let mut seen = 1;
                while let Some((step, to)) = want.after(seen) {
                    seen = step;
                    let places = all.iter().zip(&to).map(|(w, &r)| (w.win, w.edge.around(r))).collect();
                    want.timed(|| carrier.aim(places));
                }
                Ok(())
            })]
        }
        Way::Picture => {
            let want = want.clone();
            let ready = Arc::new(Barrier::new(2));
            let seen_ready = ready.clone();
            let t = spawn(move || {
                urgent();
                let over = hull(&home);
                let stand = Stand::new(&all, over, &home);
                flush(2);
                let out = away(&home);
                if stand.is_ok() {
                    all.iter().zip(&home).for_each(|(&w, r)| put(w, r.offset(out, 0), SWP_ASYNCWINDOWPOS));
                }
                seen_ready.wait();
                let stand = stand?;
                let mut seen = 1;
                while let Some((step, to)) = want.after(seen) {
                    seen = step;
                    let over = hull(&to);
                    want.timed(|| stand.win.move_to((over.l, over.t)));
                    if to.iter().zip(&home).any(|(a, b)| a.w() != b.w()) {
                        stand.arrange(&all, &to, over);
                    }
                    Stand::pump();
                }
                // The real windows come back under the pictures, which go once they are there.
                let to = want.step.lock().expect("no panic while held").1.clone();
                all.iter().zip(&to).for_each(|(&w, &r)| put(w, r, SWP_ASYNCWINDOWPOS));
                let t = Instant::now();
                while t.elapsed().as_millis() < 1000
                    && all.iter().zip(&to).any(|(w, &r)| w.win.visible_rect() != Some(r))
                {
                    Stand::pump();
                    pause(2);
                }
                flush(2);
                drop(stand);
                Ok(())
            });
            ready.wait();
            vec![t]
        }
        Way::Lead => {
            let (lead, others) = (all[0], all[1..].to_vec());
            let mut out = follow(Way::Worker, &[lead], &home[..1], want);
            let want = want.clone();
            let ready = Arc::new(Barrier::new(2));
            let seen_ready = ready.clone();
            out.push(spawn(move || {
                urgent();
                let rest = hull(&home[1..]);
                let stand = Stand::new(&others, rest, &home[1..]);
                flush(2);
                let far = away(&home);
                if stand.is_ok() {
                    others.iter().zip(&home[1..]).for_each(|(&w, r)| put(w, r.offset(far, 0), SWP_ASYNCWINDOWPOS));
                }
                seen_ready.wait();
                let stand = stand?;
                let start = lead.win.rect().unwrap_or_default();
                let mut last = start;
                while !want.end.load(Ordering::Relaxed) {
                    let now = lead.win.rect().unwrap_or(last);
                    if now != last {
                        last = now;
                        stand.win.move_to((rest.l + now.l - start.l, rest.t + now.t - start.t));
                    }
                    Stand::pump();
                    pause(1);
                }
                let to = want.step.lock().expect("no panic while held").1.clone();
                others.iter().zip(&to[1..]).for_each(|(&w, &r)| put(w, r, SWP_ASYNCWINDOWPOS));
                let t = Instant::now();
                while t.elapsed().as_millis() < 1000
                    && others.iter().zip(&to[1..]).any(|(w, &r)| w.win.visible_rect() != Some(r))
                {
                    Stand::pump();
                    pause(2);
                }
                flush(2);
                drop(stand);
                Ok(())
            }));
            ready.wait();
            out
        }
    }
}

/// Middle, worst of 95 out of 100, worst.
fn three(v: &mut [f64]) -> String {
    if v.is_empty() {
        return "nothing".into();
    }
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!("{:.0} / {:.0} / {:.0}", at(0.5), at(0.95), at(1.0))
}

fn once(name: &str, way: Way) -> Check {
    let seam = env::var_os("BENCH_SEAM").is_some();
    let count = env::var("BENCH_COUNT").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(2).clamp(1, 4);
    let count = if way == Way::One { 1 } else { count };
    let given: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|h| h.parse().ok().map(Win))
        .filter(|w| w.exists())
        .collect();
    let slow = env::var("BENCH_SLOW").unwrap_or_default();
    let area = Monitor::at_point(0, 0);
    let whole = Rect::new(area.work.l + 310, 230, area.work.l + 1610, 790);
    let each = (whole.w() - GAP * (count - 1)) / count;
    let home: Vec<Rect> = (0..count)
        .map(|i| {
            let l = whole.l + i * (each + GAP);
            Rect::new(l, whole.t, l + each, whole.b)
        })
        .collect();
    let kept = if way == Way::One { 0 } else { given.len() };
    let made: Vec<TestWindow> = (kept as i32..count)
        .map(|i| {
            let r = home[i as usize];
            let flags: Vec<&str> = if i == count - 1 { slow.split_whitespace().collect() } else { Vec::new() };
            TestWindow::new(&format!("Pane{i}"), (r.l, r.t, r.w(), r.h()), &flags)
        })
        .collect();
    let wins: Vec<Win> = given.into_iter().take(kept).chain(made.iter().map(|w| w.win)).take(count as usize).collect();
    wins.iter().zip(&home).for_each(|(w, &r)| w.place(r, ZOrder::Keep));
    pause(200);
    wins.iter().for_each(|&w| raise(w));
    pause(200);
    let _backdrop = Backdrop::behind(lowest(&wins), area.work);
    pause(400);
    let row = Rect::new(area.full.l, whole.t + 90, area.full.r, whole.t + 91);
    let mut glance = Glance::open(row)?;
    let rest = glance.span().ok_or("nothing on the row")?;
    let width = rest.1 - rest.0;
    ensure!((width - whole.w()).abs() <= 6, "not ready: {width} pixels instead of {}", whole.w());
    if let Some(ms) = env::var("BENCH_HANG").ok().and_then(|v| v.parse::<usize>().ok()) {
        // SAFETY: message of our test window, without pointer.
        unsafe { PostMessageW(made.last().ok_or("a test window is needed")?.win.hwnd(), WM_APP + 7, ms, 0) };
        pause(100);
    }

    let want = Arc::new(Want::default());
    *want.step.lock().expect("no panic while held") = (1, home.clone());
    let me = compare::usage(&[std::process::id()]);
    let panes: Vec<Pane> = wins.iter().map(|&win| Pane { win, edge: win.margins() }).collect();
    let threads = follow(way, &panes, &home, &want);
    let trail: Arc<Mutex<Trail>> = Arc::default();
    let start = Instant::now();
    let now = move || start.elapsed().as_secs_f64() * 1000.0;
    let (feed, kept_trail) = (want.clone(), trail.clone());
    let places = home.clone();
    let hand = spawn(move || {
        urgent();
        loop {
            let t = now() / 1000.0;
            if t >= LENGTH {
                break;
            }
            let sweep = |period: f64, reach: f64| (reach * (t / period * std::f64::consts::TAU).sin()) as i32;
            let dx = sweep(1.0, if seam { 150.0 } else { 250.0 });
            let mut to = places.clone();
            if seam && to.len() > 1 {
                (to[0].r, to[1].l) = (to[0].r + dx, to[1].l + dx);
            } else {
                to.iter_mut().for_each(|r| *r = r.offset(dx, 0));
            }
            kept_trail.lock().expect("no panic while held").push((now(), dx, 0));
            feed.set(&to);
            pause(4);
        }
        // Let go somewhere else than at the start.
        let mut to = places.clone();
        if seam && to.len() > 1 {
            (to[0].r, to[1].l) = (to[0].r - 60, to[1].l - 60);
        } else {
            to.iter_mut().for_each(|r| *r = r.offset(-60, 0));
        }
        feed.set(&to);
        to
    });
    let (mut apart, mut late, mut frames, mut missing, mut last) = (Vec::new(), Vec::new(), Vec::new(), 0, 0.0);
    while now() < LENGTH * 1000.0 {
        // Reading the screen waits for the next frame by itself.
        let Some((l, r, hole)) = glance.span() else {
            missing += 1;
            continue;
        };
        let ms = now();
        frames.push(ms - last);
        last = ms;
        if seam {
            apart.push(f64::from((hole - rest.2).abs()));
        } else {
            apart.push(f64::from((r - l - width).abs()));
            let trail = trail.lock().expect("no panic while held");
            if let Some((d, _)) = behind(&trail, 0, l - rest.0, ms).filter(|_| ms > 100.0) {
                late.push(d);
            }
        }
    }
    let to = hand.join().map_err(|_| "the hand stopped")?;
    want.end.store(true, Ordering::Relaxed);
    let released = Instant::now();
    let there = |w: &Win, r: Rect| w.visible_rect().is_some_and(|v| v.close_to(r, 1));
    let mut back = None;
    while released.elapsed().as_secs() < 12 && back.is_none() {
        back = wins.iter().zip(&to).all(|(w, &r)| there(w, r)).then(|| released.elapsed().as_millis());
        pause(2);
    }
    let after = compare::usage(&[std::process::id()]);
    let shown = threads.into_iter().map(|t| t.join().map_err(|_| "a thread stopped".to_owned())).collect::<Vec<_>>();
    let count_of = |v: &[f64], more: f64| v.iter().filter(|&&d| d > more).count();
    println!("    {name}: {} frames, {missing} without any window", frames.len());
    println!(
        "      apart (px, middle / 95 % / worst): {}; more than 8 px in {} frames",
        three(&mut apart),
        count_of(&apart, 8.0)
    );
    println!(
        "      behind the pointer (ms): {}; between frames (ms): {}",
        three(&mut late),
        three(frames.get_mut(1..).unwrap_or_default())
    );
    println!(
        "      requests {}, at most {} at once, longest call {:.1} ms; processor of the mover {:.0} ms",
        want.asked.load(Ordering::Relaxed),
        want.most.load(Ordering::Relaxed),
        want.longest.load(Ordering::Relaxed) as f64 / 1000.0,
        after.0 - me.0
    );
    println!("      in place {} after the release", back.map_or("NEVER".into(), |ms| format!("{ms} ms")));
    for s in shown {
        s??;
    }
    Ok(())
}

/// The real thing: a group of TabSpace held by its bar, or by a separator, and swept from left to right for four seconds.
/// `BENCH_COUNT`, `BENCH_SLOW` and `BENCH_WINDOWS` as above.
pub fn split_cost() -> Check {
    let most = env::var("BENCH_COUNT").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(2).clamp(2, 8);
    let slow = env::var("BENCH_SLOW").unwrap_or_default();
    let given = env::var("BENCH_WINDOWS").unwrap_or_default();
    let given: Vec<Win> = given.split_whitespace().filter_map(|h| h.parse().ok().map(Win)).collect();
    let made: Vec<TestWindow> = (given.len()..most)
        .map(|i| {
            let flags: Vec<&str> = if i + 1 == most { slow.split_whitespace().collect() } else { Vec::new() };
            TestWindow::new(&format!("Pane{i}"), (310 + 20 * i as i32, 240, 1300, 560), &flags)
        })
        .collect();
    let wins: Vec<Win> = given.into_iter().chain(made.iter().map(|w| w.win)).take(most).collect();
    for &w in &wins {
        w.place(Rect::new(318, 240, 1602, 792), ZOrder::Keep);
        pause(100);
        raise(w);
    }
    pause(300);
    let _p = Instance::start();
    let all: Vec<String> = wins.iter().map(|w| w.0.to_string()).collect();
    order(&format!("group {}", all.join(" ")));
    order(&format!("select {}", wins[0].0));
    pause(1500);
    let pid = reliability::control().owner_ids().0;
    let rest = |what: &str| {
        let before = compare::usage(&[pid]);
        pause(4000);
        let after = compare::usage(&[pid]);
        println!("    {what}, at rest for 4 s: {:.0} ms of processor, {:.1} MB", after.0 - before.0, after.1);
    };
    rest("one visible tab");
    swept("one visible tab, by the bar", &wins[..1], false, pid)?;
    // All of them: a group made by command does not always get the foreground, so the tab in use may not be the first.
    for w in wins.iter().take(4) {
        order(&format!("pane add {}", w.0));
        pause(400);
    }
    // Beyond four, panes inside panes: each of the first ones is cut in two.
    for (i, w) in wins.iter().enumerate().skip(4) {
        order(&format!("select {}", wins[i - 4].0));
        pause(400);
        order(&format!("pane split {} bottom", w.0));
        pause(400);
    }
    let split = one()?.split.ok_or("no split view")?;
    ensure!(split.split.len() == most, "not all visible: {split:?}");
    rest(&format!("{most} visible tabs"));
    swept(&format!("{most} visible tabs, by the bar"), &wins, false, pid)?;
    swept(&format!("{most} visible tabs, by a separator"), &wins, true, pid)?;
    if made.len() < most {
        // The bench clicks in its own windows only.
        return Ok(());
    }
    let mut times = Vec::new();
    for i in 0..20 {
        let to = wins[(i + 1) % 2];
        let r = to.visible_rect().ok_or("window lost")?;
        let at = ((r.l + r.r) / 2, r.t + 200);
        move_to(at.0, at.1);
        pause(60);
        let t = Instant::now();
        click(at.0, at.1);
        while win::foreground() != to || one().is_ok_and(|g| g.active != Some(to)) {
            ensure!(t.elapsed().as_secs() < 3, "the pane does not get the keyboard");
        }
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        pause(100);
    }
    println!("    from a pane to the other, click and question to TabSpace included (ms): {}", three(&mut times));
    Ok(())
}

fn swept(name: &str, wins: &[Win], seam: bool, pid: u32) -> Check {
    let g = one()?;
    // The bar may be under its window, and must stay in front of the backdrop.
    let ours: Vec<Win> = wins.iter().copied().chain(g.bar).collect();
    let grip = if seam {
        let r = g.split.as_ref().and_then(|s| s.dividers.first()?.rect()).ok_or("no separator")?;
        ((r.l + r.r) / 2, (r.t + r.b) / 2 - 60)
    } else {
        g.empty_point()?
    };
    let there = || {
        one().is_ok_and(|g| match &g.split {
            Some(v) => wins.iter().all(|&w| {
                let to = v.split.place_of(w, g.frame, v.gap).unwrap_or_default();
                w.visible_rect().is_some_and(|r| r.close_to(to, 1))
            }),
            None => g.aligned(),
        })
    };
    sweep(name, grip, &ours, g.frame, seam, &[pid], there)
}

/// Holds `grip`, sweeps it from left to right for four seconds, and says what the screen showed of `ours`, which cover
/// `frame`. `there` tells when everything is in place after the release.
fn sweep(
    name: &str,
    grip: (i32, i32),
    ours: &[Win],
    frame: Rect,
    seam: bool,
    pids: &[u32],
    there: impl Fn() -> bool,
) -> Check {
    let area = Monitor::at_rect(frame);
    let _backdrop = Backdrop::behind(lowest(ours), area.work);
    pause(400);
    let line = frame.t + 90;
    let mut glance = Glance::open(Rect::new(area.full.l, line, area.full.r, line + 1))?;
    let rest = glance.span().ok_or("nothing on the row")?;
    let width = rest.1 - rest.0;
    ensure!((width - frame.w()).abs() <= 6, "not ready: {width} pixels instead of {}", frame.w());
    let before = compare::usage(pids);
    let mut hold = dragging::Hold::on(grip);
    hold.by(12, 0, 3);
    let trail: Arc<Mutex<Trail>> = Arc::default();
    let start = Instant::now();
    let now = move || start.elapsed().as_secs_f64() * 1000.0;
    let kept = trail.clone();
    // Out of the screen, nothing can be read any more, and the group would seem to be late.
    let room = (rest.0 - area.full.l).min(area.full.r - rest.1) - 20;
    let reach = f64::from(if seam { 120 } else { room.min(220) });
    let hand = spawn(move || {
        urgent();
        while now() < LENGTH * 1000.0 {
            let dx = (reach * (now() / 1000.0 * std::f64::consts::TAU).sin()) as i32;
            kept.lock().expect("no panic while held").push((now(), dx, 0));
            move_to(grip.0 + dx, grip.1);
            pause(4);
        }
        move_to(grip.0 - 60, grip.1);
    });
    let (mut apart, mut late, mut frames, mut holes, mut last) = (Vec::new(), Vec::new(), Vec::new(), 0, 0.0);
    let (mut least, mut most) = (rest.0, rest.0);
    let mut stuck: Option<(f64, f64)> = None;
    while now() < LENGTH * 1000.0 {
        let Some((l, r, hole)) = glance.span() else { continue };
        let ms = now();
        frames.push(ms - last);
        last = ms;
        (least, most) = (least.min(l), most.max(l));
        // By a separator, the outer borders must not move at all.
        apart.push(f64::from((r - l - width).abs()));
        holes += u32::from(hole > rest.2 + 8);
        let trail = trail.lock().expect("no panic while held");
        if let Some((d, _)) = behind(&trail, 0, l - rest.0, ms).filter(|_| ms > 100.0 && !seam) {
            late.push(d);
            if d > 100.0 {
                stuck = Some((stuck.map_or(ms, |s| s.0), ms));
            }
        }
    }
    hand.join().map_err(|_| "the hand stopped")?;
    // A group that does not move would give perfect results.
    ensure!(seam || f64::from(most - least) > reach, "the group did not follow: {} pixels", most - least);
    let released = Instant::now();
    drop(hold);
    while !there() {
        ensure!(released.elapsed().as_secs() < 12, "never in place");
        pause(2);
    }
    let settled = released.elapsed().as_millis();
    let after = compare::usage(pids);
    println!("    {name}: {} frames, with a hole in {holes}", frames.len());
    println!("      width wrong by (px, middle / 95 % / worst): {}", three(&mut apart));
    if !late.is_empty() {
        println!("      behind the pointer (ms): {}", three(&mut late));
        if let Some((from, to)) = stuck {
            println!("      more than 100 ms behind: first {from:.0} ms after the start, last at {to:.0} ms");
        }
    }
    println!(
        "      between frames (ms): {}; processor of the product {:.0} ms, {:.1} MB; in place {settled} ms after the release",
        three(frames.get_mut(1..).unwrap_or_default()),
        after.0 - before.0,
        after.1
    );
    pause(500);
    Ok(())
}

/// The split view of TabSpace and the one of WindowTabs, with the same windows, the same hand and the same instruments:
/// `BENCH_PRODUCT` and `BENCH_WINDOWTABS` as in `compare`. A tab is held on the right of its group, then the title bar of a
/// pane is swept, then the separator. Nothing here reads the state of TabSpace, except to form the group.
pub fn compare_split() -> Check {
    let is_tabspace = env::var("BENCH_PRODUCT").as_deref() != Ok("windowtabs");
    let dir = env::temp_dir().join("tabspace-compare");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("test-window0.exe");
    fs::copy(exe("test-window.exe"), &path).map_err(|e| e.to_string())?;
    let made: Vec<TestWindow> =
        ["Alpha", "Beta"].iter().map(|n| TestWindow::with(&path, n, (318, 240, 1284, 560), &[])).collect();
    let wins: Vec<Win> = made.iter().map(|w| w.win).collect();
    let p = compare::launch(is_tabspace, &[path])?;
    PRODUCT.store(p.main.id(), Ordering::Relaxed);
    if is_tabspace {
        ensure!(until(|| reliability::control().exists()), "TabSpace did not start");
        pause(500);
        order(&format!("group {} {}", wins[0].0, wins[1].0));
    }
    pause(3000);
    let front = if win::foreground() == wins[1] { wins[1] } else { wins[0] };
    raise(front);
    pause(500);
    let (bar, at) = compare::strip(&p.pids, front).ok_or("bar not found")?;
    let whole = front.visible_rect().ok_or("window lost")?;
    println!("    bar {at:?}, windows {whole:?}");
    // The first tab of both products is on the left of the bar.
    let mut h = dragging::Hold::on((at.l + 90, (at.t + at.b) / 2));
    h.to((whole.r - 30, (whole.t + whole.b) / 2), 25);
    pause(900);
    h.rest();
    pause(1200);
    let seen = || -> Option<(Rect, Rect)> {
        let (a, b) = (wins[0].visible_rect()?, wins[1].visible_rect()?);
        Some(if a.l < b.l { (a, b) } else { (b, a) })
    };
    let (l, r) = seen().ok_or("window lost")?;
    ensure!(l.r <= r.l && r.l - l.r < 60, "no split view: {l:?} and {r:?}");
    println!("    side by side, {} px between them", r.l - l.r);
    let ours: Vec<Win> = wins.iter().copied().chain([bar]).collect();
    let still = || {
        // In place once nothing moves for 100 ms, side by side.
        let Some(a) = seen() else { return false };
        pause(100);
        seen() == Some(a) && a.0.t == a.1.t && a.1.l - a.0.r == r.l - l.r
    };
    let frame = |(a, b): (Rect, Rect)| Rect::new(a.l, a.t, b.r, a.b);
    let (a, b) = seen().ok_or("window lost")?;
    sweep("title bar of the right pane", (b.l + 160, b.t + 14), &ours, frame((a, b)), false, &p.pids, still)?;
    let (a, b) = seen().ok_or("window lost")?;
    let seam = ((a.r + b.l) / 2, (a.t + a.b) / 2);
    sweep("separator", seam, &ours, frame((a, b)), true, &p.pids, still)
}

pub fn composition() -> Check {
    let only = env::var("BENCH_WAY").ok();
    for (name, way) in WAYS.into_iter().filter(|(n, _)| only.as_deref().is_none_or(|o| o.split('+').any(|x| x == *n))) {
        if let Err(e) = once(name, way) {
            println!("    {name}: {e}");
        }
        pause(300);
    }
    Ok(())
}
