//! Scenarios for the tabs themselves: moving them between groups, detaching, merging, naming, overflow, previews.

use super::dragging::Hold;
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOUSEEVENTF_WHEEL, VK_ESCAPE};

/// Two groups side by side: Alpha, Beta, Gamma, then Delta, Epsilon. Alpha is in front.
pub struct Pair {
    pub s: Set,
    pub d: TestWindow,
    pub e: TestWindow,
}

impl Pair {
    pub fn open() -> Result<Self, String> {
        let s = trio()?;
        // The pointer often rests on a bar here: a preview is not a card left behind.
        order("set previews no");
        let d = TestWindow::new("Delta", (1000, 500, 520, 360), &[]);
        let e = TestWindow::new("Epsilon", (1040, 540, 480, 320), &[]);
        order(&format!("group {} {}", d.win.0, e.win.0));
        ensure!(until(|| groups().len() == 2), "second group missing");
        settled(2)?;
        order(&format!("select {}", s.a.win.0));
        let (x, y) = groups()[0].tab_point(0)?;
        click(x, y);
        ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
        settled(2)?;
        Ok(Self { s, d, e })
    }
    pub fn all(&self) -> [&TestWindow; 5] {
        [&self.s.a, &self.s.b, &self.s.c, &self.d, &self.e]
    }
    /// Quits TabSpace: every window must be where it was before any group.
    pub fn returned(self) -> Check {
        order("quit");
        let back = || self.all().iter().all(|t| t.win.rect() == Some(t.start));
        let where_now = || self.all().map(|t| (t.win.rect().unwrap_or_default(), t.start));
        ensure!(until(back), "not returned to their places: {:?}", where_now());
        ensure!(until(|| !journal_path().exists()), "journal left behind");
        Ok(())
    }
}

/// Waits for `n` groups, all aligned under their bars.
pub fn settled(n: usize) -> Result<Vec<GroupView>, String> {
    pause(280);
    until(|| groups().iter().all(GroupView::aligned));
    let all = groups();
    ensure!(all.len() == n, "{} groups instead of {n}: {all:?}", all.len());
    for g in &all {
        ensure!(g.aligned(), "windows not aligned: {g:?}");
        bar_ok(g)?;
    }
    Ok(all)
}

pub fn order_of(g: &GroupView) -> Vec<Win> {
    g.tabs.iter().map(|t| t.0).collect()
}

/// Middle of the bar between tabs `at - 1` and `at`.
pub fn gap(g: &GroupView, at: usize) -> (i32, i32) {
    let (along, s) = (g.layout().gap(at), g.strip());
    if g.stance.side.vertical() { ((s.l + s.r) / 2, along) } else { (along, (s.t + s.b) / 2 + 2) }
}

fn card() -> Option<Win> {
    // SAFETY: zero-terminated class.
    let w = Win::from_hwnd(unsafe { FindWindowW(win::wide("TabSpaceCard").as_ptr(), std::ptr::null()) });
    (w.exists() && w.visible()).then_some(w)
}

/// A new group, then a group brought back from the taskbar, stands in one piece: no other application between its
/// windows and its bar, and the bar follows at once a tab chosen from behind.
pub fn stacking() -> Check {
    stack_and_choose(None)
}

/// Same, while Windows never announces which window is in front. It really forgets some, now and then.
pub fn stacking_silent() -> Check {
    stack_and_choose(Some("silent-front"))
}

