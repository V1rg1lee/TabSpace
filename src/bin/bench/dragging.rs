//! Scenarios for group drags: what happens to the inactive windows during and after the gesture.

use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, PostMessageW, WM_APP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
};

/// Mouse button held on a title bar, released with its value even if a check fails.
pub struct Hold {
    at: (i32, i32),
}

impl Drop for Hold {
    fn drop(&mut self) {
        button(MOUSEEVENTF_LEFTUP);
    }
}

impl Hold {
    pub fn on(at: (i32, i32)) -> Self {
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
    pub fn rest(self) {
        pause(200);
    }
    /// Goes to a place of the screen.
    pub fn to(&mut self, (x, y): (i32, i32), steps: i32) {
        self.by(x - self.at.0, y - self.at.1, steps);
    }
    pub fn by(&mut self, dx: i32, dy: i32, steps: i32) {
        let from = self.at;
        for i in 1..=steps {
            move_to(from.0 + dx * i / steps, from.1 + dy * i / steps);
            pause(8);
        }
        self.at = (from.0 + dx, from.1 + dy);
    }
}

/// Given up on a screen of another density: the size comes back too, even when the application changes it late.
pub fn density() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &["dpi-late=60"]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let here = Monitor::at_rect(a.start);
    let Some(there) = Monitor::all().into_iter().map(Monitor::at_rect).find(|m| m.dpi != here.dpi) else {
        println!("    skipped: screens of the same density");
        return Ok(());
    };
    let _p = Instance::start();
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    let g = steady()?;
    let (x, y) = g.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active: {}", front());
    let home = steady()?.frame;
    let middle = ((there.full.l + there.full.r) / 2, (there.full.t + there.full.b) / 2);
    // Each time, the application takes 60 ms more to follow the density.
    for i in 0..8 {
        let mut h = Hold::on(steady()?.empty_point()?);
        h.to(middle, 16);
        pause(300);
        keys(&[VK_ESCAPE]);
        pause(100);
        drop(h);
        // Longer than the application takes.
        pause(1000);
        let now = together()?.frame;
        ensure!(now == home, "round {i}: {now:?} instead of {home:?}");
    }
    Ok(())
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
        let (x, y) = g.tab_point(1)?;
        let (bx, by) = one()?.tab_point(1)?;
        ensure!((bx, by) == (x, y), "the group should be back at {now:?}, tab at {bx},{by}");
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "round {round}: Beta not active ({})", front());
        ensure!(until(|| s.b.win.visible_rect() == Some(now)), "Beta at {:?}, not {now:?}", s.b.win.visible_rect());
        together()?;
        let (x, y) = one()?.tab_point(0)?;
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
        pause(1000);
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
    let (x, y) = g.tab_point(0)?;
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
    ensure!(matches!(s.app.0.try_wait(), Ok(None)), "TabSpace stopped");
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
    let (x, y) = g.tab_point(0)?;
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

/// How TabSpace is killed in the middle of a drag.
#[derive(Clone, Copy, PartialEq)]
enum End {
    Alone,
    /// With all the processes it started.
    Tree,
    /// With its guardian: only the next start can repair.
    Everything,
}

