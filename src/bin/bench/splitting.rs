//! Scenarios of the split view: several tabs of a group visible at once.

use super::commanding::{asks, cli};
use super::dragging::Hold;
use super::reliability::{PanelAllowed, panel, uncovered};
use super::spaces::{Desktops, PREFIX, arrived, find};
use super::*;
use tabspace::model::split::{Axis, Split};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, WM_APP, WM_CHAR};

/// What TabSpace says of the layout of a group.
#[derive(Debug, Clone)]
pub struct SplitView {
    pub split: Split<Win>,
    pub gap: i32,
    pub dividers: Vec<Win>,
}

impl SplitView {
    pub fn read(line: &str) -> Option<Self> {
        let get = |k: &str| line.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or_default();
        let part = |p: &str| p.split_once(':').and_then(|(w, n)| Some((Win(w.parse().ok()?), n.parse().ok()?)));
        let panes: Vec<(Win, u32)> = get("panes=").split(',').filter_map(part).collect();
        let mut split = Split::with_parts(Axis::parse(get("axis="))?, &panes)?;
        if let Some(shape) = line.split_whitespace().find_map(|s| s.strip_prefix("shape=")) {
            let saved = Split::<usize>::read(&shape.replace(',', " "))?;
            if !saved.is_flat() {
                split = saved.map(|i| Some(panes.get(i)?.0))?;
            }
        }
        split.expand(get("expanded=") == "true");
        let dividers = get("dividers=").split(',').filter_map(|w| w.parse().ok()).map(Win).collect();
        Some(Self { split, gap: get("gap=").parse().ok()?, dividers })
    }
}

pub fn view(g: &GroupView) -> Result<&SplitView, String> {
    g.split.as_ref().ok_or_else(|| format!("the group has no split view: {g:?}"))
}

/// Checks everything that shows: each visible tab in its place, the separators between them, nothing else over them.
fn well_laid(g: &GroupView) -> Check {
    let v = view(g)?;
    let lead = g.active.ok_or("no active tab")?;
    ensure!(v.split.holds(lead), "the active tab has no pane: {g:?}");
    let shown: Vec<Win> = if v.split.is_expanded() { vec![lead] } else { v.split.panes().collect() };
    for &w in &shown {
        let (is, to) = (w.visible_rect().unwrap_or_default(), v.split.place_of(w, g.frame, v.gap).unwrap_or_default());
        ensure!(is.close_to(to, 1), "pane at {is:?} instead of {to:?}: {g:?}");
    }
    let seps = v.split.separators(g.frame, v.gap);
    ensure!(seps.len() == v.dividers.len(), "{} separators for {}: {g:?}", v.dividers.len(), seps.len());
    for (d, to) in v.dividers.iter().zip(seps) {
        ensure!(d.visible() && d.rect() == Some(to), "separator at {:?} instead of {to:?}", d.rect());
        ensure!(shown.iter().all(|&w| in_front(*d, w)), "a visible tab covers the separator");
    }
    let bar = g.bar.ok_or("no bar")?;
    for &w in &shown {
        ensure!(in_front(w, bar), "the bar covers a visible tab");
    }
    for &(w, r) in g.tabs.iter().filter(|t| !shown.contains(&t.0)) {
        ensure!(shown.iter().all(|&s| in_front(s, w)), "a hidden tab covers a visible one: {g:?}");
        let out = single_shadow() && !g.max && !Monitor::shows(r);
        ensure!(
            if single_shadow() && !g.max { out } else { g.frame.covers(r) || r.close_to(g.frame, 1) },
            "a hidden tab shows around the group: {r:?} {g:?}"
        );
    }
    let r = bar.rect().unwrap_or_default();
    ensure!(g.shown && bar.visible() && r.covers(g.strip()), "bar {r:?} for a frame {:?}", g.frame);
    // Nothing of another program between the visible tabs, from the lowest one to the active one.
    let lowest = shown.iter().find(|&&w| shown.iter().all(|&o| o == w || in_front(o, w))).copied().unwrap_or(lead);
    let between: Vec<String> = win::above(lowest)
        .take_while(|&w| lowest != lead && w != lead)
        .filter(|w| w.visible() && !shown.contains(w))
        .map(Win::class)
        .collect();
    ensure!(between.is_empty(), "between the visible tabs: {between:?}");
    Ok(())
}

/// Waits for the layout to be right.
pub fn laid() -> Result<GroupView, String> {
    pause(200);
    until(|| one().is_ok_and(|g| well_laid(&g).is_ok()));
    let g = one()?;
    well_laid(&g)?;
    Ok(g)
}

fn middle(w: Win) -> (i32, i32) {
    let r = w.visible_rect().unwrap_or_default();
    ((r.l + r.r) / 2, (r.t + r.b) / 2)
}

/// Three tabs, the first two side by side, and the keyboard in the first.
fn halves(axis: &str) -> Result<Set, String> {
    let s = trio()?;
    order(&format!("pane show {} {axis}", s.b.win.0));
    let g = laid()?;
    ensure!(g.active == Some(s.a.win) && win::foreground() == s.a.win, "the keyboard moved ({}): {g:?}", front());
    ensure!(view(&g)?.split.panes().eq([s.a.win, s.b.win]), "wrong tabs: {g:?}");
    Ok(s)
}

/// Moves the pointer to an entry of an open menu of `app`, until Windows highlights it.
pub fn hover_menu(app: &Instance, label: &str) -> Check {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetMenuItemCount, GetMenuItemRect, GetMenuState, GetMenuStringW, HMENU, MF_BYPOSITION,
        MF_HILITE, MN_GETHMENU, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
    };
    let mut found = None;
    let mut labels = Vec::new();
    let ready = until(|| {
        let mut after = std::ptr::null_mut();
        labels.clear();
        loop {
            // SAFETY: class name lives for this call. Ignore all other processes.
            after =
                unsafe { FindWindowExW(std::ptr::null_mut(), after, win::wide("#32768").as_ptr(), std::ptr::null()) };
            if after.is_null() {
                return false;
            }
            let w = Win::from_hwnd(after);
            if !w.visible() || w.owner_ids().0 != app.0.id() {
                continue;
            }
            let mut handle = 0;
            // SAFETY: bounded read of the popup handle. Both buffers are local to the calls.
            unsafe {
                if SendMessageTimeoutW(after, MN_GETHMENU, 0, 0, SMTO_ABORTIFHUNG, 100, &mut handle) == 0 {
                    continue;
                }
                let menu = handle as HMENU;
                for i in 0..GetMenuItemCount(menu) {
                    let mut buf = [0u16; 128];
                    let n = GetMenuStringW(menu, i as u32, buf.as_mut_ptr(), 128, MF_BYPOSITION);
                    let name = String::from_utf16_lossy(&buf[..n as usize]);
                    let mut r = RECT::default();
                    if name == label && GetMenuItemRect(std::ptr::null_mut(), menu, i as u32, &mut r) != 0 {
                        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                        if WindowFromPoint(POINT { x, y }) == after {
                            if found != Some((x, y)) {
                                move_to(x, y);
                                found = Some((x, y));
                            }
                            let state = GetMenuState(menu, i as u32, MF_BYPOSITION);
                            return state != u32::MAX && state & MF_HILITE != 0;
                        }
                    }
                    labels.push(name);
                }
            }
        }
    });
    ensure!(ready, "menu entry {label} missing: {labels:?}");
    Ok(())
}

