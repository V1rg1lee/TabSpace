//! Fair comparison: same protocol, same windows and same instruments for TabSpace and WindowTabs. Nothing
//! here reads the internal state of TabSpace: everything is observed from the outside.
//!
//! `BENCH_PRODUCT=tabspace|windowtabs`, `BENCH_WINDOWTABS=<exe>`, `BENCH_GROUPS=1..4`, then `bench compare`.

use super::*;
use std::path::Path;
use tabspace::platform::window::from_win32;
use windows_sys::Win32::Foundation::{FILETIME, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows_sys::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows_sys::Win32::System::WindowsProgramming::QueryProcessCycleTime;
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowRect};

/// Measured product: its main process and its helpers.
pub struct Product {
    pub main: Child,
    pub pids: Vec<u32>,
    is_tabspace: bool,
}

impl Drop for Product {
    fn drop(&mut self) {
        if self.is_tabspace {
            order("quit");
            pause(500);
        }
        // Process started by this bench; WindowTabs has no command to stop.
        let _ = self.main.kill();
        let _ = self.main.wait();
    }
}

/// Visible windows of a set of processes.
fn windows_of(pids: &[u32]) -> Vec<(Win, Rect)> {
    /// # Safety
    /// `out` is what the caller gave to EnumWindows.
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` is the Vec given to EnumWindows, alive during the call.
        unsafe { (*(out as *mut Vec<Win>)).push(Win::from_hwnd(h)) };
        1
    }
    let mut all: Vec<Win> = Vec::new();
    // SAFETY: synchronous call.
    unsafe { EnumWindows(Some(each), (&raw mut all) as LPARAM) };
    all.into_iter()
        .filter(|w| w.visible() && pids.contains(&w.owner_ids().0))
        .filter_map(|w| {
            let mut r = RECT::default();
            // SAFETY: `r` is valid for writing.
            unsafe { GetWindowRect(w.hwnd(), &mut r) };
            Some((w, from_win32(r))).filter(|x| x.1.w() > 60 && x.1.h() > 8)
        })
        .collect()
}

/// Tab bar: window of the product at the top edge of `under`.
pub fn strip(pids: &[u32], under: Win) -> Option<(Win, Rect)> {
    let v = under.visible_rect()?;
    windows_of(pids)
        .into_iter()
        .filter(|(_, r)| r.t < v.t + 40 && r.b > v.t - 60 && r.h() < 90 && r.l < v.r && r.r > v.l)
        .max_by_key(|(_, r)| r.w())
}

/// (processor time in ms, private memory, working set), summed.
pub fn usage(pids: &[u32]) -> (f64, f64, f64) {
    let mut sum = (0.0, 0.0, 0.0);
    for &pid in pids {
        // SAFETY: read rights; handle closed by `Handle`; structures of the announced size.
        unsafe {
            let h = win::Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid));
            let mut t = [FILETIME::default(); 4];
            let [a, b, c, d] = &mut t;
            GetProcessTimes(h.0, a, b, c, d);
            let of = |f: &FILETIME| (u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime)) as f64 / 10_000.0;
            let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
            let size = mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            GetProcessMemoryInfo(h.0, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size);
            sum.0 += of(&t[2]) + of(&t[3]);
            sum.1 += m.PrivateUsage as f64 / 1_048_576.0;
            sum.2 += m.WorkingSetSize as f64 / 1_048_576.0;
        }
    }
    sum
}

/// Cycles of processor used by a process. Exact, where the times of Windows come in steps of 16 ms.
pub fn cycles(pid: u32) -> u64 {
    let mut n = 0;
    // SAFETY: read rights; handle closed by `Handle`; `n` lives during the call.
    unsafe {
        let h = win::Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid));
        QueryProcessCycleTime(h.0, &mut n);
    }
    n
}

/// Color really shown on screen.
pub fn pixel(x: i32, y: i32) -> u32 {
    // SAFETY: screen context released at once.
    unsafe {
        let dc = GetDC(std::ptr::null_mut());
        let c = GetPixel(dc, x, y);
        ReleaseDC(std::ptr::null_mut(), dc);
        c
    }
}

pub fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!("median {:.1} ms, 95 % {:.1} ms, max {:.1} ms (n={})", at(0.5), at(0.95), at(1.0), v.len())
}

fn json_path(p: &Path) -> String {
    p.display().to_string().replace('\\', "\\\\")
}

pub fn launch(is_tabspace: bool, guinea: &[PathBuf]) -> Result<Product, String> {
    let main = if is_tabspace {
        Command::new(exe("tabspace.exe")).spawn()
    } else {
        let path = PathBuf::from(env::var("BENCH_WINDOWTABS").map_err(|_| "BENCH_WINDOWTABS is not set")?);
        let dir = path.parent().ok_or("WindowTabs folder")?;
        let list = guinea.iter().map(|p| format!("\"{}\"", json_path(p))).collect::<Vec<_>>().join(",");
        // Same settings as the tests of WindowTabs: only our windows get tabs, and features that
        // TabSpace does not have are off, so that they do not weigh on the measurement.
        let settings = format!(
            "{{\"enableTabbingByDefault\":false,\"includedPaths\":[{list}],\"autoGroupingPaths\":[{list}],\
             \"automaticUpdates\":false,\"runAtStartup\":false,\"replaceAltTab\":false,\"combineIconsInTaskbar\":false,\
             \"hideInactiveTabs\":false,\"enableCtrlNumberHotKey\":false,\"enableHoverActivate\":false,\
             \"autoHideMode\":\"Never\",\"alignment\":\"Left\",\"language\":\"en\",\
             \"tabAppearance\":{{\"tabMaxWidth\":160,\"tabHeight\":28,\"tabOverlap\":0,\"tabHeightOffset\":0}}}}"
        );
        fs::write(dir.join("WindowTabsSettings.json"), settings).map_err(|e| e.to_string())?;
        Command::new(&path).current_dir(dir).spawn()
    }
    .map_err(|e| e.to_string())?;
    if !is_tabspace {
        // Left behind by a run that stops, it would take the windows of the next one.
        close_with_bench(&main);
    }
    Ok(Product { pids: vec![main.id()], main, is_tabspace })
}

/// What the computer and the instruments cost by themselves, without TabSpace: the part of `compare` that is not ours.
pub fn instruments() -> Check {
    let time = |n: usize, f: &mut dyn FnMut(usize)| {
        let mut v = Vec::new();
        for i in 0..n {
            let t = Instant::now();
            f(i);
            v.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        v
    };
    let [a, b] = [("Alpha", 200), ("Beta", 700)].map(|(n, x)| TestWindow::new(n, (x, 220, 480, 420), &[]));
    let at = |w: &TestWindow| (w.start.l + 240, w.start.t + 300);
    let (pa, pb) = (at(&a), at(&b));
    click(pa.0, pa.1);
    pause(300);
    println!("    one injected mouse move: {}", stats(&mut time(60, &mut |i| move_to(pa.0 + i as i32 % 2, pa.1))));
    println!("    one pixel read on screen: {}", stats(&mut time(60, &mut |_| _ = pixel(pa.0, pa.1))));
    let mut active = Vec::new();
    for i in 0..40 {
        let (w, p) = if i % 2 == 0 { (&b, pb) } else { (&a, pa) };
        move_to(p.0, p.1);
        pause(70);
        let t = Instant::now();
        press(p.0, p.1);
        button(MOUSEEVENTF_LEFTUP);
        while win::foreground() != w.win && t.elapsed().as_millis() < 1000 {
            std::hint::spin_loop();
        }
        active.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    println!("    click on a plain window to active window: {}", stats(&mut active));
    // The same window placed over the other one, without any click: only Windows and the instrument.
    let place = |w: &TestWindow| raise(w.win);
    b.win.place(a.win.visible_rect().ok_or("window lost")?, ZOrder::Keep);
    pause(300);
    let mut colors = Vec::new();
    for w in [&a, &b] {
        place(w);
        pause(300);
        colors.push(pixel(pa.0, pa.1));
    }
    ensure!(colors[0] != colors[1], "identical colors");
    let mut shown = time(40, &mut |i| {
        pause(60);
        place([&a, &b][i % 2]);
        let t = Instant::now();
        while pixel(pa.0, pa.1) != colors[i % 2] && t.elapsed().as_millis() < 1000 {}
    });
    shown.iter_mut().for_each(|t| *t -= 60.0);
    println!("    window raised to displayed pixels: {}", stats(&mut shown));
    Ok(())
}

/// Point to click for tab `i`, from the public geometry of each product.
fn tab_at(p: &Product, bar: Rect, n: usize, i: usize, dpi: u32) -> (i32, i32) {
    if p.is_tabspace {
        let contents = Contents {
            count: n,
            active: 0,
            first: 0,
            pinned: 0,
            name: None,
            vertical: false,
            size: Default::default(),
            pieces: &[],
            heads: &[],
        };
        let r = contents
            .group_layout(Rect { b: bar.t + scale(36, dpi), ..bar }, dpi, true)
            .tab(i)
            .expect("visible comparison tab");
        (r.l + scale(60, dpi).min(r.w() / 3), (r.t + r.b) / 2)
    } else {
        let w = scale(160, dpi).min(bar.w() / n as i32);
        (bar.l + w * i as i32 + w * 2 / 5, (bar.t + bar.b) / 2)
    }
}

pub fn compare() -> Check {
    let is_tabspace = env::var("BENCH_PRODUCT").as_deref() != Ok("windowtabs");
    let count: usize = env::var("BENCH_GROUPS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    // One copy of the executable per group: WindowTabs always groups by application.
    let dir = env::temp_dir().join("tabspace-compare");
    let _ = fs::create_dir_all(&dir);
    let mut exes = Vec::new();
    for g in 0..count {
        let to = dir.join(format!("test-window{g}.exe"));
        fs::copy(exe("test-window.exe"), &to).map_err(|e| e.to_string())?;
        exes.push(to);
    }
    let mut sets: Vec<Vec<TestWindow>> = Vec::new();
    for (g, path) in exes.iter().enumerate() {
        // Far enough apart that the bar of a group is not taken for that of its neighbour.
        let at = 130 * g as i32;
        let h = if count > 1 { 400 } else { 520 };
        let names = ["Alpha", "Beta", "Gamma"];
        sets.push(names.iter().map(|n| TestWindow::with(path, n, (200 + at, 220 + at, 800, h), &[])).collect());
    }
    let first: Vec<Win> = sets[0].iter().map(|g| g.win).collect();
    if is_tabspace {
        // Groups created once, then restored by the measured start, as WindowTabs rebuilds its own.
        let p = Instance::start();
        for s in &sets {
            order(&format!("group {} {} {}", s[0].win.0, s[1].win.0, s[2].win.0));
            pause(300);
        }
        pause(400);
        drop(p);
        pause(400);
    }
    let t = Instant::now();
    let mut p = launch(is_tabspace, &exes)?;
    let ready = |p: &Product| {
        let bars: Vec<Win> = sets.iter().flatten().filter_map(|g| strip(&p.pids, g.win)).map(|b| b.0).collect();
        let mut distinct = bars.clone();
        distinct.sort_by_key(|w| w.0);
        distinct.dedup();
        !bars.is_empty() && distinct.len() == count
    };
    while !ready(&p) && t.elapsed().as_secs() < 15 {
        pause(5);
    }
    ensure!(ready(&p), "groups not formed: {:?}", windows_of(&p.pids));
    println!("    startup: {} ms until the bars of {count} group(s) of 3 windows", t.elapsed().as_millis());
    pause(1500);
    if is_tabspace {
        p.pids.extend(reliability::guard_of(p.main.id()));
    }
    PRODUCT.store(p.main.id(), Ordering::Relaxed);
    pause(4000);
    let (cpu, private, working) = usage(&p.pids);
    let t = Instant::now();
    pause(15_000);
    let idle = usage(&p.pids).0 - cpu;
    println!(
        "    idle: private memory {private:.1} MB, working set {working:.1} MB, processor {idle:.0} ms in {:.0} s",
        t.elapsed().as_secs_f32()
    );
    if count > 1 {
        return Ok(());
    }
    // Calibration: each clicked tab must bring a different window.
    let front_one = || first.iter().copied().find(|w| *w == win::foreground()).unwrap_or(first[0]);
    let (_, bar) = strip(&p.pids, front_one()).ok_or("bar not found")?;
    let dpi = Monitor::at_rect(bar).dpi;
    let points: Vec<(i32, i32)> = (0..3).map(|i| tab_at(&p, bar, 3, i, dpi)).collect();
    let mut order_of = Vec::new();
    for &(x, y) in &points {
        click(x, y);
        pause(350);
        order_of.push(win::foreground());
    }
    let mut seen = order_of.clone();
    seen.sort_by_key(|w| w.0);
    seen.dedup();
    ensure!(seen.len() == 3 && seen.iter().all(|w| first.contains(w)), "tabs not recognized on {bar:?}: {order_of:?}");
    let v = order_of[2].visible_rect().ok_or("window lost")?;
    let (cx, cy) = ((v.l + v.r) / 2, (v.t + v.b) / 2);
    let mut colors = Vec::new();
    for &(x, y) in &points {
        click(x, y);
        pause(350);
        colors.push(pixel(cx, cy));
    }
    ensure!(colors[0] != colors[1] && colors[1] != colors[2] && colors[0] != colors[2], "identical colors");
    // Activation: click, then foreground window. Display: click, then pixel changed on screen.
    let (mut active, mut shown) = (Vec::new(), Vec::new());
    for i in 0..120 {
        let k = (i + 1) % 3;
        move_to(points[k].0, points[k].1);
        pause(70);
        let t = Instant::now();
        press(points[k].0, points[k].1);
        // Released at once: holding the button could delay a product that waits for the end of the
        // click.
        button(MOUSEEVENTF_LEFTUP);
        if i < 60 {
            while win::foreground() != order_of[k] && t.elapsed().as_millis() < 1000 {
                std::hint::spin_loop();
            }
            active.push(t.elapsed().as_secs_f64() * 1000.0);
        } else {
            while pixel(cx, cy) != colors[k] && t.elapsed().as_millis() < 1000 {}
            shown.push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }
    println!("    click to active window: {}", stats(&mut active));
    println!("    click to displayed pixels: {}", stats(&mut shown));
    let before = usage(&p.pids).0;
    let work = || is_tabspace.then(|| dump().lines().next().unwrap_or("").to_owned());
    let stats_before = work();
    let t = Instant::now();
    for i in 0..100 {
        let (x, y) = points[(i + 1) % 3];
        click(x, y);
        pause(45);
    }
    let took = t.elapsed().as_secs_f64();
    pause(400);
    println!(
        "    100 switches in {took:.1} s: processor {:.0} ms, or {:.1} ms per switch",
        usage(&p.pids).0 - before,
        (usage(&p.pids).0 - before) / 100.0
    );
    if let (Some(a), Some(b)) = (stats_before, work()) {
        println!("      (internal: {a} -> {b})");
    }
    // Move by the title bar: delay of the tab bar behind the window.
    let a = front_one();
    let v = a.visible_rect().ok_or("window lost")?;
    let (bw, bar) = strip(&p.pids, a).ok_or("bar not found")?;
    let from = (v.r - 260, v.t + 16);
    move_to(from.0, from.1);
    pause(60);
    press(from.0, from.1);
    pause(60);
    let (mut window, mut late) = (Vec::new(), Vec::new());
    for i in 1..=80 {
        let d = if i <= 40 { i * 6 } else { (80 - i) * 6 };
        let t = Instant::now();
        move_to(from.0 + d, from.1 + d / 2);
        let moved = |w: Win, l: i32| w.visible_rect().is_some_and(|r| (r.l - l - d).abs() <= 1);
        while !moved(a, v.l) && t.elapsed().as_millis() < 150 {
            std::hint::spin_loop();
        }
        let mine = t.elapsed();
        while !moved(bw, bar.l) && t.elapsed().as_millis() < 150 {
            std::hint::spin_loop();
        }
        window.push(mine.as_secs_f64() * 1000.0);
        late.push((t.elapsed() - mine).as_secs_f64() * 1000.0);
        pause(8);
    }
    button(MOUSEEVENTF_LEFTUP);
    println!("    move, window: {}", stats(&mut window));
    println!("    move, delay of the bar behind the window: {}", stats(&mut late));
    pause(700);
    // Resize: when do the other tabs have the new size?
    let v = a.visible_rect().ok_or("window lost")?;
    drag((v.r - 1, v.b - 1), (v.r + 119, v.b + 79), 20);
    let t = Instant::now();
    let same = || {
        let r = a.visible_rect().unwrap_or_default();
        first.iter().all(|w| w.visible_rect().is_some_and(|o| o.close_to(r, 1)))
    };
    while !same() && t.elapsed().as_millis() < 2000 {
        pause(1);
    }
    if same() {
        println!("    other tabs at the new size {} ms after the release", t.elapsed().as_millis());
    } else {
        println!("    the other tabs take the new size only when activated");
    }
    Ok(())
}