fn crash(end: End) -> Check {
    let without_guard = end == End::Everything;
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
    let t = Instant::now();
    if end == End::Tree {
        ensure!(reliability::kill_tree(s.app.0.id()), "TabSpace not killed");
    }
    let _ = s.app.0.kill();
    let _ = s.app.0.wait();
    drop(h);
    if without_guard {
        pause(400);
        ensure!(!on_screen(s.b.win), "Beta came back on its own: the test proves nothing");
        s.app = Instance::start();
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
    crash(End::Alone)
}

pub fn drag_and_double_crash() -> Check {
    crash(End::Everything)
}

pub fn drag_and_tree_kill() -> Check {
    crash(End::Tree)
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
        let (x, y) = g.tab_point(i)?;
        click(x, y);
        ensure!(until(|| win::foreground() == w), "tab {i} not active");
        let g = steady()?;
        let mut h = Hold::title_bar(g.frame);
        h.by(60, 160, 24);
        alone(&g, w)?;
        drop(h);
        let g = together()?;
        ensure!(!g.max && g.frame.t > before.t.min(100), "still maximized: {g:?}");
        let (x, y) = g.tab_point(0)?;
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
    let mut h = Hold::on(g.empty_point()?);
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

/// Group put on an edge by its bar: Escape, another tab, then back to its own size by the bar or by the title bar.
pub fn docked_and_back() -> Check {
    let s = trio()?;
    let home = one()?.frame;
    let m = Monitor::at_rect(home);
    // SAFETY: class name alive during the call, no window name.
    let announced = || unsafe { !FindWindowW(win::wide("TabSpaceDock").as_ptr(), std::ptr::null()).is_null() };
    let size = |r: Rect| (r.w(), r.h());
    let mut h = Hold::on(one()?.empty_point()?);
    h.to((m.full.l + 900, m.full.t), 16);
    ensure!(until(announced), "the place at the top is not announced");
    h.rest();
    ensure!(until(|| one().is_ok_and(|g| g.max)), "not maximized: {:?}", one()?);
    let full = together()?.frame;
    ensure!(!announced(), "the announced place stays on screen");

    let mut h = Hold::on(one()?.empty_point()?);
    h.by(-200, 200, 16);
    ensure!(until(|| !s.a.win.zoomed()), "still maximized while dragged");
    keys(&[VK_ESCAPE]);
    pause(100);
    drop(h);
    ensure!(until(|| one().is_ok_and(|g| g.max)), "Escape did not maximize it again: {:?}", one()?);
    ensure!(together()?.frame == full, "maximized elsewhere after Escape");

    // With another tab in front, the maximized window is not the one that is dragged.
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "Beta not active");
    let mut h = Hold::on(steady()?.empty_point()?);
    h.by(-200, 200, 16);
    alone(&one()?, s.b.win)?;
    keys(&[VK_ESCAPE]);
    pause(100);
    drop(h);
    let g = together()?;
    ensure!(g.max && g.frame == full, "Escape with another tab in front: {g:?}");
    let mut h = Hold::on(g.empty_point()?);
    h.by(-200, 200, 16);
    alone(&one()?, s.b.win)?;
    h.rest();
    let g = together()?;
    ensure!(!g.max && size(g.frame) == size(home), "pulled from the top: {:?} instead of {home:?}", g.frame);

    // An edge that leads to another screen docks nothing: the other one is used.
    let shared = Monitor::all().iter().any(|s| s.contains(m.full.l - 1, m.full.t + 500));
    let (edge, x) = if shared { ("right", m.full.r - 1) } else { ("left", m.full.l) };
    let side = (x, m.full.t + 500);
    if shared {
        let mut h = Hold::on(g.empty_point()?);
        h.to((m.full.l, side.1), 16);
        pause(300);
        ensure!(!announced(), "a place is announced on the way to another screen");
        keys(&[VK_ESCAPE]);
        pause(100);
        drop(h);
        let now = together()?.frame;
        ensure!(now == g.frame, "after Escape on the way to another screen: {now:?} instead of {:?}", g.frame);
    }
    let mut h = Hold::on(g.empty_point()?);
    h.to(side, 16);
    ensure!(until(announced), "the place on the {edge} is not announced");
    keys(&[VK_ESCAPE]);
    pause(100);
    drop(h);
    let now = together()?.frame;
    ensure!(now == g.frame && !announced(), "after Escape at the edge: {now:?} instead of {:?}", g.frame);

    let mut h = Hold::on(g.empty_point()?);
    h.to(side, 16);
    h.rest();
    let half = together()?.frame;
    let middle = m.work.l + m.work.w() / 2;
    let (l, r) = if shared { (middle, m.work.r) } else { (m.work.l, middle) };
    ensure!((half.l, half.b, half.r) == (l, m.work.b, r), "not the {edge} half: {half:?}");
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
    let mut h = Hold::title_bar(steady()?.frame);
    h.by(160, 60, 14);
    alone(&one()?, s.a.win)?;
    h.rest();
    let g = together()?;
    ensure!(size(g.frame) == size(home), "pulled by the title bar: {:?} instead of {home:?}", g.frame);
    Ok(())
}

/// Two groups: a drag leaves the other one alone. Then minimize without waiting after a drag.
pub fn drag_two_groups() -> Check {
    let s = trio()?;
    let d = TestWindow::new("Delta", (1000, 500, 500, 360), &[]);
    let e = TestWindow::new("Epsilon", (1040, 540, 500, 360), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    ensure!(until(|| groups().len() == 2), "second group missing");
    pause(1000);
    let other = groups()[1].clone();
    order(&format!("select {}", s.a.win.0));
    let (x, y) = one()?.tab_point(0)?;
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
    let (x, y) = g.tab_point(0)?;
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

/// What the user sees of the group while its active application is frozen.
#[derive(PartialEq, Clone, Debug)]
struct Sight {
    front: String,
    ghost: Option<Rect>,
    lead: (bool, bool, Rect),
    others: Vec<(bool, Rect)>,
    tabs: usize,
}

fn sight(lead: Win, others: &[Win], tabs: usize) -> Sight {
    let at = |w: Win| w.visible_rect().unwrap_or_default();
    Sight {
        front: win::foreground().class(),
        ghost: ghost(lead).map(at),
        lead: (lead.visible(), lead.hung(), at(lead)),
        others: others.iter().map(|&w| (on_screen(w), at(w))).collect(),
        tabs,
    }
}

/// Window that Windows shows in place of an application that no longer responds.
fn ghost(of: Win) -> Option<Win> {
    let mut found = None;
    let mut w = std::ptr::null_mut();
    loop {
        // SAFETY: zero-terminated class; the walk ends with null.
        w = unsafe { FindWindowExW(std::ptr::null_mut(), w, win::wide("Ghost").as_ptr(), std::ptr::null()) };
        if w.is_null() {
            return found;
        }
        let it = Win::from_hwnd(w);
        if it.visible() && it.title().starts_with(&of.title()) {
            found = Some(it);
        }
    }
}

/// The active application freezes for 9 s in the middle of a drag.
///
/// Whatever Windows does with it, the other windows of the group stay out of sight until the release, no tab is
/// lost, and everything is in place once the application responds again.
fn lead_hangs(by_the_bar: bool) -> Check {
    let s = trio()?;
    let g = one()?;
    let others = [s.b.win, s.c.win];
    let mut h = if by_the_bar { Hold::on(g.empty_point()?) } else { Hold::title_bar(g.frame) };
    h.by(60, 40, 12);
    alone(&g, s.a.win)?;
    // SAFETY: private message of our own test window, without pointer.
    unsafe { PostMessageW(s.a.win.hwnd(), WM_APP + 7, 9000, 0) };
    let t = Instant::now();
    let (mut last, mut seen) = (None, Vec::new());
    let mut step = 0;
    while t.elapsed() < Duration::from_millis(7500) {
        h.by(if step / 25 % 2 == 0 { 8 } else { -8 }, 0, 1);
        step += 1;
        pause(12);
        let tabs = if step % 25 == 0 { groups().first().map_or(0, |g| g.tabs.len()) } else { 0 };
        let mut now = sight(s.a.win, &others, tabs);
        if now.others.iter().any(|o| o.0) {
            seen.push(t.elapsed().as_millis());
        }
        if tabs == 0 {
            now.tabs = last.as_ref().map_or(3, |l: &Sight| l.tabs);
        }
        if last.as_ref() != Some(&now) {
            if env::var_os("BENCH_VERBOSE").is_some() {
                println!("    {:>5} ms {now:?}", t.elapsed().as_millis());
            }
            last = Some(now);
        }
    }
    drop(h);
    let lost = groups().first().map_or(0, |g| g.tabs.len());
    ensure!(until_ms(6000, || !s.a.win.hung() && ghost(s.a.win).is_none()), "Alpha still frozen");
    // Windows drops simulated input while a ghost window is in front, the release included.
    pause(200);
    button(MOUSEEVENTF_LEFTUP);
    ensure!(seen.is_empty(), "an inactive window was on screen for {} readings, from {} ms on", seen.len(), seen[0]);
    ensure!(lost == 3, "{lost} tabs left while Alpha was frozen");
    pause(600);
    together()?;
    Ok(())
}

pub fn until_ms(ms: u64, mut f: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(ms) {
        if f() {
            return true;
        }
        pause(20);
    }
    f()
}

pub fn lead_hangs_by_the_bar() -> Check {
    lead_hangs(true)
}

pub fn lead_hangs_by_the_title() -> Check {
    lead_hangs(false)
}

/// Freezes the active application until Windows shows a ghost window in its place.
fn freeze(s: &Set, g: &GroupView, ms: usize) -> Check {
    // SAFETY: private message of our own test window, without pointer.
    unsafe { PostMessageW(s.a.win.hwnd(), WM_APP + 7, ms, 0) };
    pause(100);
    // Windows calls an application frozen only once it owes an answer to the user.
    let (x, y) = (g.frame.l + 300, g.frame.t + 200);
    click(x, y);
    let mut turn = 0;
    let shown = until_ms(9000, || {
        turn += 1;
        move_to(x + turn % 40, y);
        // Another click after a while, as an impatient user does.
        if turn % 50 == 0 && !s.a.win.hung() {
            click(x, y);
        }
        ghost(s.a.win).is_some()
    });
    ensure!(shown, "Windows shows no ghost window");
    Ok(())
}

/// An inactive window shows if it is on screen anywhere but exactly under the active one.
fn exposed(lead: Win, others: &[Win]) -> usize {
    others.iter().filter(|o| on_screen(**o) && o.visible_rect() != lead.visible_rect()).count()
}

/// The group is grabbed by its bar, twice, while its active application is already frozen.
///
/// Windows drops simulated clicks while a ghost window is in front: the messages of the mouse go straight to
/// TabSpace.
pub fn grab_frozen() -> Check {
    let s = trio()?;
    let g = one()?;
    let others = [s.b.win, s.c.win];
    freeze(&s, &g, 12_000)?;
    pause(300);
    let (bar, control) = (g.bar.ok_or("no bar")?, reliability::control());
    let at = g.empty_point()?;
    let r = bar.rect().ok_or("no bar")?;
    // SAFETY: mouse messages without pointer, to the windows of the bench's TabSpace.
    let post =
        |w: Win, m: u32, x: i32, y: i32| unsafe { PostMessageW(w.hwnd(), m, 0, (y << 16 | x & 0xffff) as isize) };
    let mut seen = 0;
    for turn in 0..2 {
        move_to(at.0, at.1);
        pause(20);
        post(bar, WM_LBUTTONDOWN, at.0 - r.l, at.1 - r.t);
        pause(30);
        for i in 1..=40 {
            move_to(at.0 + 5 * i, at.1 + 3 * i);
            post(control, WM_MOUSEMOVE, 0, 0);
            pause(12);
            seen += usize::from(exposed(s.a.win, &others) > 0);
        }
        post(control, WM_LBUTTONUP, 0, 0);
        for _ in 0..20 {
            pause(12);
            seen += usize::from(exposed(s.a.win, &others) > 0);
        }
        if env::var_os("BENCH_VERBOSE").is_some() {
            println!("    turn {turn}: {:?}, bar {:?}", sight(s.a.win, &others, 0), bar.rect());
        }
    }
    let tabs = one()?.tabs.len();
    // The user can still go to an application that responds.
    let t = Instant::now();
    order(&format!("select {}", s.b.win.0));
    let switched = until(|| on_screen(s.b.win) && one().is_ok_and(|g| g.active == Some(s.b.win)));
    println!("    other tab shown in {} ms while the first one is frozen", t.elapsed().as_millis());
    ensure!(until_ms(12_000, || !s.a.win.hung() && ghost(s.a.win).is_none()), "Alpha still frozen");
    ensure!(seen == 0, "an inactive window showed beside the frozen one in {seen} readings of 120");
    ensure!(tabs == 3, "{tabs} tabs left while Alpha was frozen");
    ensure!(switched, "Beta could not be chosen while Alpha was frozen");
    pause(600);
    together()?;
    Ok(())
}

/// Frozen without any drag: the other windows leave, so that moving the ghost window uncovers nothing, and come
/// back when the application responds again.
pub fn frozen_at_rest() -> Check {
    let s = trio()?;
    let g = one()?;
    let others = [s.b.win, s.c.win];
    freeze(&s, &g, 8_000)?;
    ensure!(until(|| !others.iter().any(|&w| on_screen(w))), "inactive windows still behind the ghost window");
    ensure!(one()?.tabs.len() == 3, "a tab was lost: {:?}", one()?);
    ensure!(until_ms(9000, || !s.a.win.hung() && ghost(s.a.win).is_none()), "Alpha still frozen");
    let g2 = together()?;
    ensure!(g2.frame == g.frame, "the group moved from {:?} to {:?}", g.frame, g2.frame);
    Ok(())
}