/// Use the actual tab menu, then move both tracks of a four-pane grid.
pub fn grid() -> Check {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP};
    let s = trio()?;
    let d = TestWindow::new("Delta", (250, 250, 600, 400), &[]);
    order(&format!("add {} {}", s.a.win.0, d.win.0));
    let g = steady()?;
    ensure!(g.tabs.len() == 4, "four tabs expected");
    let (x, y) = g.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "first tab not active");
    let g = steady()?;
    let (x, y) = g.tab_point(0)?;
    move_to(x, y);
    // SAFETY: the hit test has no output pointer.
    let at = Win::from_hwnd(unsafe { WindowFromPoint(POINT { x, y }) });
    ensure!(Some(at) == g.bar, "tab menu target covered");
    only_ours(at, "a tab menu");
    button(MOUSEEVENTF_RIGHTDOWN);
    button(MOUSEEVENTF_RIGHTUP);
    hover_menu(&s.app, "Split view")?;
    hover_menu(&s.app, "2 × 2 grid")?;
    ensure!(win::foreground() == reliability::control(), "menu no longer has the keyboard");
    keys(&[VK_RETURN]);
    ensure!(until(|| one().is_ok_and(|g| g.split.is_some_and(|s| s.split.is_grid()))), "grid not selected");
    let g = laid()?;
    let v = view(&g)?;
    ensure!(v.dividers.len() == 3 && v.split.panes().eq([s.a.win, s.b.win, s.c.win, d.win]), "unexpected grid: {g:?}");
    let before = places(&g);
    ensure!((before[0].w() - before[1].w()).abs() <= 1 && (before[0].h() - before[2].h()).abs() <= 1, "unequal grid");
    for (i, dx, dy) in [(0, 40, 0), (1, 0, 24)] {
        let g = laid()?;
        let p = on_separator(&g, i)?;
        drag(p, (p.0 + dx, p.1 + dy), 16);
        let after = places(&laid()?);
        ensure!(
            after.len() == 4
                && after[0].r == after[2].r
                && after[1].l == after[3].l
                && after[0].b == after[1].b
                && after[2].t == after[3].t,
            "tracks separated: {after:?}"
        );
        ensure!(
            (after[0].w() - before[0].w() - 40).abs() <= 1 && (after[0].h() - before[0].h() - dy).abs() <= 1,
            "wrong track movement: {before:?} -> {after:?}"
        );
    }
    let resized = places(&laid()?);
    let p = middle(d.win);
    click(p.0, p.1);
    ensure!(until(|| win::foreground() == d.win), "bottom right pane did not take focus");
    let g = laid()?;
    ensure!(g.active == Some(d.win) && places(&g) == resized, "focusing a pane changed the grid");
    order(&format!("pane close {}", d.win.0));
    ensure!(steady()?.split.is_none(), "grid still open");
    Ok(())
}

/// Two tabs side by side, then one above the other: clicks, a hidden tab that takes a place, and back to one tab.
pub fn two_panes() -> Check {
    let s = trio()?;
    let before = one()?.frame;
    drop(s);
    for axis in ["row", "column"] {
        let s = halves(axis)?;
        let g = one()?;
        ensure!(g.frame.close_to(before, 1), "the group moved: {:?} instead of {before:?}", g.frame);
        // A click in the other visible tab gives it the keyboard, and nothing moves.
        s.b.heard();
        let (x, y) = middle(s.b.win);
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "Beta does not have the keyboard ({})", front());
        keys(&[b'A'.into()]);
        let g = laid()?;
        ensure!(g.active == Some(s.b.win) && g.frame.close_to(before, 1), "after the click: {g:?}");
        let heard = s.b.heard();
        ensure!(heard.iter().any(|l| l.starts_with("key")), "key not received: {heard:?}");
        // A tab that was hidden takes the place of the one in use.
        let (x, y) = g.tab_point(2)?;
        click(x, y);
        ensure!(until(|| win::foreground() == s.c.win), "Gamma does not have the keyboard ({})", front());
        let g = laid()?;
        ensure!(view(&g)?.split.panes().eq([s.a.win, s.c.win]), "Gamma did not replace Beta: {g:?}");
        // The tab of a visible window only gives it the keyboard.
        let (x, y) = g.tab_point(0)?;
        click(x, y);
        ensure!(until(|| win::foreground() == s.a.win), "Alpha does not have the keyboard ({})", front());
        let g = laid()?;
        ensure!(view(&g)?.split.panes().eq([s.a.win, s.c.win]), "the layout changed: {g:?}");
        order(&format!("pane close {}", s.a.win.0));
        let g = steady()?;
        ensure!(g.split.is_none() && g.active == Some(s.a.win) && g.frame.close_to(before, 1), "back: {g:?}");
    }
    Ok(())
}

fn places(g: &GroupView) -> Vec<Rect> {
    g.split.as_ref().map(|v| v.split.places(g.frame, v.gap).into_iter().map(|p| p.1).collect()).unwrap_or_default()
}

/// Point of a separator, away from its handle.
fn on_separator(g: &GroupView, i: usize) -> Result<(i32, i32), String> {
    let r = view(g)?.dividers.get(i).and_then(|d| d.rect()).ok_or("no separator")?;
    Ok(((r.l + r.r) / 2, (r.t + r.b) / 2 - if r.w() < r.h() { 60 } else { 0 }))
}

/// The separator in hand, its limits, Escape, and the double click that makes equal parts.
pub fn separator() -> Check {
    for axis in ["row", "column"] {
        let s = halves(axis)?;
        let row = axis == "row";
        let along = |r: Rect| if row { r.w() } else { r.h() };
        let push = |n: i32| if row { (n, 0) } else { (0, n) };
        let g = one()?;
        let before = places(&g);
        let least = scale(160, g.dpi());
        let mut h = Hold::on(on_separator(&g, 0)?);
        let (dx, dy) = push(45);
        h.by(dx, dy, 14);
        h.rest();
        let g = laid()?;
        let now = places(&g);
        ensure!(along(now[0]) == along(before[0]) + 45, "{axis}: {now:?} after {before:?}");
        // Escape gives back what was there when the button was pressed.
        let mut h = Hold::on(on_separator(&g, 0)?);
        let (dx, dy) = push(-120);
        h.by(dx, dy, 14);
        ensure!(until(|| one().is_ok_and(|g| places(&g) != now)), "{axis}: the separator does not follow");
        keys(&[VK_ESCAPE]);
        pause(100);
        drop(h);
        let g = laid()?;
        ensure!(places(&g) == now, "{axis}: after Escape {:?} instead of {now:?}", places(&g));
        // Far beyond both ends: each application keeps a usable size.
        for (far, small) in [(-3000, 0), (3000, 1)] {
            let g = one()?;
            let mut h = Hold::on(on_separator(&g, 0)?);
            let (dx, dy) = push(far);
            h.by(dx, dy, 10);
            h.rest();
            let now = laid()?;
            let n = along(places(&now)[small]);
            ensure!(now.frame == g.frame && n == least, "{axis}: smallest pane {n} instead of {least}");
        }
        let (x, y) = on_separator(&one()?, 0)?;
        click(x, y);
        click(x, y);
        ensure!(until(|| one().is_ok_and(|g| places(&g) == before)), "{axis}: not equal: {:?}", one());
        laid()?;
        ensure!(win::foreground() == s.a.win, "{axis}: the keyboard moved ({})", front());
    }
    Ok(())
}

/// The group moved by its bar, then by the title bar and by the borders of a visible tab.
pub fn moved() -> Check {
    let s = halves("row")?;
    let home = one()?;
    let parts = view(&home)?.split.clone();
    let same = |g: &GroupView| view(g).is_ok_and(|v| v.split == parts);
    let mut h = Hold::on(home.empty_point()?);
    h.by(130, 90, 16);
    h.by(-40, -30, 4);
    h.rest();
    let g = laid()?;
    ensure!(g.frame == home.frame.offset(90, 60) && same(&g), "by the bar: {g:?}");
    let mut h = Hold::on(g.empty_point()?);
    h.by(-150, 40, 12);
    keys(&[VK_ESCAPE]);
    pause(100);
    drop(h);
    let g = laid()?;
    ensure!(g.frame == home.frame.offset(90, 60) && same(&g), "Escape, by the bar: {g:?}");
    // By the title bar of the second one: the whole group follows.
    let title = |w: Win| w.visible_rect().map(|r| (r.l + 120, r.t + 14)).unwrap_or_default();
    let mut h = Hold::on(title(s.b.win));
    h.by(-70, -20, 14);
    h.rest();
    let g = laid()?;
    ensure!(g.frame == home.frame.offset(20, 40) && same(&g), "by a title bar: {g:?}");
    ensure!(g.active == Some(s.b.win), "Beta should have the keyboard: {g:?}");
    pause(600);
    let mut h = Hold::on(title(s.b.win));
    h.by(60, 50, 14);
    keys(&[VK_ESCAPE]);
    pause(100);
    drop(h);
    let g = laid()?;
    ensure!(g.frame == home.frame.offset(20, 40) && same(&g), "Escape, by a title bar: {g:?}");
    // An outer border: the group changes size, and the other tab does not.
    let before = places(&g);
    let r = before[1];
    let mut h = Hold::on((r.r + 3, (r.t + r.b) / 2));
    h.by(-60, 0, 12);
    h.rest();
    let g = laid()?;
    let now = places(&g);
    ensure!(now[0] == before[0] && now[1] == Rect { r: r.r - 60, ..r }, "outer border: {now:?} after {before:?}");
    // A border along both: they keep the same height.
    let mut h = Hold::on(((now[0].l + now[0].r) / 2, now[0].b + 3));
    h.by(0, 45, 12);
    h.rest();
    let g = laid()?;
    let last = places(&g);
    ensure!(
        (last[0], last[1]) == (Rect { b: now[0].b + 45, ..now[0] }, Rect { b: now[1].b + 45, ..now[1] }),
        "lower border: {last:?} after {now:?}"
    );
    Ok(())
}

