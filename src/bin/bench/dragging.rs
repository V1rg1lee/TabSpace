//! Scenarios for group drags: what happens to the inactive windows during and after the gesture.

use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Mouse button held on a title bar, released with its value even if a check fails.
struct Hold {
    at: (i32, i32),
}

impl Drop for Hold {
    fn drop(&mut self) {
        button(MOUSEEVENTF_LEFTUP);
    }
}

impl Hold {
    fn on(at: (i32, i32)) -> Self {
        move_to(at.0, at.1);
        pause(30);
        press(at.0, at.1);
        pause(40);
        Self { at }
    }
    fn title_bar(f: Rect) -> Self {
        Self::on((f.l + 300, f.t + 14))
    }
    /// Lets the application catch up, as a hand does. Released within a few milliseconds of the last step,
    /// Windows itself may lose that step, with or without TabSpace.
    fn rest(self) {
        pause(200);
    }
    fn by(&mut self, dx: i32, dy: i32, steps: i32) {
        let from = self.at;
        for i in 1..=steps {
            move_to(from.0 + dx * i / steps, from.1 + dy * i / steps);
            pause(8);
        }
        self.at = (from.0 + dx, from.1 + dy);
    }
}

fn on_screen(w: Win) -> bool {
    w.visible() && w.visible_rect().is_some_and(Monitor::shows)
}

/// During a drag: the bar touches the active window, and no other window of the group is on screen.
fn alone(g: &GroupView, lead: Win) -> Check {
    let others: Vec<Win> = g.tabs.iter().map(|t| t.0).filter(|&w| w != lead).collect();
    ensure!(
        until(|| others.iter().all(|&w| !on_screen(w))),
        "still on screen: {:?}",
        others.iter().map(|w| w.rect()).collect::<Vec<_>>()
    );
    let bar = g.bar.ok_or("no bar")?;
    let near = || {
        let (b, v) = (bar.rect().unwrap_or_default(), lead.visible_rect().unwrap_or_default());
        (b.l, b.r, b.t) == (v.l, v.r, v.t - scale(36, g.dpi()))
    };
    ensure!(until(near), "bar {:?}, active window {:?}", bar.rect(), lead.visible_rect());
    Ok(())
}

/// Every window of the set is on screen, on the frame of the group.
fn together() -> Result<GroupView, String> {
    let g = steady()?;
    for w in g.tabs.iter().map(|t| t.0) {
        ensure!(on_screen(w), "off-screen after the drag: {:?}", w.rect());
    }
    ensure!(g.tabs.len() == 3, "{} tabs left", g.tabs.len());
    Ok(g)
}

/// Quick drag with changes of direction, then a tab switch without any wait.
pub fn drag_and_switch() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    for round in 0..3 {
        let g = one()?;
        let mut h = Hold::title_bar(g.frame);
        for (dx, dy) in [(300, 40), (-280, 60), (260, -50), (-250, 20), (60, -30)] {
            h.by(dx, dy, 6);
        }
        alone(&g, s.a.win)?;
        h.by(-90, -40, 6);
        drop(h);
        // Straight to another tab: its window may still be on its way back.
        let now = g.frame;
        let (x, y) = g.tab_point(1);
        let (bx, by) = one()?.tab_point(1);
        ensure!((bx, by) == (x, y), "the group should be back at {now:?}, tab at {bx},{by}");
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "round {round}: Beta not active ({})", front());
        ensure!(until(|| s.b.win.visible_rect() == Some(now)), "Beta at {:?}, not {now:?}", s.b.win.visible_rect());
        together()?;
        let (x, y) = one()?.tab_point(0);
        click(x, y);
        ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
    }
    ensure!(together()?.frame == f, "the group moved from {f:?}");
    Ok(())
}

/// A click on the title bar without movement, then Escape in the middle of a drag.
pub fn drag_cancelled() -> Check {
    let s = trio()?;
    let g = one()?;
    for _ in 0..3 {
        drop(Hold::title_bar(g.frame));
        // Any shorter, and Windows would see a double click, which maximizes.
        pause(700);
    }
    ensure!(together()?.frame == g.frame, "simple clicks moved the group");
    let mut h = Hold::title_bar(g.frame);
    h.by(150, 90, 12);
    alone(&g, s.a.win)?;
    keys(&[VK_ESCAPE]);
    pause(100);
    drop(h);
    let now = together()?.frame;
    ensure!(now == g.frame, "after Escape: {now:?}, expected {:?}", g.frame);
    Ok(())
}

