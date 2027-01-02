//! Movement benchmark: does a dragged group look like a single window?
//!
//! A plain green backdrop is placed behind the group, then the active window is dragged by its real title
//! bar with real mouse input. Two threads watch from the outside, whatever moves the other windows:
//!
//! - **logical**: every millisecond, where Windows says each window is;
//! - **visual**: at every composed frame, which pixels of a strip of the screen are not backdrop. Anything
//!   wider than the group at rest is a window trailing behind.
//!
//! `BENCH_MOVER` selects who moves the inactive windows: `native` (one window, nothing else), `tabspace`,
//! `windowtabs`, or one of the [`lab`] strategies. `BENCH_WINDOWS` lists real windows to use instead of
//! `BENCH_COUNT` test windows; `BENCH_SHOT` saves the worst frame as a bitmap.

use super::*;
use camera::{Camera, Shot};
use lab::Lab;
use std::sync::{Arc, Mutex, atomic::AtomicBool};
use std::thread::JoinHandle;
use windows_sys::Win32::Foundation::{FILETIME, HWND};
use windows_sys::Win32::Graphics::Gdi::CreateSolidBrush;
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetSystemTimes, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetTopWindow, GetWindow, HTCAPTION, PM_REMOVE, PeekMessageW,
    RegisterClassW, SMTO_ABORTIFHUNG, SWP_SHOWWINDOW, SendMessageTimeoutW, WM_NCHITTEST, WNDCLASSW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

#[path = "camera.rs"]
pub mod camera;
#[path = "composition.rs"]
pub mod composition;
#[path = "lab.rs"]
mod lab;
#[path = "resizing.rs"]
pub mod resizing;

/// Horizontal phase, then vertical phase, in seconds.
const ACROSS: f64 = 3.0;
const DOWN: f64 = 1.5;
/// Two pixels: antialiasing and shadows move that much without any window trailing.
const TOLERANCE: i32 = 2;

/// Cursor offset at `t` seconds: fast sweeps with a change of direction every half second.
fn path(t: f64) -> (i32, i32) {
    let wave = |t: f64, period: f64, reach: f64| (reach * (t / period * std::f64::consts::TAU).sin()) as i32;
    if t < ACROSS { (wave(t, 1.0, 250.0), 0) } else { (0, wave(t - ACROSS, 0.75, 90.0)) }
}

impl Shot {
    /// First and last pixels that are not backdrop on a row of the screen.
    fn row(&self, y: i32) -> Option<(i32, i32)> {
        let w = self.area.w() as usize;
        let line = &self.pixels[(y - self.area.t) as usize * w..][..w];
        let first = line.iter().position(|&p| !is_backdrop(p))?;
        let last = line.iter().rposition(|&p| !is_backdrop(p))?;
        Some((self.area.l + first as i32, self.area.l + last as i32 + 1))
    }
    /// First and last pixels that are not backdrop on a column, and the backdrop visible between them.
    fn column(&self, x: i32) -> Option<(i32, i32, i32)> {
        let (w, p) = (self.area.w() as usize, &self.pixels);
        let at = |y: i32| is_backdrop(p[y as usize * w + (x - self.area.l) as usize]);
        let first = (0..self.area.h()).find(|&y| !at(y))?;
        let last = (0..self.area.h()).rfind(|&y| !at(y))?;
        let holes = (first..last).filter(|&y| at(y)).count() as i32;
        Some((self.area.t + first, self.area.t + last + 1, holes))
    }
    fn save(&self, path: &str) -> std::io::Result<()> {
        let size = (self.pixels.len() * 4) as u32;
        let mut out = b"BM".to_vec();
        for v in
            [54 + size, 0, 54, 40, self.area.w() as u32, (-self.area.h()) as u32, 1 | 32 << 16, 0, size, 0, 0, 0, 0]
        {
            out.extend(v.to_le_bytes());
        }
        self.pixels.iter().for_each(|p| out.extend((p | 0xff00_0000).to_le_bytes()));
        fs::write(path, out)
    }
}

