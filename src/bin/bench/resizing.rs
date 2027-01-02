//! Resize benchmark: the group is stretched by its lower right corner, fast, as an impatient user does.
//!
//! The upper left corner does not move, so every pixel belongs to a known part: the bar above, the window
//! below. In each composed frame, the camera counts what is black there and where the edges are.

use super::*;
use windows_sys::Win32::UI::WindowsAndMessaging::HTBOTTOMRIGHT;

const SECONDS: f64 = 4.0;

/// One composed frame.
#[derive(Debug, Clone, Copy)]
struct Seen {
    ms: f64,
    /// Right edge of the window and of the bar, bottom edge of the window.
    right: i32,
    bar_right: i32,
    bottom: i32,
    /// Right edge according to Windows, whether the application has drawn it or not.
    promised: i32,
    /// Black part of the window and of the bar, in percent of their size at that moment.
    black: f64,
    bar_black: f64,
}

/// Point near the lower right corner that the application itself declares stretchable.
pub(crate) fn corner(w: Win, v: Rect) -> Option<(i32, i32)> {
    (-6..10).map(|d| (v.r + d, v.b + d)).find(|&(x, y)| {
        // SAFETY: bounded wait; the answer is written to a local variable.
        unsafe {
            let at = WindowFromPoint(POINT { x, y });
            if Win::from_hwnd(GetAncestor(at, GA_ROOT)) != w {
                return false;
            }
            let mut hit = 0;
            SendMessageTimeoutW(at, WM_NCHITTEST, 0, (y << 16 | x & 0xffff) as isize, SMTO_ABORTIFHUNG, 200, &mut hit);
            hit == HTBOTTOMRIGHT as usize
        }
    })
}

fn is_black(p: u32) -> bool {
    p & 0x00ff_ffff == 0
}

fn read(s: &Shot, ms: f64, frame: Rect, has_bar: bool, promised: i32) -> Seen {
    let (row, w) = (frame.t + 90, s.area.w() as usize);
    let right = s.row(row).map_or(frame.l, |r| r.1);
    let bottom = s.column(frame.l + 90).map_or(frame.t, |c| c.1);
    let bar_right = if has_bar { s.row(frame.t - 6).map_or(frame.l, |r| r.1) } else { right };
    // One pixel in sixteen is enough for areas.
    let share = |l: i32, t: i32, r: i32, b: i32| {
        let (mut black, mut all) = (0, 0);
        for y in (t..b).step_by(4) {
            for x in (l..r).step_by(4) {
                all += 1;
                black += i32::from(is_black(s.pixels[(y - s.area.t) as usize * w + (x - s.area.l) as usize]));
            }
        }
        100.0 * f64::from(black) / f64::from(all.max(1))
    };
    Seen {
        ms,
        right,
        bar_right,
        bottom,
        promised,
        black: share(frame.l + 2, frame.t + 2, right - 2, bottom - 2),
        bar_black: if has_bar { share(frame.l + 2, frame.t - 30, bar_right - 2, frame.t - 2) } else { 0.0 },
    }
}