fn stack_and_choose(fault: Option<&str>) -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    // It covers the bar, but not the bottom of the group.
    let other = TestWindow::new("Other", (60, 120, 1100, 560), &[]);
    // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
    unsafe { env::set_var("TABSPACE_FAULT", fault.unwrap_or_default()) };
    let _p = Instance::start();
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    // Another application is in use: the group is created behind it.
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    steady()?;
    let whole = |when: &str| {
        let g = one()?;
        let bar = g.bar.ok_or("no bar")?;
        let lead = g.active.ok_or("no active tab")?;
        ensure!(until(|| directly_below(bar, lead)), "{when}: the bar is not under the active window: {:?}", stack());
        let between = |w: Win| {
            let mut above = true;
            for o in g.tabs.iter().map(|t| t.0) {
                above &= o == lead || in_front(w, o) == in_front(w, lead);
            }
            above
        };
        ensure!(until(|| between(other.win)), "{when}: another application stands inside the group: {:?}", stack());
        Ok(())
    };
    whole("after the creation")?;
    // Back from another application, only the active window comes to the front. The other tabs are still behind
    // that application: chosen, they must not wait for their bar.
    let mut waits = Vec::new();
    for _ in 0..8 {
        click(90, 400);
        ensure!(until(|| win::foreground() == other.win), "Other not active: {}", front());
        pause(350);
        click(500, 718);
        pause(350);
        let g = one()?;
        let bar = g.bar.ok_or("no bar")?;
        ensure!(g.active == Some(win::foreground()), "the group was not chosen: {}", front());
        // The one that no other application would leave behind is the neighbour, always ready under the bar.
        let behind = |t: &(Win, Rect)| in_front(other.win, t.0);
        let Some(i) = g.tabs.iter().position(behind) else { continue };
        let (w, (x, y)) = (g.tabs[i].0, g.tab_point(i)?);
        click(x, y);
        let t = Instant::now();
        while !in_front(w, other.win) {
            ensure!(
                t.elapsed().as_millis() < 1000,
                "tab {i}, chosen after {} others, stays behind; active: {:?}, {}, {:?}",
                waits.len(),
                one()?.active,
                front(),
                stack()
            );
        }
        let t = Instant::now();
        while !directly_below(bar, w) {
            ensure!(t.elapsed().as_millis() < 1000, "bar left behind: {:?}", stack());
        }
        waits.push(t.elapsed().as_millis());
        pause(350);
    }
    waits.sort_unstable();
    ensure!(waits.len() > 4, "no tab was behind the other application");
    let worst = waits[waits.len() - 1];
    println!("    bar behind its window for {} ms (median), {worst} ms at most", waits[waits.len() / 2]);
    ensure!(worst < 60, "the bar comes too late");
    a.win.show_async(SW_MINIMIZE);
    b.win.show_async(SW_MINIMIZE);
    ensure!(until(|| [&a, &b, &c].iter().all(|w| w.win.minimized())), "group not minimized");
    pause(300);
    c.win.show_async(SW_RESTORE);
    ensure!(until(|| [&a, &b, &c].iter().all(|w| !w.win.minimized())), "group not restored");
    steady()?;
    // The others may stay behind another application: covered at the same place, they are never seen.
    let g = one()?;
    let (lead, bar) = (g.active.ok_or("no active tab")?, g.bar.ok_or("no bar")?);
    ensure!(until(|| directly_below(bar, lead)), "the bar is not under the active window: {:?}", stack());
    let next = |w: &Win| *w != lead && directly_below(*w, bar);
    ensure!(until(|| order_of(&g).iter().any(next)), "no tab ready under the bar: {:?}", stack());
    Ok(())
}

/// A tab goes to another group at the chosen place, then comes back.
pub fn move_between() -> Check {
    let p = Pair::open()?;
    let g = settled(2)?;
    let mut h = Hold::on(g[0].tab_point(1)?);
    let to = gap(&g[1], 1);
    h.to(to, 30);
    ensure!(until(|| card().is_some()), "no card beside the pointer");
    ensure!(groups()[0].tabs.len() == 3, "the tab left its group before the release");
    h.rest();
    let g = settled(2)?;
    ensure!(order_of(&g[1]) == [p.d.win, p.s.b.win, p.e.win], "wrong place in the other group: {:?}", order_of(&g[1]));
    ensure!(order_of(&g[0]) == [p.s.a.win, p.s.c.win], "first group: {:?}", order_of(&g[0]));
    ensure!(until(|| win::foreground() == p.s.b.win), "the moved tab lost the keyboard: {}", front());
    ensure!(g[1].active == Some(p.s.b.win), "the moved tab is not active");
    ensure!(card().is_none(), "card left on screen");
    let mut h = Hold::on(g[1].tab_point(1)?);
    h.to(gap(&g[0], 0), 30);
    h.rest();
    let g = settled(2)?;
    ensure!(order_of(&g[0]) == [p.s.b.win, p.s.a.win, p.s.c.win], "not back in front: {:?}", order_of(&g[0]));
    p.returned()
}