/// Maximized, on a half of the screen, minimized: always the whole group.
pub fn states() -> Check {
    let s = halves("row")?;
    let home = one()?;
    s.a.win.show_async(SW_MAXIMIZE);
    pause(500);
    let g = laid()?;
    let m = Monitor::at_rect(g.frame);
    let full = Rect::new(m.work.l, m.work.t + scale(36, m.dpi), m.work.r, m.work.b);
    ensure!(g.max && g.frame == full && !s.a.win.zoomed(), "maximized: {g:?}");
    s.a.win.show_async(SW_MAXIMIZE);
    pause(500);
    let g = laid()?;
    ensure!(!g.max && g.frame.close_to(home.frame, 1), "back from maximized: {g:?}");
    // To the left edge by the bar, or to the right one if another screen touches the left, then away from it.
    let shared = Monitor::all().iter().any(|s| s.contains(m.full.l - 1, m.full.t + 500));
    let (middle, x) = ((m.work.l + m.work.r) / 2, if shared { m.full.r - 1 } else { m.full.l });
    let mut h = Hold::on(g.empty_point()?);
    h.to((x, 400), 16);
    pause(250);
    drop(h);
    let g = laid()?;
    let half = if shared { Rect { l: middle, ..full } } else { Rect { r: middle, ..full } };
    ensure!(g.frame.close_to(half, 1), "on a half: {:?} instead of {half:?}", g.frame);
    let mut h = Hold::on(g.empty_point()?);
    h.by(if shared { -300 } else { 300 }, 200, 16);
    h.rest();
    let g = laid()?;
    ensure!((g.frame.w(), g.frame.h()) == (home.frame.w(), home.frame.h()), "its own size: {g:?}");
    // By any of its visible tabs, the whole group is minimized, and comes back.
    let all = [&s.a, &s.b, &s.c];
    let dividers = view(&g)?.dividers.clone();
    for w in [&s.b, &s.a] {
        w.win.show_async(SW_MINIMIZE);
        ensure!(until(|| all.iter().all(|o| o.win.minimized())), "the whole group should minimize");
        ensure!(until(|| dividers.iter().all(|d| !d.visible())), "a separator stayed");
        // Alt releases the foreground lock, which the taskbar does not have to face.
        keys(&[VK_MENU]);
        keys(&[VK_MENU]);
        w.win.show_async(SW_RESTORE);
        w.win.activate();
        ensure!(until(|| all.iter().all(|o| !o.win.minimized())), "a window stayed minimized");
        let now = laid()?;
        ensure!(now.frame.close_to(g.frame, 1) && now.active == Some(w.win), "back: {now:?}");
    }
    Ok(())
}

/// What a group with visible tabs becomes when one of them goes away, by itself or not.
pub fn changes() -> Check {
    let mut s = halves("row")?;
    let d = TestWindow::new("Delta", (700, 500, 500, 320), &[]);
    let e = TestWindow::new("Epsilon", (720, 520, 500, 320), &[]);
    order(&format!("add {} {} {}", s.a.win.0, d.win.0, e.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 5)), "adding two tabs");
    order(&format!("pane close {}", s.a.win.0));
    order(&format!("select {}", s.a.win.0));
    let home = steady()?.frame;
    let show = |w: &TestWindow| {
        order(&format!("pane show {} row", w.win.0));
        laid()
    };
    // A visible application closes: the other one takes the room, and nothing else moves.
    show(&s.b)?;
    s.b.win.request_close();
    ensure!(until(|| !s.b.win.exists()), "Beta should close");
    let g = steady()?;
    ensure!(g.split.is_none() && g.active == Some(s.a.win) && g.frame.close_to(home, 1), "closed: {g:?}");
    // The one in use is killed.
    show(&s.c)?;
    let _ = s.a.child.kill();
    let _ = s.a.child.wait();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "the dead tab stayed");
    let g = steady()?;
    ensure!(g.split.is_none() && g.active == Some(win::foreground()), "killed ({}): {g:?}", front());
    ensure!(g.frame.close_to(home, 1), "killed, the group moved: {:?}", g.frame);
    // Taken out by the user, one of three visible tabs leaves its room to the others.
    order(&format!("select {}", s.c.win.0));
    steady()?;
    show(&d)?;
    order(&format!("pane add {}", e.win.0));
    let g = laid()?;
    ensure!(view(&g)?.split.len() == 3, "three tabs: {g:?}");
    order(&format!("detach {}", d.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "Delta should leave");
    // The detached window comes to the front, over the group: out of the way before looking.
    order(&format!("select {}", s.c.win.0));
    let g = laid()?;
    ensure!(view(&g)?.split.len() == 2 && g.frame.close_to(home, 1), "detached: {g:?}");
    // The group is undone: every window stays where it is.
    let was = places(&g);
    order(&format!("dissolve {}", s.c.win.0));
    ensure!(until(|| groups().is_empty()), "the group should disappear");
    pause(300);
    ensure!(s.c.win.visible() && e.win.visible() && d.win.visible(), "a window disappeared");
    let now = [s.c.win, e.win].map(|w| w.visible_rect().unwrap_or_default());
    ensure!(now.iter().all(|n| was.iter().any(|w| w.close_to(*n, 1))), "undone: {now:?}, panes {was:?}");
    Ok(())
}

/// Applications that need more room than half of the group, or that refuse any other size.
pub fn sizes() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 560), &["min=600x560"]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &["min=600x560"]);
    let c = TestWindow::new("Gamma", (300, 330, 500, 300), &["fixed"]);
    let d = TestWindow::new("Delta", (300, 330, 500, 300), &[]);
    let _p = Instance::start();
    order(&format!("group {} {} {} {}", a.win.0, b.win.0, c.win.0, d.win.0));
    order(&format!("select {}", a.win.0));
    pause(1200);
    let g = one()?;
    ensure!(g.active == Some(a.win), "Alpha not active: {g:?}");
    // One above the other, they need more than the height of the screen: refused, and nothing changes.
    order(&format!("pane show {} column", b.win.0));
    pause(300);
    let now = one()?;
    ensure!(now.split.is_none() && now.frame == g.frame, "should be refused: {now:?}");
    order(&format!("pane show {} row", c.win.0));
    pause(300);
    ensure!(one()?.split.is_none(), "a window of fixed size should be refused");
    // Side by side, there is room on the screen: the group grows.
    order(&format!("pane show {} row", b.win.0));
    let g = laid()?;
    let v = view(&g)?;
    ensure!(v.split.panes().eq([a.win, b.win]), "side by side: {g:?}");
    ensure!(places(&g).iter().all(|r| r.w() >= 570), "too small: {:?}", places(&g));
    // Beta gives its place to Delta, which accepts less: the separator goes further. Then Beta comes back.
    let press = |i: usize, w: &TestWindow| {
        let (x, y) = one()?.tab_point(i)?;
        click(x, y);
        ensure!(until(|| win::foreground() == w.win), "tab {i} not in use ({})", front());
        laid()
    };
    press(1, &b)?;
    let g = press(3, &d)?;
    ensure!(view(&g)?.split.panes().eq([a.win, d.win]), "Delta should be visible: {g:?}");
    let mut h = Hold::on(on_separator(&g, 0)?);
    h.by(250, 0, 12);
    h.rest();
    let small = places(&laid()?)[1].w();
    ensure!(small < 500, "Delta accepts less than {small}");
    let g = press(1, &b)?;
    ensure!(places(&g)[1].w() >= 570, "Beta needs more: {:?}", places(&g));
    // A window of fixed size keeps it in the pane of the one it replaces.
    let (x, y) = g.tab_point(2)?;
    click(x, y);
    ensure!(until(|| win::foreground() == c.win), "Gamma not in use ({})", front());
    pause(700);
    let g = one()?;
    let (r, to) = (c.win.visible_rect().unwrap_or_default(), places(&g)[1]);
    ensure!(to.covers(r) && (r.l, r.t) == (to.l, to.t), "a fixed window at {r:?} in {to:?}: {g:?}");
    Ok(())
}