/// Green, or the darker green of a window shadow falling on it.
fn is_backdrop(p: u32) -> bool {
    let (r, g, b) = (p >> 16 & 0xff, p >> 8 & 0xff, p & 0xff);
    r < 48 && b < 48 && g > 70
}

/// Plain window behind the group, on the primary work area. Closed with its value.
struct Backdrop {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Backdrop {
    fn behind(lowest: Win, area: Rect) -> Self {
        /// # Safety
        /// Called by Windows only, with the parameters of a message for a window of this class.
        unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
            // SAFETY: arguments passed through unchanged.
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        let stop = Arc::new(AtomicBool::new(false));
        let seen = stop.clone();
        let thread = spawn(move || {
            let name = win::wide("TabSpaceBenchBackdrop");
            // SAFETY: class and window belong to this thread, which pumps their messages until the end.
            unsafe {
                let c = WNDCLASSW {
                    lpfnWndProc: Some(proc),
                    hbrBackground: CreateSolidBrush(0x0000_ff00),
                    lpszClassName: name.as_ptr(),
                    ..Default::default()
                };
                RegisterClassW(&c);
                let none = std::ptr::null_mut();
                let ex = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
                let (n, a) = (name.as_ptr(), area);
                let h = CreateWindowExW(ex, n, n, WS_POPUP, a.l, a.t, a.w(), a.h(), none, none, none, std::ptr::null());
                SetWindowPos(h, lowest.hwnd(), a.l, a.t, a.w(), a.h(), SWP_NOACTIVATE | SWP_SHOWWINDOW);
                let mut m = MSG::default();
                while !seen.load(Ordering::Relaxed) {
                    while PeekMessageW(&mut m, none, 0, 0, PM_REMOVE) != 0 {
                        windows_sys::Win32::UI::WindowsAndMessaging::DispatchMessageW(&m);
                    }
                    pause(5);
                }
                DestroyWindow(h);
            }
        });
        Self { stop, thread: Some(thread) }
    }
}

impl Drop for Backdrop {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.thread.take().map(JoinHandle::join);
    }
}

/// The lowest of `wins` in the stacking order.
fn lowest(wins: &[Win]) -> Win {
    // SAFETY: plain reads; a window closed meanwhile ends the walk.
    let mut w = unsafe { GetTopWindow(std::ptr::null_mut()) };
    let mut last = wins[0];
    while !w.is_null() {
        if wins.contains(&Win::from_hwnd(w)) {
            last = Win::from_hwnd(w);
        }
        // SAFETY: same as above.
        w = unsafe { GetWindow(w, GW_HWNDNEXT) };
    }
    last
}

/// Point of the title bar the application itself declares draggable.
fn grip(w: Win) -> Option<(i32, i32)> {
    let v = w.visible_rect()?;
    let y = v.t + 12;
    (v.l + 60..v.r - 150).rev().step_by(12).map(|x| (x, y)).find(|&(x, y)| {
        // SAFETY: bounded wait; the answer is written to a local variable.
        unsafe {
            let at = WindowFromPoint(POINT { x, y });
            let mut hit = 0;
            let point = (y << 16 | x & 0xffff) as isize;
            SendMessageTimeoutW(at, WM_NCHITTEST, 0, point, SMTO_ABORTIFHUNG, 200, &mut hit);
            Win::from_hwnd(GetAncestor(at, GA_ROOT)) == w && hit == HTCAPTION as usize
        }
    })
}

/// One reading of every window: milliseconds, then top-left corners.
type Sample = (f64, Vec<(i32, i32)>);

/// One composed frame.
#[derive(Debug, Clone, Copy, Default)]
struct Frame {
    ms: f64,
    /// Edges of everything on the measured line, and of the bar for the horizontal phase.
    group: (i32, i32),
    bar: (i32, i32),
    holes: i32,
    down: bool,
}

fn quantiles(v: &mut [f64]) -> String {
    if v.is_empty() {
        return "n/a".into();
    }
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    format!("median {:.1}, p95 {:.1}, p99 {:.1}, max {:.1}", at(0.5), at(0.95), at(0.99), at(1.0))
}