/// Escape, a click that trembles and a small wander outside the bar change nothing.
pub fn move_cancelled() -> Check {
    let p = Pair::open()?;
    let before = settled(2)?;
    let same = |what: &str| {
        let now = settled(2)?;
        for (a, b) in before.iter().zip(&now) {
            ensure!(order_of(a) == order_of(b) && a.frame == b.frame, "{what} changed something: {a:?} {b:?}");
        }
        ensure!(card().is_none(), "{what}: card left on screen");
        Ok(())
    };
    let mut h = Hold::on(before[0].tab_point(0)?);
    h.by(3, 4, 3);
    h.rest();
    same("a click that trembles")?;
    let mut h = Hold::on(before[0].tab_point(0)?);
    h.by(10, 40, 10);
    h.by(-10, -40, 10);
    h.rest();
    same("a small wander")?;
    let mut h = Hold::on(before[0].tab_point(0)?);
    h.to(gap(&before[1], 1), 25);
    keys(&[VK_ESCAPE]);
    pause(80);
    h.rest();
    same("Escape over another bar")?;
    let mut h = Hold::on(before[0].tab_point(0)?);
    h.to(before[0].tab_point(2)?, 25);
    keys(&[VK_ESCAPE]);
    pause(80);
    h.rest();
    same("Escape in the bar")?;
    // The Escape key belongs to the application again.
    p.s.a.heard();
    let (x, y) = before[0].tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == p.s.a.win), "Alpha not active");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| p.s.a.heard().iter().any(|l| l.starts_with("key"))), "Escape no longer reaches applications");
    p.returned()
}

/// Dropped away from any bar, a window finds its own size again, whether it was maximized or not.
pub fn detach_sizes() -> Check {
    let s = trio()?;
    let z = TestWindow::new("Zeta", (260, 260, 560, 380), &[]);
    z.win.show_async(SW_MAXIMIZE);
    ensure!(until(|| z.win.zoomed()), "Zeta not maximized");
    pause(300);
    order(&format!("add {} {}", s.a.win.0, z.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 4)), "Zeta not added");
    for (i, w, start) in [(3, &z, (560, 380)), (1, &s.b, (620, 420))] {
        let mut h = Hold::on(steady()?.tab_point(i)?);
        let to = (700, 420);
        h.to(to, 25);
        h.rest();
        let size = || w.win.rect().map(|r| (r.w(), r.h()));
        ensure!(until(|| size() == Some(start)), "size {:?} instead of {start:?}", size());
        ensure!(!w.win.zoomed(), "still maximized");
        let at = w.win.visible_rect().unwrap_or_default();
        ensure!(at.contains(to.0, to.1) && to.1 - at.t < 40, "not held by its title bar: {at:?}");
        ensure!(until(|| win::foreground() == w.win), "the detached window is not in front: {}", front());
        order(&format!("select {}", s.a.win.0));
        steady()?;
    }
    let g = steady()?;
    ensure!(order_of(&g) == [s.a.win, s.c.win], "left in the group: {:?}", order_of(&g));
    // Back into the group, at a chosen place, by its own title bar.
    raise(s.b.win);
    let v = s.b.win.visible_rect().unwrap_or_default();
    let mut h = Hold::on((v.l + 200, v.t + 12));
    h.to(gap(&g, 1), 30);
    h.rest();
    let g = steady()?;
    ensure!(order_of(&g) == [s.a.win, s.b.win, s.c.win], "put back at the wrong place: {:?}", order_of(&g));
    Ok(())
}