/// A visible application stops responding while the group moves: the others go on, and it joins them when it is back.
pub fn frozen() -> Check {
    let s = halves("row")?;
    let g = one()?;
    // SAFETY: private message of our own test window, without pointer.
    let hang = |w: Win, ms: usize| unsafe { PostMessageW(w.hwnd(), WM_APP + 7, ms, 0) };
    for (w, name) in [(s.b.win, "the other one"), (s.c.win, "a hidden one"), (s.a.win, "the one in use")] {
        let from = one()?.frame;
        hang(w, 1800);
        pause(60);
        let t = Instant::now();
        let mut h = Hold::on(one()?.empty_point()?);
        h.by(60, 40, 12);
        h.by(-20, 20, 8);
        drop(h);
        let to = from.offset(40, 60);
        let quick = [s.a.win, s.b.win].into_iter().filter(|&o| o != w);
        let there = |o: Win| {
            let slot = one().ok().and_then(|g| g.split.and_then(|v| v.split.place_of(o, to, v.gap)));
            slot.is_some_and(|p| o.visible_rect() == Some(p))
        };
        for o in quick {
            ensure!(until(|| there(o)), "{name} frozen: {:?} for {to:?}", o.visible_rect());
        }
        println!("    {name} frozen: the others in place {} ms after the start", t.elapsed().as_millis());
        ensure!(t.elapsed() < Duration::from_millis(1500), "{name} frozen: the group waited for it");
        pause(1800u64.saturating_sub(t.elapsed().as_millis() as u64) + 300);
        let g = laid()?;
        ensure!(g.frame.close_to(to, 1), "{name} frozen: {:?} instead of {to:?}", g.frame);
    }
    ensure!(view(&one()?)?.split == view(&g)?.split, "the layout changed");
    Ok(())
}

/// The other commands, with up to four visible tabs.
pub fn commands() -> Check {
    let s = halves("row")?;
    let d = TestWindow::new("Delta", (700, 500, 500, 320), &[]);
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    order(&format!("add {} {}", a.0, d.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 4)), "adding Delta");
    let order_of = |g: &GroupView| view(g).map(|v| v.split.panes().collect::<Vec<Win>>());
    order(&format!("select {}", a.0));
    laid()?;
    order(&format!("pane close {}", a.0));
    order(&format!("select {}", a.0));
    steady()?;
    for (i, w) in [b, c, d.win].into_iter().enumerate() {
        order(&format!("pane {} {} row", if i == 0 { "show" } else { "add" }, w.0));
        let g = laid()?;
        ensure!(view(&g)?.split.len() == i + 2, "{} visible tabs: {g:?}", i + 2);
    }
    // A new pane stands beside the one in use.
    ensure!(order_of(&one()?)? == [a, d.win, c, b], "order: {:?}", one());
    let step = |verb: &str, want: Win| {
        order(&format!("pane {verb} {}", a.0));
        ensure!(until(|| win::foreground() == want), "{verb}: {}", front());
        laid()
    };
    step("next", d.win)?;
    step("next", c)?;
    step("previous", d.win)?;
    order(&format!("pane swap {}", a.0));
    ensure!(order_of(&laid()?)? == [a, c, d.win, b], "swapped: {:?}", one());
    order(&format!("pane rotate {}", a.0));
    let g = laid()?;
    ensure!(view(&g)?.split.axis() == Axis::Column, "turned: {g:?}");
    // The one in use alone, for a while. The keyboard can still go from one to the next.
    order(&format!("pane expand {}", a.0));
    let g = laid()?;
    ensure!(d.win.visible_rect().is_some_and(|r| r.close_to(g.frame, 1)), "expanded: {g:?}");
    step("next", b)?;
    order(&format!("pane restore {}", a.0));
    let g = laid()?;
    ensure!(!view(&g)?.split.is_expanded() && order_of(&g)? == [a, c, d.win, b], "restored: {g:?}");
    order(&format!("pane remove {}", c.0));
    ensure!(order_of(&laid()?)? == [a, d.win, b], "removed: {:?}", one());
    order(&format!("pane remove {}", b.0));
    let g = laid()?;
    ensure!(order_of(&g)? == [a, d.win] && g.active == Some(win::foreground()), "the one in use removed: {g:?}");
    order(&format!("pane remove {}", a.0));
    let g = steady()?;
    ensure!(g.split.is_none() && g.active == Some(d.win), "a single one left: {g:?}");
    Ok(())
}

/// The same through the command line, with the reasons of the refusals, then Mission Control and the switcher: both show
/// every pane at its place, and a click on one of them goes there.
pub fn seen_elsewhere() -> Check {
    let s = trio()?;
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    order(&format!("select {}", a.0));
    steady()?;
    let refused = |words: &[&str], why: &str| {
        let (code, text) = cli(words);
        ensure!(code != 0 && text.contains(why), "{words:?}: {code} {text}");
        Ok(())
    };
    refused(&["layout", "swap-panes"], "one tab at a time")?;
    asks(&["layout", "split-left-right"])?;
    let g = laid()?;
    ensure!(view(&g)?.split.panes().next() == Some(a) && view(&g)?.split.len() == 2, "side by side: {g:?}");
    asks(&["layout", "rotate"])?;
    ensure!(view(&laid()?)?.split.axis() == Axis::Column, "not turned: {:?}", one());
    asks(&["layout", "split-left-right"])?;
    ensure!(view(&laid()?)?.split.axis() == Axis::Row, "not turned back: {:?}", one());
    asks(&["layout", "toggle-expanded"])?;
    ensure!(view(&laid()?)?.split.is_expanded(), "not expanded: {:?}", one());
    asks(&["layout", "toggle-expanded"])?;
    let g = laid()?;
    let v = view(&g)?.clone();
    ensure!(!v.split.is_expanded(), "still expanded: {g:?}");
    let other = v.split.beside(a, true).ok_or("a single pane")?;
    let hidden = if other == b { c } else { b };
    let place = |w: Win| g.tabs.iter().position(|t| t.0 == w).map_or(0, |i| i + 1).to_string();
    refused(&["layout", "add-pane", &place(other)], "visible already")?;

    // Mission Control.
    asks(&["mission-control", "open"])?;
    let panes = |key: &str| -> Vec<(Win, Rect)> {
        let read = |l: &str| {
            let (w, r) = l.strip_prefix(key)?.trim().split_once(' ')?;
            let n: Vec<i32> = r.split(',').filter_map(|n| n.parse().ok()).collect();
            Some((Win(w.parse().ok()?), Rect::new(*n.first()?, *n.get(1)?, *n.get(2)?, *n.get(3)?)))
        };
        dump().lines().filter_map(read).filter(|p| p.0 == a || p.0 == other || p.0 == hidden).collect()
    };
    let beside = |all: &[(Win, Rect)]| matches!(all, [(x, l), (y, r)] if *x == a && *y == other && l.r <= r.l && l.t == r.t && (l.w() - r.w()).abs() <= 2);
    ensure!(until(|| beside(&panes("ov-pane"))), "Mission Control shows {:?}", panes("ov-pane"));
    let to = |r: Rect| ((r.l + r.r) / 2, (r.t + r.b) / 2);
    pause(300);
    let (x, y) = to(panes("ov-pane")[1].1);
    move_to(x, y);
    click(x, y);
    ensure!(until(|| win::foreground() == other), "the pane clicked in Mission Control is not in use: {}", front());
    let g = laid()?;
    ensure!(g.active == Some(other) && view(&g)?.split == v.split, "the layout changed: {g:?}");

    // The switcher.
    asks(&["switcher", "open"])?;
    ensure!(until(|| win::foreground().class() == "TabSpaceSwitcher"), "the switcher is not open: {}", front());
    ensure!(until(|| beside(&panes("sw-pane"))), "the switcher shows {:?}", panes("sw-pane"));
    // The group must be the chosen tile for its panes to be told apart: the first movement chooses it.
    let (x, y) = to(panes("sw-pane")[0].1);
    move_to(x - 6, y);
    pause(150);
    move_to(x, y);
    pause(150);
    click(x, y);
    ensure!(until(|| win::foreground() == a), "the pane clicked in the switcher is not in use: {}", front());
    let g = laid()?;
    ensure!(g.active == Some(a) && view(&g)?.split == v.split, "the layout changed: {g:?}");

    asks(&["layout", "add-pane", &place(hidden)])?;
    let g = laid()?;
    ensure!(view(&g)?.split.len() == 3, "three visible tabs: {g:?}");
    refused(&["layout", "add-pane", &place(hidden)], "visible")?;
    asks(&["layout", "focus-next"])?;
    ensure!(until(|| win::foreground() == hidden), "next pane: {}", front());
    asks(&["layout", "remove-pane"])?;
    ensure!(view(&laid()?)?.split.len() == 2, "a pane removed: {:?}", one());
    let frame = one()?.frame;
    asks(&["windows", "toggle-maximized"])?;
    let work = Monitor::at_rect(frame).work;
    ensure!(until(|| one().is_ok_and(|g| g.max && g.frame.w() == work.w())), "not maximized: {:?}", one());
    laid()?;
    asks(&["windows", "toggle-maximized"])?;
    ensure!(until(|| one().is_ok_and(|g| !g.max && g.frame.close_to(frame, 1))), "not restored: {:?}", one());
    laid()?;
    asks(&["layout", "close-split"])?;
    ensure!(steady()?.split.is_none(), "still split: {:?}", one());
    Ok(())
}