/// Detach, tab change and dissolution while the button is held.
pub fn drag_and_change() -> Check {
    let mut s = trio()?;
    let g = one()?;
    let mut h = Hold::title_bar(g.frame);
    h.by(80, 60, 10);
    alone(&g, s.a.win)?;
    order(&format!("detach {}", s.c.win.0));
    ensure!(until(|| on_screen(s.c.win)), "detached window left off-screen: {:?}", s.c.win.rect());
    drop(h);
    let g = steady()?;
    ensure!(g.tabs.len() == 2 && on_screen(s.b.win), "after the detachment: {g:?}");
    order(&format!("add {} {}", s.a.win.0, s.c.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "Gamma not back");
    order(&format!("select {}", s.a.win.0));
    let g = steady()?;
    let (x, y) = g.tab_point(0);
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");

    let mut h = Hold::title_bar(steady()?.frame);
    h.by(-60, 40, 10);
    order(&format!("select {}", s.b.win.0));
    h.by(-20, 10, 6);
    drop(h);
    together()?;

    let g = one()?;
    let lead = g.active.ok_or("no active tab")?;
    let mut h = Hold::title_bar(g.frame);
    h.by(40, 40, 10);
    alone(&g, lead)?;
    order(&format!("dissolve {}", lead.0));
    drop(h);
    let all = [s.a.win, s.b.win, s.c.win];
    ensure!(until(|| all.iter().all(|&w| on_screen(w))), "dissolved: {:?}", all.map(|w| w.rect()));
    ensure!(until(|| groups().is_empty()), "the group is still there");
    ensure!(matches!(s.proto.0.try_wait(), Ok(None)), "TabSpace stopped");
    Ok(())
}

/// Applications killed during the drag: an inactive one, then the dragged one.
pub fn drag_and_die() -> Check {
    let mut s = trio()?;
    let g = one()?;
    let mut h = Hold::title_bar(g.frame);
    h.by(80, 60, 10);
    alone(&g, s.a.win)?;
    let _ = s.b.child.kill();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "dead tab still there");
    h.by(20, 20, 6);
    drop(h);
    let g = steady()?;
    ensure!(on_screen(s.c.win), "Gamma off-screen: {:?}", s.c.win.rect());

    let extra = TestWindow::new("Delta", (420, 300, 620, 420), &[]);
    order(&format!("add {} {}", s.a.win.0, extra.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "Delta not added");
    order(&format!("select {}", s.a.win.0));
    let _ = g;
    let g = steady()?;
    let (x, y) = g.tab_point(0);
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
    let mut h = Hold::title_bar(g.frame);
    h.by(-50, 50, 10);
    alone(&g, s.a.win)?;
    let _ = s.a.child.kill();
    let left = [s.c.win, extra.win];
    ensure!(until(|| left.iter().all(|&w| on_screen(w))), "left off-screen: {:?}", left.map(|w| w.rect()));
    drop(h);
    let g = steady()?;
    ensure!(g.tabs.len() == 2, "tabs left: {g:?}");
    Ok(())
}

/// TabSpace killed in the middle of a drag, with its guardian (`alone_too`) or without it.
fn crash(without_guard: bool) -> Check {
    if without_guard {
        // SAFETY: only one thread of the bench reads the environment; read by the next TabSpace.
        unsafe { env::set_var("TABSPACE_FAULT", "no-guardian") };
    }
    let s = trio();
    // SAFETY: same as above.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    let mut s = s?;
    let g = one()?;
    let mut h = Hold::title_bar(g.frame);
    h.by(80, 60, 10);
    alone(&g, s.a.win)?;
    s.proto.0.kill().map_err(|e| e.to_string())?;
    let _ = s.proto.0.wait();
    drop(h);
    let t = Instant::now();
    if without_guard {
        pause(400);
        ensure!(!on_screen(s.b.win), "Beta came back on its own: the test proves nothing");
        s.proto = Instance::start();
    }
    let all = [&s.a, &s.b, &s.c];
    ensure!(
        until(|| all.iter().all(|g| g.win.rect() == Some(g.start))),
        "not returned: {:?}",
        all.map(|g| (g.win.rect(), g.start))
    );
    println!("    windows returned in {} ms", t.elapsed().as_millis());
    Ok(())
}

pub fn drag_and_crash() -> Check {
    crash(false)
}

pub fn drag_and_double_crash() -> Check {
    crash(true)
}

/// Inactive applications that stop responding during the drag, or just before it.
pub fn drag_while_hung() -> Check {
    let s = trio()?;
    let g = one()?;
    // SAFETY: private message of our own test window, without pointer.
    let hang = |w: Win, ms: usize| unsafe { PostMessageW(w.hwnd(), WM_APP + 7, ms, 0) };
    hang(s.b.win, 900);
    pause(50);
    let mut h = Hold::title_bar(g.frame);
    h.by(90, 70, 12);
    hang(s.c.win, 1500);
    h.by(20, 10, 12);
    let t = Instant::now();
    drop(h);
    let now = g.frame.offset(110, 80);
    ensure!(until(|| s.a.win.visible_rect() == Some(now)), "Alpha at {:?}", s.a.win.visible_rect());
    ensure!(t.elapsed() < Duration::from_millis(500), "the drag waited for a hung application");
    let back = || [s.b.win, s.c.win].iter().all(|w| w.visible_rect() == Some(now));
    ensure!(until(back), "Beta {:?}, Gamma {:?}, expected {now:?}", s.b.win.visible_rect(), s.c.win.visible_rect());
    together()?;
    Ok(())
}

/// Maximized group: drag of the maximized window, then of another tab simply stretched.
pub fn drag_maximized() -> Check {
    let s = trio()?;
    let before = one()?.frame;
    for (i, w) in [(0, s.a.win), (2, s.c.win)] {
        s.a.win.show_async(SW_MAXIMIZE);
        ensure!(until(|| one().is_ok_and(|g| g.max)), "group not maximized");
        steady()?;
        let g = one()?;
        let (x, y) = g.tab_point(i);
        click(x, y);
        ensure!(until(|| win::foreground() == w), "tab {i} not active");
        let g = steady()?;
        let mut h = Hold::title_bar(g.frame);
        h.by(60, 160, 24);
        alone(&g, w)?;
        drop(h);
        let g = together()?;
        ensure!(!g.max && g.frame.t > before.t.min(100), "still maximized: {g:?}");
        let (x, y) = g.tab_point(0);
        click(x, y);
        ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
        steady()?;
    }
    Ok(())
}

/// Drag by the empty part of the bar, then resizing by the corner.
pub fn drag_by_the_bar() -> Check {
    let s = trio()?;
    let g = one()?;
    let mut h = Hold::on(g.empty_point());
    h.by(90, 70, 14);
    alone(&g, s.a.win)?;
    h.by(-30, 10, 6);
    h.rest();
    let g2 = together()?;
    ensure!(g2.frame == g.frame.offset(60, 80), "from {:?} to {:?}", g.frame, g2.frame);
    let mut h = Hold::on((g2.frame.r - 1, g2.frame.b - 1));
    h.by(120, 80, 14);
    alone(&g2, s.a.win)?;
    h.rest();
    let g3 = together()?;
    ensure!((g3.frame.w() - g2.frame.w() - 120).abs() <= 2, "width {} then {}", g2.frame.w(), g3.frame.w());
    Ok(())
}

/// Two groups: a drag leaves the other one alone. Then minimize without waiting after a drag.
pub fn drag_two_groups() -> Check {
    let s = trio()?;
    let d = TestWindow::new("Delta", (1000, 500, 500, 360), &[]);
    let e = TestWindow::new("Epsilon", (1040, 540, 500, 360), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    ensure!(until(|| groups().len() == 2), "second group missing");
    pause(700);
    let other = groups()[1].clone();
    order(&format!("select {}", s.a.win.0));
    let (x, y) = one()?.tab_point(0);
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
    let g = one()?;
    let mut h = Hold::title_bar(g.frame);
    h.by(70, -30, 12);
    alone(&g, s.a.win)?;
    ensure!(on_screen(d.win) && on_screen(e.win), "the other group left the screen");
    drop(h);
    s.a.win.show_async(SW_MINIMIZE);
    ensure!(until(|| [&s.a, &s.b, &s.c].iter().all(|g| g.win.minimized())), "group not minimized");
    pause(500);
    s.a.win.show_async(SW_RESTORE);
    ensure!(until(|| [&s.a, &s.b, &s.c].iter().all(|g| !g.win.minimized())), "group not restored");
    let now = together()?;
    ensure!(now.frame == g.frame.offset(70, -30), "restored at {:?}", now.frame);
    ensure!(groups()[1].frame == other.frame, "the other group moved");
    Ok(())
}

/// A dragged application that takes 40 ms to handle each move: the bar must not wait for it.
pub fn drag_heavy() -> Check {
    let a = TestWindow::new("Alpha", (300, 220, 800, 520), &["heavy=40"]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let _p = Instance::start();
    order(&format!("group {} {}", a.win.0, b.win.0));
    let g = steady()?;
    let (x, y) = g.tab_point(0);
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");
    pause(400);
    let bar = g.bar.ok_or("no bar")?;
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop = done.clone();
    let lead = a.win;
    let watch = spawn(move || {
        let (mut apart, mut worst, mut moves) = (Instant::now(), Duration::ZERO, 0);
        let mut last = lead.rect();
        while !stop.load(Ordering::Relaxed) {
            let (b, v) = (bar.rect().unwrap_or_default(), lead.visible_rect().unwrap_or_default());
            if b.l == v.l && b.r == v.r {
                apart = Instant::now();
            }
            worst = worst.max(apart.elapsed());
            moves += i32::from(lead.rect() != last);
            last = lead.rect();
            pause(1);
        }
        (worst, moves)
    });
    let mut h = Hold::title_bar(g.frame);
    for _ in 0..3 {
        h.by(200, 0, 50);
        h.by(-200, 0, 50);
    }
    done.store(true, Ordering::Relaxed);
    drop(h);
    let (worst, moves) = watch.join().map_err(|_| "watch stopped")?;
    println!("    bar apart from the window for {} ms at most, over {moves} moves", worst.as_millis());
    ensure!(moves > 10, "the window hardly moved: {moves}");
    ensure!(worst < Duration::from_millis(30), "the bar waited for the application");
    pause(300);
    steady()?;
    Ok(())
}