/// Resizing a window, or giving a move up, over a bar does not put the window in the group.
pub fn guest_kept_out() -> Check {
    let s = trio()?;
    let g = one()?;
    let d = TestWindow::new("Delta", (g.frame.l + 420, g.frame.t - 300, 420, 200), &[]);
    pause(200);
    let v = d.win.visible_rect().unwrap_or_default();
    let mut h = Hold::on(((v.l + v.r) / 2, v.b - 1));
    h.to(((v.l + v.r) / 2, g.frame.t - 14), 20);
    h.rest();
    pause(200);
    ensure!(d.win.rect().is_some_and(|r| r.h() > 210), "the window was not resized");
    ensure!(one()?.tabs.len() == 3, "a resized window joined the group");
    let v = d.win.visible_rect().unwrap_or_default();
    let mut h = Hold::on((v.l + 200, v.t + 12));
    h.to(gap(&g, 2), 25);
    keys(&[VK_ESCAPE]);
    pause(150);
    h.rest();
    pause(200);
    ensure!(one()?.tabs.len() == 3, "a move given up put the window in the group");
    drop(s);
    Ok(())
}

/// A tab dropped on the title bar of a window outside any group forms a group with it.
pub fn new_pair() -> Check {
    let s = trio()?;
    let d = TestWindow::new("Delta", (1000, 500, 520, 360), &[]);
    let g = one()?;
    let v = d.win.visible_rect().unwrap_or_default();
    let mut h = Hold::on(g.tab_point(1)?);
    h.to((v.l + 220, v.t + 12), 30);
    h.rest();
    let g = settled(2)?;
    ensure!(order_of(&g[0]) == [s.a.win, s.c.win], "first group: {:?}", order_of(&g[0]));
    ensure!(order_of(&g[1]) == [d.win, s.b.win], "new group: {:?}", order_of(&g[1]));
    ensure!(g[1].active == Some(s.b.win), "the dropped tab is not active");
    ensure!((g[1].frame.l, g[1].frame.r) == (v.l, v.r), "the new group did not take the place of Delta");
    // The last tab but one leaves: its group disappears, both windows live on.
    let mut h = Hold::on(g[1].tab_point(1)?);
    h.to((300, 860), 25);
    h.rest();
    settled(1)?;
    ensure!(d.win.visible() && s.b.win.visible(), "a window disappeared with its group");
    order("quit");
    let back = || [&s.a, &s.b, &s.c, &d].iter().all(|t| t.win.exists() && t.win.visible());
    ensure!(until(back), "a window is missing after the exit");
    Ok(())
}

/// A whole group dropped on the bar of another one, by its own bar, then by the title bar of an application.
pub fn merge() -> Check {
    for by_title in [false, true] {
        let p = Pair::open()?;
        order(&format!("rename {} Work", p.s.a.win.0));
        let g = settled(2)?;
        // The tab in use is the second one.
        let (x, y) = g[0].tab_point(1)?;
        click(x, y);
        ensure!(until(|| win::foreground() == p.s.b.win), "Beta not active");
        let g = settled(2)?;
        let from = if by_title { (g[0].frame.l + 300, g[0].frame.t + 14) } else { g[0].empty_point()? };
        let mut h = Hold::on(from);
        h.to(gap(&g[1], 1), 30);
        ensure!(groups().len() == 2, "merged before the release");
        h.rest();
        let g = settled(1)?;
        let want = [p.d.win, p.s.a.win, p.s.b.win, p.s.c.win, p.e.win];
        ensure!(order_of(&g[0]) == want, "by title {by_title}: wrong order {:?}", order_of(&g[0]));
        ensure!(
            g[0].active == Some(p.s.b.win) && win::foreground() == p.s.b.win,
            "the tab in use changed: {}",
            front()
        );
        ensure!(g[0].name == "Work", "name lost: {:?}", g[0].name);
        ensure!(p.all().iter().all(|t| Monitor::shows(t.win.rect().unwrap_or_default())), "a window stayed off-screen");
        p.returned()?;
        pause(300);
    }
    Ok(())
}