/// TabSpace dies halfway through the move of a split group to another Space: every window comes back, where it was before
/// TabSpace, and neither the bar nor a separator stays.
pub fn space_crash() -> Check {
    let desks = Desktops::enter()?;
    // Left by a scenario before this one, it would mean that the move was already slowed down.
    let _ = fs::remove_file(state_dir().join("fault-1"));
    // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
    unsafe { env::set_var("TABSPACE_FAULT", "slow-move:1") };
    let s = halves("row");
    // SAFETY: same as above.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    let mut s = s?;
    let g = one()?;
    let ours: Vec<Win> = view(&g)?.dividers.iter().copied().chain(g.bar).collect();
    order(&format!("space {} new {PREFIX} 8", s.a.win.0));
    let gone = |s: &Set| [&s.a, &s.b, &s.c].iter().filter(|w| w.win.cloaked()).count();
    ensure!(until(|| gone(&s) == 1), "{} window(s) moved, expected a stop after the first", gone(&s));
    s.app.0.kill().map_err(|e| e.to_string())?;
    let _ = s.app.0.wait();
    let home = desks.home();
    let back = |w: &TestWindow| w.win.rect() == Some(w.start) && desks.sp.desktop_of(w.win) == home;
    ensure!(until(|| [&s.a, &s.b, &s.c].into_iter().all(back)), "windows not brought back");
    ensure!(until(|| ours.iter().all(|w| !w.exists())), "a bar or a separator stayed on the screen");
    ensure!(until(|| find("8").is_none()), "the desktop of the unfinished move stays");
    pause(1800);
    ensure!(gone(&s) == 0, "a window left after the recovery");
    drop(s);
    desks.restore()
}

/// A split group between two screens, of different densities if there are some: by its bar, by the title bar of a pane, given
/// up with Escape, maximized there, then TabSpace is killed.
pub fn across_screens() -> Check {
    let first = Monitor::at_rect(Rect::new(200, 200, 300, 300));
    let other = another_screen(&first)?;
    println!("    from {} dpi to {} dpi", first.dpi, other.dpi);
    let mut s = halves("row")?;
    let mut h = Hold::on(on_separator(&one()?, 0)?);
    h.by(-60, 0, 10);
    h.rest();
    let home = laid()?;
    let parts = view(&home)?.split.clone();
    let on = |g: &GroupView, m: &Monitor| Monitor::at_rect(g.frame).full == m.full;
    let same = |g: &GroupView| view(g).is_ok_and(|v| v.split == parts);
    let size = |r: Rect| (r.w(), r.h());
    let near = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1;
    let there = |n: i32| n * other.dpi as i32 / first.dpi as i32;
    let there_px = |n: i32| n * other.dpi as i32 / 96;
    let small = (there(home.frame.w()), there(home.frame.h()));
    // The empty part of the bar is at its right end.
    let goal = (other.work.r - 60, other.work.t + 220);

    let mut h = Hold::on(home.empty_point()?);
    h.to(goal, 40);
    h.rest();
    let g = laid()?;
    ensure!(on(&g, &other) && same(&g), "by the bar: {g:?}");
    ensure!(near(size(g.frame), small), "size there {:?} instead of {small:?}", size(g.frame));
    let mut h = Hold::on(g.empty_point()?);
    h.to(home.empty_point()?, 40);
    h.rest();
    let g = laid()?;
    ensure!(on(&g, &first) && same(&g) && near(size(g.frame), size(home.frame)), "back by the bar: {g:?}");

    let from = g.frame;
    let mut h = Hold::on(g.empty_point()?);
    h.to(goal, 40);
    keys(&[VK_ESCAPE]);
    pause(150);
    drop(h);
    let g = laid()?;
    ensure!(g.frame.close_to(from, 1) && same(&g), "Escape: {:?} instead of {from:?}", g.frame);

    // There and back several times: neither the size nor the separator may wear away.
    let mut sizes = vec![size(g.frame)];
    for _ in 0..4 {
        for at in [(other.work.r - 420, other.work.t + 220), (home.frame.l + 560, home.frame.t + 14)] {
            let r = s.b.win.visible_rect().ok_or("window lost")?;
            let mut h = Hold::on((r.l + 120, r.t + 14));
            h.to(at, 25);
            h.rest();
            pause(500);
            let g = laid()?;
            ensure!(same(&g), "the layout changed: {g:?} after {parts:?}");
            sizes.push(size(g.frame));
        }
    }
    println!("    sizes: {sizes:?}");
    ensure!(sizes.iter().step_by(2).all(|s| near(*s, size(home.frame))), "worn away here: {sizes:?}");
    ensure!(sizes.iter().skip(1).step_by(2).all(|s| near(*s, small)), "worn away there: {sizes:?}");
    let r = s.b.win.visible_rect().ok_or("window lost")?;
    let mut h = Hold::on((r.l + 120, r.t + 14));
    h.to((other.work.r - 420, other.work.t + 220), 40);
    h.rest();
    pause(700);
    let g = laid()?;
    ensure!(on(&g, &other) && same(&g), "by a title bar: {g:?}");
    ensure!(near(size(g.frame), small), "size by a title bar {:?} instead of {small:?}", size(g.frame));

    let before = g.frame;
    // The button of the pane that does not have the keyboard: the click gives it, then maximizes.
    let button = |w: Win| w.visible_rect().map(|r| (r.r - there_px(69), r.t + there_px(14))).unwrap_or_default();
    let (x, y) = button(s.a.win);
    click(x, y);
    ensure!(until(|| one().is_ok_and(|g| g.frame.w() > other.work.w() - 40)), "not maximized there: {:?}", one());
    let g = laid()?;
    ensure!(on(&g, &other) && same(&g), "maximized: {g:?}");
    s.a.win.show_async(SW_MAXIMIZE);
    ensure!(until(|| one().is_ok_and(|g| g.frame.close_to(before, 2))), "not restored: {:?}", one());
    ensure!(same(&laid()?), "the layout changed");

    s.app.0.kill().map_err(|e| e.to_string())?;
    let _ = s.app.0.wait();
    let all = [&s.a, &s.b, &s.c];
    ensure!(
        until(|| all.iter().all(|w| w.win.rect() == Some(w.start) && w.win.visible())),
        "not returned: {:?}",
        all.map(|w| (w.win.rect(), w.start))
    );
    Ok(())
}