/// For each reading, how long ago the leader was where the follower is now.
fn lags(samples: &[Sample], follower: usize) -> (Vec<f64>, i32, usize) {
    let (Some(first), mut lag, mut worst, mut moves) = (samples.first(), Vec::new(), 0, 0) else {
        return (Vec::new(), 0, 0);
    };
    let delta = |s: &Sample, i: usize| (s.1[i].0 - first.1[i].0, s.1[i].1 - first.1[i].1);
    for (n, s) in samples.iter().enumerate() {
        let (lead, mine) = (delta(s, 0), delta(s, follower));
        moves += usize::from(n > 0 && s.1[follower] != samples[n - 1].1[follower]);
        // Parked out of sight: neither late nor visible.
        if mine.0.abs() > 1500 || mine.1.abs() > 1000 {
            continue;
        }
        worst = worst.max((lead.0 - mine.0).abs()).max((lead.1 - mine.1).abs());
        let same = |a: (i32, i32)| (a.0 - mine.0).abs() <= 1 && (a.1 - mine.1).abs() <= 1;
        let left = samples[..=n].iter().rposition(|p| same(delta(p, 0)));
        lag.push(left.map_or(f64::NAN, |k| if k == n { 0.0 } else { s.0 - samples[k + 1].0 }));
    }
    lag.retain(|v| !v.is_nan());
    (lag, worst, moves)
}

fn busy() -> (f64, f64) {
    let mut t = [FILETIME::default(); 3];
    let [idle, kernel, user] = &mut t;
    // SAFETY: three valid structures.
    unsafe { GetSystemTimes(idle, kernel, user) };
    let of = |f: &FILETIME| (u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime)) as f64 / 10_000.0;
    (of(&t[1]) + of(&t[2]), of(&t[0]))
}

/// Tab bar and processes of the product under test, if there is one.
enum Mover {
    Native,
    TabSpace(Instance),
    WindowTabs(compare::Product),
    Lab(String),
}

/// The instruments must not wait behind the load they observe.
fn urgent() {
    // SAFETY: calls without pointer on the current thread.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
}

/// Everything on screen for a measurement, closed in this order.
struct Stage {
    _backdrop: Backdrop,
    mover: Mover,
    pids: Vec<u32>,
    bar: Option<Win>,
    /// The active window first.
    wins: Vec<Win>,
    place: Rect,
    work: Rect,
    _made: Vec<TestWindow>,
}