/// Applications that close while a tab is carried: the tab itself, then a whole target group.
pub fn move_and_die() -> Check {
    let mut p = Pair::open()?;
    let g = settled(2)?;
    let mut h = Hold::on(g[0].tab_point(1)?);
    h.to(gap(&g[1], 1), 25);
    let _ = p.s.b.child.kill();
    ensure!(until(|| card().is_none()), "card of a dead window left on screen");
    ensure!(until(|| groups().iter().map(|g| g.tabs.len()).sum::<usize>() == 4), "dead tab still there");
    h.by(-60, 40, 6);
    h.rest();
    let g = settled(2)?;
    let mut h = Hold::on(g[0].tab_point(0)?);
    h.to(gap(&g[1], 1), 25);
    let _ = p.e.child.kill();
    ensure!(until(|| groups().len() == 1), "the group of the dead window is still there");
    h.rest();
    pause(300);
    // Its target is gone: at worst the tab was detached, and never lost.
    for t in [&p.s.a, &p.s.c, &p.d] {
        let r = t.win.visible_rect().unwrap_or_default();
        ensure!(t.win.visible() && Monitor::shows(r), "window lost: {r:?}");
    }
    Ok(())
}

/// TabSpace killed while a tab is carried, just after it changed group, and just after a merge.
pub fn move_and_crash() -> Check {
    for step in ["carried", "moved", "merged"] {
        let mut p = Pair::open()?;
        let g = settled(2)?;
        match step {
            "merged" => {
                let mut h = Hold::on(g[0].empty_point()?);
                h.to(gap(&g[1], 1), 25);
            }
            _ => {
                let mut h = Hold::on(g[0].tab_point(1)?);
                h.to(gap(&g[1], 1), 25);
                if step == "carried" {
                    p.s.app.0.kill().map_err(|e| e.to_string())?;
                }
            }
        }
        if step != "carried" {
            pause(15);
            p.s.app.0.kill().map_err(|e| e.to_string())?;
        }
        let back = || p.all().iter().all(|t| t.win.rect() == Some(t.start));
        let now = || p.all().map(|t| t.win.rect().unwrap_or_default());
        ensure!(until(back), "{step}: not returned after the crash: {:?}", now());
        pause(400);
    }
    Ok(())
}

/// More tabs than the bar can show: every one stays reachable, by the list and by the wheel.
pub fn overflow() -> Check {
    let wins: Vec<TestWindow> =
        (0..14).map(|i| TestWindow::new(&format!("Window {i}"), (300 + i * 8, 260 + i * 6, 520, 360), &[])).collect();
    let _p = Instance::start();
    let list: Vec<String> = wins.iter().map(|w| w.win.0.to_string()).collect();
    order(&format!("group {}", list.join(" ")));
    let g = steady()?;
    let l = g.layout();
    ensure!(l.more.is_some() && l.tabs.len() < 14, "the bar is supposed to be too short: {l:?}");
    ensure!(l.plus.r <= g.frame.r, "buttons out of the bar: {:?}", l.plus);
    // The last one, by the wheel then a click.
    let (x, y) = g.tab_point(0)?;
    move_to(x, y);
    pause(60);
    for _ in 0..14 {
        wheel(-120);
        pause(15);
    }
    ensure!(until(|| one().is_ok_and(|g| g.first == 14 - l.tabs.len())), "wheel without effect: {:?}", one()?.first);
    let g = one()?;
    let (x, y) = g.tab_point(13)?;
    click(x, y);
    ensure!(until(|| win::foreground() == wins[13].win), "last tab not reached: {}", front());
    // The first one, by the list: Home then Enter.
    let g = steady()?;
    let more = g.layout().more.ok_or("no button for the list")?;
    click((more.l + more.r) / 2, (more.t + more.b) / 2);
    pause(250);
    key_part(VK_DOWN, true);
    key_part(VK_DOWN, false);
    key_part(VK_RETURN, true);
    key_part(VK_RETURN, false);
    ensure!(until(|| win::foreground() == wins[0].win), "first tab not reached by the list: {}", front());
    let g = steady()?;
    ensure!(g.first == 0, "the active tab is not in view: {}", g.first);
    Ok(())
}