/// The group goes to another Space and comes back with its layout, even when Windows refuses the move halfway.
pub fn over_spaces() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("7")?;
    let s = halves("row")?;
    let mut h = Hold::on(on_separator(&one()?, 0)?);
    h.by(-60, 0, 10);
    h.rest();
    let home = laid()?;
    let same = |g: &GroupView| {
        g.frame == home.frame
            && g.active == home.active
            && view(g).is_ok_and(|v| Ok(&v.split) == view(&home).map(|v| &v.split))
    };
    order(&format!("space {} id {there:x}", s.a.win.0));
    let g = arrived(&desks, s.a.win, there)?;
    ensure!(same(&g), "changed on the way: {g:?}");
    ensure!(view(&g)?.dividers.iter().all(|d| !d.visible()), "a separator stayed behind");
    desks.go(there)?;
    ensure!(until(|| one().is_ok_and(|g| g.shown)), "no bar on the other Space");
    let g = laid()?;
    ensure!(same(&g), "changed after the switch: {g:?}");
    let (x, y) = middle(s.b.win);
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "the pane does not answer there: {}", front());
    laid()?;
    order(&format!("space {} id {:x}", s.a.win.0, desks.home()));
    arrived(&desks, s.a.win, desks.home())?;
    desks.go(desks.home())?;
    ensure!(until(|| one().is_ok_and(|g| g.shown)), "no bar back home");
    let g = laid()?;
    ensure!(g.active == Some(s.b.win) && view(&g)?.split == view(&home)?.split, "changed on the way back: {g:?}");
    drop(s);
    desks.restore()?;

    // Refused twice in the middle: everything comes back, visible and in place.
    for n in 1..=2 {
        let _ = fs::remove_file(state_dir().join(format!("fault-{n}")));
    }
    // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
    unsafe { env::set_var("TABSPACE_FAULT", "half-move:2") };
    let s = halves("column");
    // SAFETY: same as above.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    let s = s?;
    let before = one()?;
    order(&format!("space {} new {PREFIX} 8", s.a.win.0));
    pause(300);
    ensure!(until(|| one().is_ok_and(|g| !g.moving)), "the move did not end");
    pause(400);
    let g = laid()?;
    ensure!(g.space == desks.home() && !g.tabs.iter().any(|t| t.0.cloaked()), "after the failure: {g:?}");
    ensure!(g.frame == before.frame && view(&g)?.split == view(&before)?.split, "the layout changed: {g:?}");
    drop(s);
    desks.restore()
}

/// Two groups become one: the one that stays keeps its layout, and the tabs that arrive are hidden. A pinned tab has a pane
/// like any other.
pub fn merged() -> Check {
    let s = halves("row")?;
    let d = TestWindow::new("Delta", (700, 500, 500, 320), &[]);
    let e = TestWindow::new("Epsilon", (720, 520, 500, 320), &[]);
    let other = || groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == d.win));
    let gather = || {
        order(&format!("group {} {}", d.win.0, e.win.0));
        ensure!(until(|| other().is_some_and(|g| g.tabs.len() == 2 && g.aligned())), "second group: {:?}", groups());
        Ok(())
    };
    gather()?;
    let panes = |g: &GroupView| view(g).map(|v| v.split.panes().collect::<Vec<Win>>());
    order(&format!("merge {} {}", d.win.0, s.a.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 5)), "not merged: {:?}", groups());
    order(&format!("select {}", s.a.win.0));
    let g = laid()?;
    ensure!(panes(&g)? == [s.a.win, s.b.win], "the layout changed: {g:?}");
    // The other way: the group with a layout goes into an ordinary one, which stays as it is.
    for w in [&d, &e] {
        order(&format!("detach {}", w.win.0));
    }
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "not detached: {:?}", groups());
    gather()?;
    order(&format!("merge {} {}", s.a.win.0, d.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 5)), "not merged back: {:?}", groups());
    order(&format!("select {}", d.win.0));
    let g = steady()?;
    ensure!(g.split.is_none(), "a layout came with the tabs: {g:?}");
    order(&format!("pin {}", s.c.win.0));
    order(&format!("pane show {} row", s.c.win.0));
    let g = laid()?;
    ensure!(panes(&g)? == [d.win, s.c.win], "a pinned tab beside another: {g:?}");
    order(&format!("dissolve {}", d.win.0));
    ensure!(until(|| groups().is_empty()), "the group should disappear");
    ensure!([&s.a, &s.b, &s.c, &d, &e].iter().all(|w| w.win.visible() && !w.win.minimized()), "a window is hidden");
    // Restored, the group has its layout again.
    order("reform");
    let g = laid()?;
    ensure!(g.tabs.len() == 5 && panes(&g)? == [d.win, s.c.win], "restored after the dissolution: {g:?}");
    Ok(())
}

/// A dialog box of a visible tab: the keyboard goes to it and not to the window that it blocks, the rest still works.
pub fn dialog() -> Check {
    let s = halves("row")?;
    let (x, y) = middle(s.b.win);
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "Beta not in use: {}", front());
    // SAFETY: message understood by our test windows only.
    unsafe { PostMessageW(s.b.win.hwnd(), WM_CHAR, usize::from(b'!'), 0) };
    let is_box = |w: Win| w.class() == "#32770" && w.owner_ids().0 == s.b.win.owner_ids().0;
    ensure!(until(|| is_box(win::foreground())), "no dialog box: {}", front());
    let dialog = win::foreground();
    let g = laid()?;
    ensure!(in_front(dialog, s.a.win) && in_front(dialog, s.b.win), "the dialog box is covered: {g:?}");
    // To the other pane and back, by the tabs then by the panes.
    let (x, y) = g.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not in use: {}", front());
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == dialog), "by its tab, the keyboard is not in the dialog box: {}", front());
    order(&format!("pane next {}", s.a.win.0));
    ensure!(until(|| win::foreground() == s.a.win), "next pane: {}", front());
    order(&format!("pane next {}", s.a.win.0));
    ensure!(until(|| win::foreground() == dialog), "by its pane, the keyboard is not in the dialog box: {}", front());
    dialog.request_close();
    ensure!(until(|| !dialog.exists() && win::foreground() == s.b.win), "after the dialog box: {}", front());
    laid()?;
    // Start takes the keyboard. A tab gives it back to its pane, and nothing moves.
    let before = one()?;
    let _closed = PanelAllowed::new();
    keys(&[VK_LWIN]);
    ensure!(until(panel), "the Start menu did not open: {}", front());
    pause(400);
    let (x, y) = before.tab_point(0)?;
    uncovered(before.bar, (x, y))?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "after Start: {}", front());
    let g = laid()?;
    ensure!(g.frame == before.frame && view(&g)?.split == view(&before)?.split, "Start changed the layout: {g:?}");
    Ok(())
}

/// A tab dropped near a side of its own group is shown there, once it has rested. Quicker, or in the middle, it leaves the
/// group as before. Escape changes nothing.
pub fn dropped() -> Check {
    let s = trio()?;
    order(&format!("select {}", s.a.win.0));
    let g = steady()?;
    let f = g.frame;
    // SAFETY: search without side effect, name alive during the call.
    let preview = || unsafe { !FindWindowW(win::wide("TabSpaceDock").as_ptr(), std::ptr::null()).is_null() };
    let panes = |g: &GroupView| view(g).map(|v| v.split.panes().collect::<Vec<Win>>());
    let right = (f.r - 40, (f.t + f.b) / 2);
    // Beta to the right: the tab used before it takes the other half.
    let mut h = Hold::on(g.tab_point(1)?);
    h.to(right, 16);
    ensure!(until(preview), "nothing announced on the right");
    h.rest();
    let g = laid()?;
    ensure!(panes(&g)? == [s.a.win, s.b.win] && view(&g)?.split.axis() == Axis::Row, "on the right: {g:?}");
    ensure!(g.active == Some(s.b.win) && g.frame == f, "Beta should be in use: {g:?}");
    // Gamma at the bottom, then Escape: the press gave it the pane in use, nothing more.
    let mut h = Hold::on(g.tab_point(2)?);
    h.to(((f.l + f.r) / 2, f.b - 40), 16);
    ensure!(until(preview), "nothing announced at the bottom");
    keys(&[VK_ESCAPE]);
    pause(100);
    ensure!(!preview(), "the place announced stays after Escape");
    drop(h);
    let g = laid()?;
    ensure!(panes(&g)? == [s.a.win, s.c.win] && view(&g)?.split.axis() == Axis::Row, "after Escape: {g:?}");
    // Beta on the left of the two others.
    let mut h = Hold::on(g.tab_point(1)?);
    h.to((f.l + 40, (f.t + f.b) / 2), 16);
    ensure!(until(preview), "nothing announced on the left");
    h.rest();
    let g = laid()?;
    ensure!(panes(&g)? == [s.b.win, s.a.win, s.c.win], "on the left of the two others: {g:?}");
    // A visible tab goes to the other end.
    let mut h = Hold::on(g.tab_point(1)?);
    h.to(right, 16);
    ensure!(until(preview), "nothing announced on the right, for a visible tab");
    h.rest();
    let g = laid()?;
    ensure!(panes(&g)? == [s.a.win, s.c.win, s.b.win], "to the other end: {g:?}");
    // Not held there long enough: out of the group.
    let mut h = Hold::on(g.tab_point(1)?);
    h.to(right, 16);
    drop(h);
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "Beta should leave the group: {:?}", one());
    order(&format!("select {}", s.a.win.0));
    let g = laid()?;
    ensure!(panes(&g)? == [s.a.win, s.c.win], "the others: {g:?}");
    Ok(())
}