fn stage() -> Result<Stage, String> {
    let mover = env::var("BENCH_MOVER").unwrap_or_else(|_| "tabspace".into());
    let count: usize = env::var("BENCH_COUNT").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let given: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|h| h.parse().ok().map(Win))
        .collect();
    let slow = env::var("BENCH_SLOW").unwrap_or_default();
    let flags: Vec<&str> = slow.split_whitespace().collect();
    let dir = state_dir().join("movement");
    let _ = fs::create_dir_all(&dir);
    let copy = dir.join("test-window.exe");
    fs::copy(exe("test-window.exe"), &copy).map_err(|e| e.to_string())?;
    // Same place on every screen, relative to its corner.
    let screen: usize = env::var("BENCH_SCREEN").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let screens = Monitor::all();
    let area = screens.get(screen).ok_or("no such screen")?;
    let size = env::var("BENCH_SIZE").ok();
    let (w, h) = size.as_deref().and_then(|s| s.split_once('x')).unwrap_or(("900", "600"));
    let (w, h): (i32, i32) = (w.parse().unwrap_or(900), h.parse().unwrap_or(600));
    let place = Rect::new(480, 230, 480 + w, 230 + h).offset(area.l, area.t);
    // Real windows alone, unless test windows are asked for as well: the real one then leads.
    let extra = if given.is_empty() || env::var_os("BENCH_COUNT").is_some() { count } else { 0 };
    let made: Vec<TestWindow> =
        (0..extra).map(|i| TestWindow::with(&copy, &format!("Window{i}"), (place.l, place.t, w, h), &flags)).collect();
    let mut wins: Vec<Win> = given.iter().copied().chain(made.iter().map(|g| g.win)).collect();
    // A start-up window may have closed since the list was made.
    wins.retain(|w| w.exists());
    ensure!(!wins.is_empty(), "no window left to move");
    // An earlier run may have left them minimized.
    wins.iter().filter(|w| w.minimized()).for_each(|w| w.unminimize());
    pause(300);
    if mover == "native" {
        for w in &wins[1..] {
            w.minimize();
        }
        wins.truncate(1);
    }
    for w in &wins {
        w.place(place, ZOrder::Keep);
    }
    pause(400);
    let mover = match mover.as_str() {
        "native" => Mover::Native,
        "tabspace" => {
            let p = Instance::start();
            order(&format!("group {}", wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")));
            Mover::TabSpace(p)
        }
        "windowtabs" => Mover::WindowTabs(compare::launch(false, std::slice::from_ref(&copy))?),
        other => Mover::Lab(other.to_owned()),
    };
    // WindowTabs is still busy long after its tabs appear.
    pause(if matches!(mover, Mover::WindowTabs(_)) { 10_000 } else { 1200 });
    wins.iter().rev().for_each(|w| raise(*w));
    pause(500);
    // The window on top leads, whatever order the product chose.
    let (x, y) = (place.l + 450, place.t + 300);
    // SAFETY: call without pointers.
    let top = Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) });
    let lead = wins.iter().position(|w| *w == top).ok_or("the group is not in front")?;
    wins.swap(0, lead);
    let bar = match &mover {
        Mover::TabSpace(_) => one()?.bar,
        Mover::WindowTabs(p) => compare::strip(&p.pids, wins[0]).map(|b| b.0),
        _ => None,
    };
    let mut pids = match &mover {
        Mover::TabSpace(p) => vec![p.0.id()],
        Mover::WindowTabs(p) => p.pids.clone(),
        _ => Vec::new(),
    };
    if let Mover::TabSpace(p) = &mover {
        pids.extend(reliability::guard_of(p.0.id()));
    }
    let all: Vec<Win> = wins.iter().copied().chain(bar).collect();
    let work = Monitor::at_rect(place).work;
    let _backdrop = Backdrop::behind(lowest(&all), work);
    pause(300);
    Ok(Stage { _backdrop, mover, pids, bar, wins, place, work, _made: made })
}

/// Position of the cursor over time, relative to where the button was pressed.
type Trail = Vec<(f64, i32, i32)>;

/// Milliseconds since the cursor was at `offset` (`axis` 0 across, 1 down), seen at `ms`; and the gap in pixels.
fn behind(trail: &Trail, axis: usize, offset: i32, ms: f64) -> Option<(f64, f64)> {
    let at = |s: &(f64, i32, i32)| if axis == 0 { s.1 } else { s.2 };
    let n = trail.iter().rposition(|s| s.0 <= ms)?;
    let gap = f64::from((at(&trail[n]) - offset).abs());
    // The latest moment when the cursor was on that point, or passed over it.
    let k = (1..=n).rev().find(|&k| {
        let (a, b) = (at(&trail[k - 1]), at(&trail[k]));
        a.min(b) - 1 <= offset && offset <= a.max(b) + 1
    })?;
    Some((if k == n { 0.0 } else { ms - trail[k].0 }, gap))
}

/// Asks the active application for a sign of life every 40 ms, like Windows before calling it frozen.
fn pulse(w: Win, stop: Arc<AtomicBool>) -> JoinHandle<Vec<f64>> {
    spawn(move || {
        let mut out = Vec::new();
        while !stop.load(Ordering::Relaxed) {
            let (t, mut answer) = (Instant::now(), 0);
            // SAFETY: empty message, bounded wait.
            unsafe { SendMessageTimeoutW(w.hwnd(), 0, 0, 0, SMTO_ABORTIFHUNG, 2000, &mut answer) };
            out.push(t.elapsed().as_secs_f64() * 1000.0);
            pause(40);
        }
        out
    })
}