/// A name typed in the bar, kept through a restart; an empty one removes it.
pub fn naming() -> Check {
    let Set { a, b, c, app } = trio()?;
    order(&format!("rename {} Old", a.win.0));
    let g = steady()?;
    let name = g.layout().name.ok_or("no name in the bar")?;
    let at = ((name.l + name.r) / 2, g.frame.t - scale(16, g.dpi()));
    click(at.0, at.1);
    pause(60);
    click(at.0, at.1);
    let field = || win::foreground().class() == "TabSpaceRename";
    ensure!(until(field), "no field after a double click: {}", front());
    for k in *b"NEW" {
        keys(&[k.into()]);
    }
    keys(&[VK_RETURN]);
    ensure!(until(|| one().is_ok_and(|g| g.name.eq_ignore_ascii_case("new"))), "name not changed: {:?}", one()?.name);
    ensure!(until(|| win::foreground() == a.win), "the keyboard did not go back to the application: {}", front());
    click(at.0, at.1);
    pause(60);
    click(at.0, at.1);
    ensure!(until(field), "no field the second time");
    keys(&[b'X'.into()]);
    keys(&[VK_ESCAPE]);
    pause(150);
    ensure!(one()?.name.eq_ignore_ascii_case("new"), "Escape changed the name: {:?}", one()?.name);
    drop(app);
    pause(300);
    let _p = Instance::again();
    let g = steady()?;
    ensure!(g.name.eq_ignore_ascii_case("new"), "name lost by a restart: {:?}", g.name);
    drop((b, c));
    Ok(())
}

/// A preview appears under the pointer only on an inactive tab, and goes away at once.
pub fn preview() -> Check {
    let s = trio()?;
    let g = one()?;
    let (x, y) = g.tab_point(0)?;
    move_to(x, y);
    pause(800);
    ensure!(card().is_none(), "preview of the tab already on screen");
    let (x, y) = g.tab_point(1)?;
    move_to(x, y);
    ensure!(until(|| card().is_some()), "no preview");
    let r = card().and_then(Win::rect).unwrap_or_default();
    ensure!(!r.contains(x, y) && r.t >= g.frame.t, "the preview hides the bar: {r:?}");
    let (x, y) = g.tab_point(2)?;
    move_to(x, y);
    pause(60);
    ensure!(card().is_some(), "the preview did not follow to the next tab");
    move_to(g.frame.l + 400, g.frame.t + 300);
    pause(60);
    ensure!(until(|| card().is_none()), "preview left on screen");
    move_to(x, y);
    ensure!(until(|| card().is_some()), "no second preview");
    click(x, y);
    pause(60);
    ensure!(card().is_none(), "preview left after the click");
    ensure!(until(|| win::foreground() == s.c.win), "click lost");
    order("set previews no");
    let (x, y) = g.tab_point(0)?;
    move_to(x, y);
    pause(800);
    ensure!(card().is_none(), "preview despite the setting");
    Ok(())
}