/// TabSpace is killed at rest, with a separator in hand, with the whole group in hand, while a hidden tab takes a pane or
/// while a tab in hand is offered one. Alone, its guardian does the rest; with its guardian, the next start or `restore`.
pub fn crash() -> Check {
    let cases = [
        ("rest", true),
        ("separator", true),
        ("bar", true),
        ("title", true),
        ("replacement", true),
        ("offer", true),
        ("bar", false),
        ("separator", false),
    ];
    for (what, alone) in cases {
        if !alone {
            // SAFETY: only one thread of the bench reads the environment; read by the next TabSpace.
            unsafe { env::set_var("TABSPACE_FAULT", "no-guardian") };
        }
        let s = halves("row");
        // SAFETY: same as above.
        unsafe { env::remove_var("TABSPACE_FAULT") };
        let mut s = s?;
        let g = one()?;
        let ours: Vec<Win> = view(&g)?.dividers.iter().copied().chain(g.bar).collect();
        let r = s.a.win.visible_rect().unwrap_or_default();
        let hold = match what {
            "separator" => Some(on_separator(&g, 0)?),
            "bar" => Some(g.empty_point()?),
            "title" => Some((r.l + 120, r.t + 14)),
            "offer" => Some(g.tab_point(0)?),
            _ => None,
        };
        let hold = hold.map(|at| {
            let mut h = Hold::on(at);
            if what == "offer" {
                h.to((g.frame.r - 40, (g.frame.t + g.frame.b) / 2), 12);
                pause(400);
            } else {
                h.by(80, 60, 10);
            }
            h
        });
        if what == "replacement" {
            order(&format!("select {}", s.c.win.0));
        }
        let _ = s.app.0.kill();
        let _ = s.app.0.wait();
        drop(hold);
        ensure!(until(|| ours.iter().all(|w| !w.exists())), "{what}: a bar or a separator stayed on the screen");
        if !alone {
            pause(300);
            if what == "separator" {
                super::taskbars::restore()?;
            } else {
                s.app = Instance::start();
            }
        }
        let all = [&s.a, &s.b, &s.c];
        ensure!(
            until(|| all.iter().all(|w| w.win.rect() == Some(w.start) && w.win.visible())),
            "{what}: not returned: {:?}",
            all.map(|w| (w.win.rect(), w.start))
        );
        pause(400);
        ensure!(all.iter().all(|w| w.win.rect() == Some(w.start)), "{what}: moved again after the return");
        let (x, y) = middle(s.b.win);
        // Back where it was, it may be behind another one.
        raise(s.b.win);
        s.b.heard();
        click(x, y);
        ensure!(until(|| s.b.heard().iter().any(|l| l.starts_with("click"))), "{what}: Beta does not hear the mouse");
    }
    Ok(())
}

/// The layout comes back after an exit, a crash, and with a window that returns late.
pub fn remembered() -> Check {
    let Set { a, b, c, mut app } = halves("row")?;
    let mut h = Hold::on(on_separator(&one()?, 0)?);
    h.by(60, 0, 12);
    h.rest();
    order(&format!("pane add {}", c.win.0));
    let want = laid()?;
    let split = view(&want)?.split.clone();
    ensure!(split.len() == 3, "three visible tabs: {want:?}");
    let same = |g: &GroupView, what: &str| {
        let now = &view(g)?.split;
        ensure!(*now == split && g.frame == want.frame, "{what}: {g:?} instead of {want:?}");
        Ok(())
    };
    drop(app);
    ensure!(until(|| a.win.rect() == Some(a.start)), "Alpha not returned at exit");
    app = Instance::again();
    same(&laid()?, "after an exit")?;
    app.0.kill().map_err(|e| e.to_string())?;
    ensure!(until(|| c.win.rect() == Some(c.start) && !journal_path().exists()), "not returned after the crash");
    app = Instance::again();
    same(&laid()?, "after a crash")?;
    // One of them is not there any more: the two others share its room. Then it comes back.
    drop(app);
    drop(b);
    app = Instance::again();
    let g = laid()?;
    ensure!(view(&g)?.split.panes().all(|w| [a.win, c.win].contains(&w)), "without Beta: {g:?}");
    ensure!(g.frame == want.frame, "without Beta, the group is at {:?}", g.frame);
    let late = TestWindow::new("Late", (300, 200, 500, 380), &[]);
    late.win.activate();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "awaited window ignored ({})", front());
    let g = laid()?;
    ensure!(view(&g)?.split.len() == 3 && view(&g)?.split.holds(late.win), "its place was lost: {g:?}");
    // The user closes the split view: it does not come back.
    order(&format!("pane close {}", a.win.0));
    steady()?;
    drop(app);
    app = Instance::again();
    ensure!(steady()?.split.is_none(), "a closed split view came back");
    // What a version before 0.5.4 wrote, then nonsense.
    order(&format!("pane show {} column", c.win.0));
    laid()?;
    drop(app);
    let path = state_dir().join("groups.txt");
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    ensure!(text.lines().any(|l| l.starts_with("v\t")), "the layout is not in the file");
    for bad in ["", "v\tcolumn 0:5000 9:5000", "v\tcolumn 0:x 1", "v\tnothing"] {
        let lines = text.lines().map(|l| if l.starts_with("v\t") { bad } else { l });
        fs::write(&path, lines.collect::<Vec<_>>().join("\n")).map_err(|e| e.to_string())?;
        app = Instance::again();
        let g = steady()?;
        ensure!(g.split.is_none() && g.tabs.len() == 3, "with {bad:?}: {g:?}");
        drop(app);
    }
    Ok(())
}

/// A workspace keeps the layout, says what will be missing of it, and undoing gives back the one of before.
pub fn in_workspace() -> Check {
    use workspaces::{aligned, open, results, saved};
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let b = open("browser", "Three", (300, 260, 700, 460));
    let app = Instance::start();
    order(&format!("group {} {} {}", e.win.0, t.win.0, b.win.0));
    order(&format!("rename {} Development", e.win.0));
    aligned(e.win)?;
    order(&format!("select {}", e.win.0));
    order(&format!("pane show {} row", t.win.0));
    order(&format!("pane add {}", b.win.0));
    let g = laid()?;
    let want = view(&g)?.split.clone();
    let file = saved("workspace save Dev")?;
    ensure!(file.lines().any(|l| l.starts_with("layout = row ")), "no layout in the workspace: {file}");
    drop(app);
    pause(600);

    let app = Instance::start_with_workspaces();
    let restore = || {
        order("workspace restore Dev");
        pause(150);
        let lines = results(15)?;
        Ok::<_, String>(lines)
    };
    let lines = restore()?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    let back = laid()?;
    ensure!(view(&back)?.split == want && back.frame.close_to(g.frame, 1), "restored: {back:?} instead of {g:?}");
    // The user arranges it another way, restores, then changes their mind.
    order(&format!("pane remove {}", b.win.0));
    order(&format!("pane rotate {}", e.win.0));
    let mine = laid()?;
    restore()?;
    ensure!(view(&laid()?)?.split == want, "restored again: {:?}", one());
    order("workspace undo");
    pause(150);
    results(15)?;
    let now = laid()?;
    ensure!(view(&now)?.split == view(&mine)?.split, "undone: {now:?} instead of {mine:?}");
    order(&format!("dissolve {}", e.win.0));
    ensure!(until(|| groups().is_empty()), "the group should disappear");
    // An application is missing: the two others share its room.
    drop(t);
    let lines = restore()?;
    ensure!(lines.iter().any(|l| l.starts_with("problem") && l.contains("not open")), "nothing said: {lines:?}");
    let g = laid()?;
    ensure!(view(&g)?.split.panes().all(|w| [e.win, b.win].contains(&w)), "without the terminal: {g:?}");
    drop(app);
    Ok(())
}