pub fn movement() -> Check {
    urgent();
    let mut stage = stage()?;
    let (wins, bar, pids, place, work) = (stage.wins.clone(), stage.bar, stage.pids.clone(), stage.place, stage.work);
    let mover = &mut stage.mover;
    let all: Vec<Win> = wins.iter().copied().chain(bar).collect();
    // `BENCH_GRIP=bar` drags the empty part of TabSpace's own bar instead of the title bar of the application.
    let by_bar = env::var("BENCH_GRIP").is_ok_and(|g| g == "bar") && bar.is_some();
    let (gx, gy) =
        if by_bar { one()?.empty_point()? } else { grip(wins[0]).ok_or("no draggable point in the title bar")? };
    let held = if by_bar { bar.unwrap_or(wins[0]) } else { wins[0] };
    let home = |w: &Win| w.visible_rect().zip(wins[0].visible_rect()).is_some_and(|(a, b)| a == b);
    // One drag for nothing: the first one of a program also pays for its start.
    let on_group = || {
        // SAFETY: call without pointers.
        Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x: gx, y: gy }), GA_ROOT) }) == held
    };
    ensure!(on_group(), "another window covers the title bar");
    move_to(gx, gy);
    pause(30);
    button(MOUSEEVENTF_LEFTDOWN);
    pause(60);
    let warming = Instant::now();
    while warming.elapsed().as_secs_f64() < 1.0 {
        let (dx, dy) = path(warming.elapsed().as_secs_f64());
        move_to(gx + dx, gy + dy);
        sleep(Duration::from_millis(4));
    }
    move_to(gx, gy);
    pause(30);
    button(MOUSEEVENTF_LEFTUP);
    until(|| wins.iter().all(home));
    pause(1500);
    let frame = wins[0].visible_rect().ok_or("the active window is gone")?;
    let lab = match &mover {
        Mover::Lab(name) => Some(Lab::start(name, wins[0], &wins[1..])?),
        _ => None,
    };

    // Rest position, measured exactly like the frames that follow.
    // The column starts lower than the handle Windows 11 shows at the top of the screen during a drag.
    let (bar_row, window_row, column) = (frame.t - 16, frame.t + 60, frame.l + 90);
    let (strip_area, tall_area) =
        (Rect::new(work.l, frame.t - 24, work.r, frame.t + 64), Rect::new(column, work.t + 40, column + 1, work.b));
    let (rest_group, rest_bar, rest_tall) = {
        let (strip, tall) = (Camera::still(place, strip_area)?, Camera::still(place, tall_area)?);
        let group = strip.row(window_row).ok_or("the backdrop hides the group")?;
        (group, strip.row(bar_row), tall.column(column).ok_or("the backdrop hides the group")?)
    };

    let stop = Arc::new(AtomicBool::new(false));
    let start = Instant::now();
    let now = move || start.elapsed().as_secs_f64() * 1000.0;
    let watched = all.clone();
    let stop_logical = stop.clone();
    // Other work on the computer: as many busy threads as asked.
    let load: usize = env::var("BENCH_LOAD").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for _ in 0..load {
        let stop = stop.clone();
        spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        });
    }
    let logical = spawn(move || {
        urgent();
        // SAFETY: applies to this thread only.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
        let mut out: Vec<Sample> = Vec::new();
        while !stop_logical.load(Ordering::Relaxed) {
            let at = watched.iter().map(|w| w.rect().map_or((0, 0), |r| (r.l, r.t))).collect();
            out.push((now(), at));
            sleep(Duration::from_micros(700));
        }
        out
    });
    let stop_visual = stop.clone();
    let shot = env::var("BENCH_SHOT").ok();
    let down_from = Arc::new(Mutex::new(f64::MAX));
    let down_seen = down_from.clone();
    let has_bar = rest_bar.is_some();
    let visual = spawn(move || {
        urgent();
        // SAFETY: applies to this thread only.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
        let camera = Camera::open(place)?;
        let (mut strip, mut tall) = (camera.shot(strip_area)?, camera.shot(tall_area)?);
        let mut full = shot.as_ref().map(|_| camera.shot(work)).transpose()?;
        let (mut out, mut worst): (Vec<Frame>, i32) = (Vec::new(), -1);
        let mut missed = 0;
        while !stop_visual.load(Ordering::Relaxed) {
            let down = now() >= *down_seen.lock().expect("no panic while held");
            let target = if down { &mut tall } else { full.as_mut().unwrap_or(&mut strip) };
            let Some(n @ 1..) = camera.next(target, 50)? else { continue };
            missed += n - 1;
            let ms = now();
            if let (Some(f), false) = (full.as_mut(), down) {
                // Evidence run: whole pictures, slower, keeping the frame where the group is widest.
                let group = f.row(window_row).unwrap_or_default();
                let width = group.1 - group.0;
                if width > worst {
                    worst = width;
                    if let Err(e) = f.save(shot.as_deref().unwrap_or_default()) {
                        println!("    picture not saved: {e}");
                    }
                }
                out.push(Frame { ms, group, ..Default::default() });
            } else if down {
                let (a, b, holes) = tall.column(column).unwrap_or_default();
                out.push(Frame { ms, group: (a, b), holes, down, ..Default::default() });
            } else {
                let bar = if has_bar { strip.row(bar_row).unwrap_or_default() } else { (0, 0) };
                out.push(Frame { ms, group: strip.row(window_row).unwrap_or_default(), bar, ..Default::default() });
            }
        }
        Ok::<_, String>((out, missed))
    });

    let life = pulse(wins[0], stop.clone());
    let mut trail: Trail = vec![(0.0, 0, 0)];
    let cpu = compare::usage(&pids);
    let (total, idle) = busy();
    ensure!(on_group(), "another window covers the title bar");
    move_to(gx, gy);
    pause(30);
    button(MOUSEEVENTF_LEFTDOWN);
    pause(60);
    let moving = Instant::now();
    loop {
        let t = moving.elapsed().as_secs_f64();
        if t >= ACROSS {
            let mut d = down_from.lock().expect("no panic while held");
            if *d == f64::MAX {
                *d = now() + 40.0;
            }
        }
        if t >= ACROSS + DOWN {
            break;
        }
        let (dx, dy) = path(t);
        move_to(gx + dx, gy + dy);
        trail.push((now(), dx, dy));
        sleep(Duration::from_millis(4));
    }
    move_to(gx + 40, gy + 20);
    pause(30);
    button(MOUSEEVENTF_LEFTUP);
    let spent = moving.elapsed().as_secs_f64();
    let after = compare::usage(&pids);
    let (total_after, idle_after) = busy();
    let released = Instant::now();
    let back = until(|| wins.iter().all(home));
    let back_ms = released.elapsed().as_millis();
    pause(300);
    stop.store(true, Ordering::Relaxed);
    let samples = logical.join().map_err(|_| "sampler stopped")?;
    let (frames, missed) = visual.join().map_err(|_| "camera stopped")??;
    drop(lab);
    let mut life = life.join().map_err(|_| "pulse stopped")?;
    ensure!(frames.len() > 30, "only {} frames seen", frames.len());

    // --- Report ---
    let (mut wait, mut gap): (Vec<f64>, Vec<f64>) = frames
        .iter()
        .filter(|f| f.group != (0, 0) && f.ms < trail.last().map_or(0.0, |l| l.0))
        .filter_map(|f| {
            // The top of the group is out of the measured column when it touches the top of the screen.
            let (axis, rest) = if f.down { (1, rest_tall.1) } else { (0, rest_group.1) };
            behind(&trail, axis, f.group.1 - rest, f.ms)
        })
        .unzip();
    println!("    cursor to picture (ms): {}", quantiles(&mut wait));
    println!("    cursor to picture (px): {}", quantiles(&mut gap));
    println!("    active application answers in (ms): {}", quantiles(&mut life));
    let width = |f: &Frame| f.group.1 - f.group.0;
    let across: Vec<&Frame> = frames.iter().filter(|f| !f.down && f.group != (0, 0)).collect();
    let tall: Vec<&Frame> = frames.iter().filter(|f| f.down && f.group != (0, 0)).collect();
    let late =
        |f: &[&Frame], rest: i32| -> Vec<f64> { f.iter().map(|f| f64::from((width(f) - rest).max(0))).collect() };
    let mut h = late(&across, rest_group.1 - rest_group.0);
    let mut v = late(&tall, rest_tall.1 - rest_tall.0);
    let seen = h.iter().chain(&v).filter(|&&p| p > f64::from(TOLERANCE)).count();
    println!("    visible trailing, across (px): {}", quantiles(&mut h));
    println!("    visible trailing, down (px): {}", quantiles(&mut v));
    println!(
        "    frames with something trailing: {seen} of {} ({:.0} %)",
        frames.len(),
        100.0 * seen as f64 / frames.len() as f64
    );
    if let Some(rest) = rest_bar.filter(|_| bar.is_some()) {
        // Same rule for every product, whatever stays behind: a single window never looks wider than at rest.
        let extent = |bar: (i32, i32), row: (i32, i32)| bar.1.max(row.1) - bar.0.min(row.0);
        let still = extent(rest, rest_group);
        let mut wider: Vec<f64> = across
            .iter()
            .filter(|f| f.bar != (0, 0))
            .map(|f| f64::from((extent(f.bar, f.group) - still).max(0)))
            .collect();
        let apart = wider.iter().filter(|&&p| p > f64::from(TOLERANCE)).count();
        let share = 100.0 * apart as f64 / wider.len().max(1) as f64;
        println!("    whole group wider than at rest (px): {}; {share:.0} % of frames", quantiles(&mut wider));
        let mut off: Vec<f64> = across
            .iter()
            .filter(|f| f.bar != (0, 0))
            .map(|f| {
                let left = (f.bar.0 - f.group.0) - (rest.0 - rest_group.0);
                let right = (f.bar.1 - f.group.1) - (rest.1 - rest_group.1);
                f64::from(left.abs().min(right.abs()))
            })
            .collect();
        let apart = off.iter().filter(|&&p| p > f64::from(TOLERANCE)).count();
        let share = 100.0 * apart as f64 / off.len().max(1) as f64;
        println!("    visible bar offset, across (px): {}; {share:.0} % of frames", quantiles(&mut off));
    }
    let mut holes: Vec<f64> = tall.iter().map(|f| f64::from(f.holes)).collect();
    println!("    backdrop seen between bar and window (px): {}", quantiles(&mut holes));
    for (i, w) in all.iter().enumerate().skip(1) {
        let (mut lag, worst, moves) = lags(&samples, i);
        let who = if Some(*w) == bar {
            "tab bar".into()
        } else {
            win::process_path(w.owner_ids().0).map_or("?".into(), |p| name_of(&p))
        };
        println!("    {who}: late by (ms) {}; worst {worst} px; {moves} moves", quantiles(&mut lag));
    }
    println!("    active window: {} moves", lags(&samples, 0).2);
    let mut gaps: Vec<f64> = frames.windows(2).map(|f| f[1].ms - f[0].ms).collect();
    let still = across.windows(2).filter(|f| f[0].group == f[1].group).count();
    // Something hides the backdrop: a trailing of 0 px would mean nothing.
    ensure!(still * 10 < across.len() * 9, "the camera does not see the group move");
    println!(
        "    frame time (ms): {}; {still} of {} frames without progress; {missed} not filmed",
        quantiles(&mut gaps),
        across.len()
    );
    println!(
        "    processor: product {:.1} %, whole computer {:.0} %; private memory {:.1} MB",
        (after.0 - cpu.0) / spent / 10.0,
        100.0 * (1.0 - (idle_after - idle) / (total_after - total).max(1.0)),
        after.1
    );
    if matches!(mover, Mover::TabSpace(_)) {
        dump().lines().filter(|l| l.starts_with("moves")).for_each(|l| println!("    inside TabSpace: {l}"));
    }
    println!("    all windows in place: {back}, {back_ms} ms after release");
    if let Mover::WindowTabs(p) = mover {
        let _ = p.main.kill();
        let _ = p.main.wait();
    }
    ensure!(back, "windows not aligned: {:?}", wins.iter().map(|w| w.visible_rect()).collect::<Vec<_>>());
    Ok(())
}

fn name_of(path: &str) -> String {
    std::path::Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("?").to_owned()
}