/// Model a late stacking request on the original monitor without needing two monitors.
/// A tab can be perfectly aligned and still cover the successor after the middle tab leaves.
pub fn successor() -> Check {
    let s = trio()?;
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == b), "Beta did not take focus");
    let g = steady()?;
    ensure!(g.active == Some(b), "Beta should be selected");
    c.stack_below(a);
    ensure!(until(|| in_front(b, a) && in_front(a, c)), "could not arrange the covered successor");
    order(&format!("detach {}", b.0));
    ensure!(until(|| one().is_ok_and(|g| order_of(&g) == [a, c])), "middle tab did not detach");
    let after = steady()?;
    ensure!(after.active == Some(c) && in_front(c, a), "successor still covered: {after:?}");
    ensure!(after.frame.close_to(g.frame, 1), "detaching changed group bounds");
    ensure!(win::foreground() == b, "the group stole focus from the detached tab");
    Ok(())
}

/// A tab goes to a group on another screen, whatever its density, and comes back.
pub fn move_across_screens() -> Check {
    let first = Monitor::at_rect(Rect::new(200, 200, 300, 300));
    let Some(other) = Monitor::all().into_iter().map(Monitor::at_rect).find(|m| m.full != first.full) else {
        println!("    skipped: a single screen");
        return Ok(());
    };
    let s = trio()?;
    let (l, t) = (other.work.l + 200, other.work.t + 200);
    let d = TestWindow::new("Delta", (l, t, 620, 420), &[]);
    let e = TestWindow::new("Epsilon", (l + 40, t + 40, 620, 420), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    let g = settled(2).map_err(|why| format!("before transfer: {why}"))?;
    let mut h = Hold::on(g[0].tab_point(1)?);
    h.to(gap(&g[1], 1), 40);
    h.rest();
    pause(500);
    let g = settled(2).map_err(|why| format!("after transfer: {why}"))?;
    ensure!(order_of(&g[1]) == [d.win, s.b.win, e.win], "not moved to the other screen: {:?}", order_of(&g[1]));
    let mut h = Hold::on(g[1].tab_point(1)?);
    h.to((400, 860), 40);
    h.rest();
    pause(700);
    settled(2).map_err(|why| format!("after detach: {why}"))?;
    let (now, was) = (s.b.win.rect().unwrap_or_default(), s.b.start);
    ensure!((now.w() - was.w()).abs() <= 2 && (now.h() - was.h()).abs() <= 2, "size {now:?} instead of {was:?}");
    Ok(())
}

/// The last dissolved group comes back, name and order included.
pub fn reform() -> Check {
    let s = trio()?;
    order(&format!("rename {} Work", s.a.win.0));
    let before = steady()?;
    order(&format!("dissolve {}", s.a.win.0));
    ensure!(until(|| groups().is_empty()), "group not dissolved");
    order("reform");
    until(|| groups().len() == 1);
    let g = steady()?;
    ensure!(order_of(&g) == order_of(&before) && g.name == "Work", "not the same group: {g:?}");
    ensure!(g.frame == before.frame, "not at the same place: {:?}", g.frame);
    Ok(())
}

/// Tabs and groups handled at random for 50 s, TabSpace killed three times: no window may be lost, no group may come apart,
/// and every window is still on screen at the end. `BENCH_WINDOWS` replaces the test windows by real applications.
pub fn shuffle() -> Check {
    let guests = env::var("BENCH_WINDOWS").unwrap_or_default();
    let mut wins: Vec<Win> = guests.split_whitespace().filter_map(|v| v.parse().ok()).map(Win).collect();
    let mine: Vec<TestWindow> = (0..if wins.is_empty() { 6 } else { 3 })
        .map(|i| TestWindow::new(&format!("Window {i}"), (150 + i * 140, 200 + i * 40, 700, 460), &[]))
        .collect();
    wins.extend(mine.iter().map(|t| t.win));
    let start: Vec<Option<Rect>> = wins.iter().map(|w| w.rect()).collect();
    let mut app = Instance::start();
    let (half, id) = (wins.len() / 2, |w: &Win| w.0.to_string());
    for part in [&wins[..half], &wins[half..]] {
        order(&format!("group {}", part.iter().map(id).collect::<Vec<_>>().join(" ")));
    }
    let (began, mut seed, mut turns, mut kills) = (Instant::now(), 2027u32, 0, 0);
    let mut done = [0; 7];
    while began.elapsed().as_secs() < 50 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let r = (seed >> 16) as usize;
        let (w, o) = (wins[(r >> 3) % wins.len()], wins[(r >> 7) % wins.len()]);
        let all = groups();
        let of = |w: Win| all.iter().position(|g| g.tabs.iter().any(|t| t.0 == w));
        turns += 1;
        let what = match (r % 8, of(w), of(o)) {
            // By hand if the tab can be seen, by command otherwise.
            (0..=2 | 5 | 6, Some(a), Some(b)) if a != b => {
                let i = all[a].tabs.iter().position(|t| t.0 == w).unwrap_or(0);
                let (from, to) = (all[a].bar, all[b].bar);
                to.into_iter().chain(all[b].active).chain(from).chain(all[a].active).for_each(raise);
                let (at, end) = (all[a].tab_point(i)?, gap(&all[b], r % 3));
                if win::top_at(end.0, end.1, &[]) == to && win::top_at(at.0, at.1, &[]) == from {
                    let mut h = Hold::on(at);
                    h.to(end, 15);
                    h.rest();
                    0
                } else {
                    order(&format!("move {} {} {}", w.0, o.0, r % 3));
                    1
                }
            }
            (0 | 1, None, Some(_)) => {
                order(&format!("add {} {}", o.0, w.0));
                2
            }
            (3, Some(a), _) if all[a].tabs.len() > 2 => {
                order(&format!("detach {}", w.0));
                3
            }
            (4, Some(a), Some(b)) if a != b => {
                order(&format!("merge {} {}", w.0, o.0));
                4
            }
            (2 | 5 | 6, None, None) if w != o => {
                order(&format!("group {} {}", w.0, o.0));
                5
            }
            // Two groups again, or nothing could move from one to the other.
            (5 | 6, Some(_), Some(_)) if all.len() == 1 && all[0].tabs.len() > 3 && w != o => {
                order(&format!("group {} {}", w.0, o.0));
                5
            }
            (7, ..) if kills < 3 && turns % 8 == 0 => {
                kills += 1;
                app.0.kill().map_err(|e| e.to_string())?;
                ensure!(until(|| !journal_path().exists()), "the guardian did nothing");
                app = Instance::again();
                6
            }
            _ => continue,
        };
        done[what] += 1;
        pause(450);
        let whole = || {
            let all = groups();
            let mut seen: Vec<Win> = all.iter().flat_map(order_of).collect();
            let n = seen.len();
            seen.sort_unstable_by_key(|w| w.0);
            seen.dedup();
            seen.len() == n && all.iter().all(|g| g.tabs.len() > 1 && g.aligned() && bar_ok(g).is_ok())
        };
        ensure!(until(whole), "turn {turns}, action {what}: {:?}", groups());
        for w in &wins {
            let r = w.visible_rect().unwrap_or_default();
            ensure!(w.visible() && Monitor::shows(r), "turn {turns}, action {what}: window {} lost at {r:?}", w.0);
        }
    }
    println!(
        "    {} tabs carried by hand, {} by command, {} added, {} detached, {} merges, {} new groups, {} forced stops",
        done[0], done[1], done[2], done[3], done[4], done[5], done[6]
    );
    drop(app);
    pause(900);
    for (w, r) in wins.iter().zip(&start) {
        ensure!(w.exists() && w.visible(), "window {} lost at the end", w.0);
        // Those released on the way stay where they were left, so their place cannot be compared.
        ensure!(w.rect().is_some_and(Monitor::shows) && r.is_some(), "window {} off the screen", w.0);
    }
    Ok(())
}

pub fn wheel(delta: i32) {
    send(&[INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT { dwFlags: MOUSEEVENTF_WHEEL, mouseData: delta as u32, ..Default::default() },
        },
    }]);
}