/// Panes inside panes: made by commands and with a tab in hand, resized by an inner separator and by the border of a
/// window, walked through in the four directions, turned, and given back pane by pane.
pub fn nested() -> Check {
    // Wide enough for two panes side by side in a half, each at the smallest size of its window.
    let s = trio_in((150, 220, 1100, 520))?;
    let d = TestWindow::new("Delta", (250, 250, 600, 400), &[]);
    let e = TestWindow::new("Epsilon", (270, 270, 600, 400), &[]);
    order(&format!("add {} {} {}", s.a.win.0, d.win.0, e.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 5)), "five tabs expected: {:?}", one());
    let (a, b, c, d, e) = (s.a.win, s.b.win, s.c.win, d.win, e.win);
    order(&format!("select {}", a.0));
    steady()?;
    let act = |text: &str| {
        order(text);
        laid()
    };
    let all = |g: &GroupView| g.split.as_ref().map(|v| v.split.panes().collect::<Vec<Win>>()).unwrap_or_default();
    let of = |g: &GroupView, w: Win| view(g).map(|v| v.split.place_of(w, g.frame, v.gap).unwrap_or_default());
    // Alpha | (Beta / Gamma), by commands.
    act(&format!("pane split {} right", b.0))?;
    order(&format!("select {}", b.0));
    laid()?;
    let g = act(&format!("pane split {} bottom", c.0))?;
    ensure!(all(&g) == [a, b, c] && !view(&g)?.split.is_flat(), "not nested: {g:?}");
    ensure!(of(&g, a)?.h() == g.frame.h() && of(&g, b)?.w() == of(&g, c)?.w(), "wrong division: {g:?}");
    // Delta, hidden, dropped near the left side of the pane of Gamma: it takes half of that pane only.
    let (left, top) = (of(&g, a)?, of(&g, b)?);
    let r = of(&g, c)?;
    let mut h = Hold::on(g.tab_point(3)?);
    h.to((r.l + 24, (r.t + r.b) / 2), 18);
    // SAFETY: search without side effect, name alive during the call.
    let preview = || unsafe { !FindWindowW(win::wide("TabSpaceDock").as_ptr(), std::ptr::null()).is_null() };
    ensure!(until(preview), "nothing announced beside the pane");
    h.rest();
    let g = laid()?;
    ensure!(all(&g) == [a, b, d, c], "dropped beside Gamma: {g:?}");
    ensure!(of(&g, a)? == left && of(&g, b)? == top, "the other panes moved: {g:?}");
    // The inner separator, between Beta and the two others: Alpha does not move.
    let v = view(&g)?.clone();
    let i = (0..v.dividers.len()).find(|&i| v.split.separator_axis(i) == Axis::Column).ok_or("no inner separator")?;
    let p = on_separator(&g, i)?;
    drag(p, (p.0, p.1 + 40), 14);
    let g = laid()?;
    ensure!(of(&g, a)? == left && of(&g, b)?.h() == top.h() + 40, "inner separator: {g:?}");
    ensure!(of(&g, c)?.h() == of(&g, d)?.h(), "one line, two heights: {g:?}");
    // The keyboard, in the four directions.
    order(&format!("select {}", a.0));
    laid()?;
    for (side, to) in [("right", b), ("bottom", d), ("right", c), ("top", b), ("left", a)] {
        order(&format!("pane focus {} {side}", a.0));
        ensure!(until(|| win::foreground() == to), "{side}: {} instead of {}", front(), to.0);
    }
    laid()?;
    // The pane in use changes places with the one on its right, then goes along the bottom of the group.
    let g = act(&format!("pane move {} right", a.0))?;
    ensure!(all(&g) == [b, a, d, c], "moved to the right: {g:?}");
    order(&format!("select {}", c.0));
    laid()?;
    let g = act(&format!("pane move {} bottom", c.0))?;
    ensure!(of(&g, c)?.w() == g.frame.w() && of(&g, c)?.b == g.frame.b, "along the bottom: {g:?}");
    // The whole group by its bar: every pane follows, in the same proportions.
    let before = view(&g)?.split.clone();
    let mut h = Hold::on(g.empty_point()?);
    h.by(60, 40, 14);
    h.rest();
    let g = laid()?;
    ensure!(view(&g)?.split == before, "moving changed the layout: {g:?}");
    // By the outer border of a pane inside: what shares that side follows, the pane on the left does not. Between two panes,
    // the separator has the whole gap: no border can be reached there.
    let (frame, r, left) = (g.frame, of(&g, a)?, of(&g, b)?);
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    ensure!(until(|| win::foreground() == a), "Alpha not in use: {}", front());
    let mut h = Hold::on((r.r + 3, (r.t + r.b) / 2));
    h.by(-60, 0, 12);
    h.rest();
    let g = laid()?;
    let right = [a, c, d].iter().all(|&w| of(&g, w).is_ok_and(|n| n.r == r.r - 60));
    ensure!(g.frame == Rect { r: frame.r - 60, ..frame }, "border of a pane: {:?} from {frame:?}", g.frame);
    ensure!(of(&g, b)? == left && right, "the other panes: {g:?} from {left:?}");
    additions::photo("split-nested")?;
    // A fifth pane, turned twice, then one pane after the other goes.
    act(&format!("pane split {} top", e.0))?;
    let g = laid()?;
    ensure!(all(&g).len() == 5, "five panes: {g:?}");
    let before = view(&g)?.split.clone();
    act(&format!("pane rotate {}", a.0))?;
    let g = act(&format!("pane rotate {}", a.0))?;
    ensure!(view(&g)?.split == before, "turned twice: {g:?}");
    for (w, left) in [(d, 4), (c, 3), (e, 2)] {
        let g = act(&format!("pane remove {}", w.0))?;
        ensure!(all(&g).len() == left && !all(&g).contains(&w), "{left} panes: {g:?}");
    }
    // An application that closes by itself leaves its room too.
    act(&format!("pane split {} bottom", c.0))?;
    drop(s.b);
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 4)), "Beta closed: {:?}", one());
    let g = laid()?;
    ensure!(all(&g).len() == 2, "after an application closed: {g:?}");
    order(&format!("dissolve {}", a.0));
    ensure!(until(|| groups().is_empty()), "the group should disappear");
    Ok(())
}

/// Panes inside panes, after an exit, after a crash at rest and with the group in hand, and for a version that does not
/// know them.
pub fn nested_back() -> Check {
    let Set { a, b, c, mut app } = halves("row")?;
    order(&format!("select {}", b.win.0));
    laid()?;
    order(&format!("pane split {} bottom", c.win.0));
    let want = laid()?;
    let split = view(&want)?.split.clone();
    ensure!(!split.is_flat() && split.len() == 3, "not nested: {want:?}");
    let same = |g: &GroupView, what: &str| {
        ensure!(view(g)?.split == split && g.frame == want.frame, "{what}: {g:?} instead of {want:?}");
        Ok(())
    };
    let home = |what: &str| {
        let there = || [&a, &b, &c].iter().all(|w| w.win.rect() == Some(w.start) && w.win.visible());
        ensure!(until(there), "{what}: {:?}", [&a, &b, &c].map(|w| (w.win.rect(), w.start)));
        Ok(())
    };
    drop(app);
    home("not returned at exit")?;
    let path = state_dir().join("groups.txt");
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    ensure!(text.lines().any(|l| l.starts_with("v\ttree ")), "the tree is not in the file: {text}");
    app = Instance::again();
    same(&laid()?, "after an exit")?;
    for held in [false, true] {
        let g = one()?;
        let hold = held.then(|| g.empty_point()).transpose()?.map(|at| {
            let mut h = Hold::on(at);
            h.by(70, 50, 10);
            h
        });
        app.0.kill().map_err(|e| e.to_string())?;
        let _ = app.0.wait();
        drop(hold);
        home(if held { "after a crash, in hand" } else { "after a crash" })?;
        ensure!(until(|| !journal_path().exists()), "the journal stayed");
        app = Instance::again();
        let g = laid()?;
        // In hand, the group may have been written where it was going.
        ensure!(view(&g)?.split == split, "after a crash (in hand: {held}): {g:?}");
    }
    drop(app);
    Ok(())
}