pub fn resize() -> Check {
    urgent();
    let stage = stage()?;
    let (lead, bar) = (stage.wins[0], stage.bar);
    let frame = lead.visible_rect().ok_or("the active window is gone")?;
    let grab = corner(lead, frame).ok_or("no corner to pull")?;
    let area = Rect::new(frame.l, frame.t - 40, stage.work.r, stage.work.b);
    let rest = read(&Camera::still(stage.place, area)?, 0.0, frame, bar.is_some(), frame.r);

    let stop = Arc::new(AtomicBool::new(false));
    let start = Instant::now();
    let now = move || start.elapsed().as_secs_f64() * 1000.0;
    let (stop_visual, place, shot_path) = (stop.clone(), stage.place, env::var("BENCH_SHOT").ok());
    let visual = spawn(move || {
        urgent();
        let camera = Camera::open(place)?;
        let mut shot = camera.shot(area)?;
        let (mut out, mut worst) = (Vec::new(), 30.0);
        while !stop_visual.load(Ordering::Relaxed) {
            let Some(1..) = camera.next(&mut shot, 50)? else { continue };
            let promised = lead.visible_rect().map_or(0, |v| v.r);
            let seen = read(&shot, now(), frame, bar.is_some(), promised);
            // The most broken picture: black, undrawn, or a bar that does not fit.
            let broken = 10.0 * (seen.black + seen.bar_black)
                + f64::from((seen.promised - seen.right).abs().max((seen.bar_right - seen.right).abs()));
            if let Some(path) = shot_path.as_deref().filter(|_| broken > worst) {
                worst = broken;
                if let Err(e) = shot.save(path) {
                    println!("    picture not saved: {e}");
                }
            }
            out.push(seen);
        }
        Ok::<_, String>(out)
    });
    let life = pulse(lead, stop.clone());
    let cpu = compare::usage(&stage.pids);
    let mut trail: Trail = vec![(0.0, 0, 0)];
    move_to(grab.0, grab.1);
    pause(60);
    button(MOUSEEVENTF_LEFTDOWN);
    pause(60);
    let moving = Instant::now();
    while moving.elapsed().as_secs_f64() < SECONDS {
        // From 300 px smaller to 300 px larger, a little over once per second.
        let wave = (moving.elapsed().as_secs_f64() / 0.8 * std::f64::consts::TAU).sin();
        let (dx, dy) = ((wave * 300.0) as i32, (wave * 130.0) as i32);
        move_to(grab.0 + dx, grab.1 + dy);
        trail.push((now(), dx, dy));
        sleep(Duration::from_millis(4));
    }
    move_to(grab.0, grab.1);
    pause(30);
    button(MOUSEEVENTF_LEFTUP);
    let spent = moving.elapsed().as_secs_f64();
    let after = compare::usage(&stage.pids);
    let released = Instant::now();
    // With a single shadow, the tabs that are not shown wait outside the screens, at the size of the group.
    let waits = |r: Rect, lead: Rect| single_shadow() && (r.w(), r.h()) == (lead.w(), lead.h()) && !Monitor::shows(r);
    let back = until(|| {
        let Some(at) = lead.visible_rect() else { return false };
        stage.wins.iter().all(|w| w.visible_rect().is_some_and(|r| r == at || *w != lead && waits(r, at)))
    });
    let back_ms = released.elapsed().as_millis();
    pause(200);
    stop.store(true, Ordering::Relaxed);
    let seen = visual.join().map_err(|_| "camera stopped")??;
    let mut life = life.join().map_err(|_| "pulse stopped")?;
    let end = trail.last().map_or(0.0, |l| l.0);
    let during: Vec<Seen> = seen.into_iter().filter(|s| s.ms > trail[1].0 && s.ms < end).collect();
    ensure!(during.len() > 20, "only {} frames seen", during.len());
    ensure!(during.iter().any(|s| s.right != rest.right), "the window was not resized");

    let of = |f: &dyn Fn(&Seen) -> f64| -> Vec<f64> { during.iter().map(f).collect() };
    let share = |v: &[f64], over: f64| 100.0 * v.iter().filter(|&&x| x > over).count() as f64 / v.len() as f64;
    let (mut wait, mut gap): (Vec<f64>, Vec<f64>) =
        during.iter().filter_map(|s| behind(&trail, 0, s.right - rest.right, s.ms)).unzip();
    println!("    cursor to right edge (ms): {}", quantiles(&mut wait));
    println!("    cursor to right edge (px): {}", quantiles(&mut gap));
    let mut undrawn = of(&|s| f64::from((s.promised - s.right).max(0)));
    println!("    window not drawn yet (px): {}; {:.0} % of frames", quantiles(&mut undrawn), share(&undrawn, 8.0));
    let mut black = of(&|s| (s.black - rest.black).max(0.0));
    println!("    black in the window (%): {}; {:.0} % of frames", quantiles(&mut black), share(&black, 0.5));
    if bar.is_some() {
        let mut black = of(&|s| (s.bar_black - rest.bar_black).max(0.0));
        println!("    black in the bar (%): {}; {:.0} % of frames", quantiles(&mut black), share(&black, 0.5));
        let mut apart = of(&|s| f64::from((s.bar_right - s.right - (rest.bar_right - rest.right)).abs()));
        println!(
            "    bar edge off the window edge (px): {}; {:.0} % of frames",
            quantiles(&mut apart),
            share(&apart, 2.0)
        );
    }
    let mut every: Vec<f64> = during.windows(2).map(|f| f[1].ms - f[0].ms).collect();
    let steps = during.windows(2).filter(|f| (f[0].right, f[0].bottom) != (f[1].right, f[1].bottom)).count();
    println!("    frame time (ms): {}; {steps} sizes shown in {} frames", quantiles(&mut every), during.len());
    println!("    active application answers in (ms): {}", quantiles(&mut life));
    println!(
        "    processor: product {:.1} %; aligned: {back}, {back_ms} ms after release",
        (after.0 - cpu.0) / spent / 10.0
    );
    ensure!(back, "windows not aligned: {:?}", stage.wins.iter().map(|w| w.visible_rect()).collect::<Vec<_>>());
    Ok(())
}
