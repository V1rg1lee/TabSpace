//! Scenarios of everyday tab management: pinned tabs, several tabs chosen together, names, order of use, sides and sizes
//! of the bar, bars that hide, groups that stay on top.

use super::dragging::Hold;
use super::tabs::{Pair, gap, order_of, settled};
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_SHIFT};

/// A click with keys held.
pub fn click_with(held: &[u16], at: (i32, i32)) {
    held.iter().for_each(|&k| key_part(k, true));
    pause(20);
    click(at.0, at.1);
    pause(20);
    held.iter().rev().for_each(|&k| key_part(k, false));
    pause(60);
}

pub fn ids(wins: &[Win]) -> String {
    wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")
}

/// Waits for the only group to have these tabs, in this order.
fn ordered(wins: &[Win], what: &str) -> Check {
    ensure!(until(|| one().is_ok_and(|g| order_of(&g) == wins)), "{what}: {:?} instead of {wins:?}", one());
    Ok(())
}

/// Pinned tabs stay first, are hard to close by mistake, follow their window, and come back after a restart.
pub fn pinned() -> Check {
    let Set { a, b, c, app } = trio()?;
    order(&format!("pin {}", c.win.0));
    ordered(&[c.win, a.win, b.win], "pinned")?;
    let g = steady()?;
    ensure!(g.pinned == 1, "{} pinned tab(s)", g.pinned);
    let l = g.layout();
    let (icon, other) = (l.tab(0).unwrap_or_default(), l.tab(1).unwrap_or_default());
    ensure!(icon.w() * 2 < other.w(), "a pinned tab is supposed to be reduced to its icon: {icon:?} {other:?}");
    // An ordinary tab cannot go before it, nor a pinned one after the others.
    let mut h = Hold::on(g.tab_point(2)?);
    h.to((icon.l + 2, g.tab_point(0)?.1), 20);
    h.rest();
    ordered(&[c.win, b.win, a.win], "dragged before a pinned tab")?;
    let g = steady()?;
    let mut h = Hold::on(g.tab_point(0)?);
    h.to(g.tab_point(2)?, 20);
    h.rest();
    ordered(&[c.win, b.win, a.win], "pinned tab dragged after the others")?;
    // The middle button closes nothing here; the shape of the tab has no close button.
    let (x, y) = one()?.tab_point(0)?;
    move_to(x, y);
    pause(40);
    button(MOUSEEVENTF_MIDDLEDOWN);
    button(MOUSEEVENTF_MIDDLEUP);
    pause(300);
    ensure!(c.win.exists(), "a pinned tab was closed by the middle button");
    // It keeps its pin in another group.
    let d = TestWindow::new("Delta", (1000, 500, 520, 360), &[]);
    let e = TestWindow::new("Epsilon", (1040, 540, 480, 320), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    settled(2)?;
    order(&format!("move-all {} {}", c.win.0, e.win.0));
    let g = settled(2)?;
    ensure!(order_of(&g[1]) == [c.win, d.win, e.win] && g[1].pinned == 1, "pin lost on the way: {:?}", g[1]);
    drop(app);
    pause(300);
    let _p = Instance::again();
    let g = settled(2)?;
    let back = g.iter().find(|g| g.tabs.len() == 3).ok_or("no group of three")?;
    ensure!(back.pinned == 1 && back.tabs[0].0 == c.win, "pin lost by a restart: {back:?}");
    // Alone, a window has no pin.
    order(&format!("detach {}", c.win.0));
    settled(2)?;
    order(&format!("add {} {}", e.win.0, c.win.0));
    let g = settled(2)?;
    ensure!(g.iter().all(|g| g.pinned == 0), "a detached tab came back pinned: {g:?}");
    Ok(())
}

/// Ctrl and Shift choose tabs; Escape, an ordinary click or another application forgets them.
pub fn choosing() -> Check {
    let p = Pair::open()?;
    let (a, b, c) = (p.s.a.win, p.s.b.win, p.s.c.win);
    let g = settled(2)?;
    let chosen = |want: &[Win], what: &str| {
        let now = || groups().iter().flat_map(|g| g.chosen.clone()).collect::<Vec<_>>();
        ensure!(until(|| now() == want), "{what}: {:?} instead of {want:?}", now());
        Ok(())
    };
    let at = |i: usize| g[0].tab_point(i);
    click_with(&[VK_CONTROL], at(2)?);
    chosen(&[a, c], "Ctrl+click")?;
    ensure!(win::foreground() == a, "Ctrl+click changed the tab in use: {}", front());
    click_with(&[VK_CONTROL], at(2)?);
    chosen(&[a], "Ctrl+click again")?;
    keys(&[VK_ESCAPE]);
    chosen(&[], "Escape with one tab chosen")?;
    click_with(&[VK_SHIFT], at(2)?);
    chosen(&[a, b, c], "Shift+click")?;
    p.s.a.heard();
    keys(&[VK_ESCAPE]);
    chosen(&[], "Escape")?;
    pause(100);
    ensure!(!p.s.a.heard().iter().any(|l| l.starts_with("key")), "Escape reached the application too");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| p.s.a.heard().iter().any(|l| l.starts_with("key"))), "Escape was not given back");
    click_with(&[VK_CONTROL], at(1)?);
    chosen(&[a, b], "chosen again")?;
    let (x, y) = at(2)?;
    click(x, y);
    chosen(&[], "ordinary click")?;
    ensure!(until(|| win::foreground() == c), "ordinary click lost: {}", front());
    // One of the chosen tabs pressed and released: a click like any other.
    click_with(&[VK_CONTROL], at(0)?);
    let (x, y) = at(0)?;
    click(x, y);
    chosen(&[], "click on a chosen tab")?;
    ensure!(until(|| win::foreground() == a), "click on a chosen tab lost: {}", front());
    // Chosen in the other group: that group comes to the front, and the first choice is forgotten.
    click_with(&[VK_CONTROL], at(1)?);
    let (first, second) = (groups()[1].tabs[0].0, groups()[1].tabs[1].0);
    let other = groups()[1].clone();
    let i = usize::from(other.active == Some(first));
    click_with(&[VK_CONTROL], other.tab_point(i)?);
    chosen(&[first, second], "chosen in another group")?;
    ensure!(until(|| Some(win::foreground()) == other.active), "the other group is not in front: {}", front());
    let f = groups()[0].frame;
    click(f.l + 60, f.b - 40);
    chosen(&[], "another group in front")?;
    p.returned()
}

/// Several tabs carried together: to another group, then away from any bar, then all of them.
pub fn carried() -> Check {
    let p = Pair::open()?;
    let (a, b, c, d, e) = (p.s.a.win, p.s.b.win, p.s.c.win, p.d.win, p.e.win);
    let g = settled(2)?;
    let host = g[0].frame;
    click_with(&[VK_CONTROL], g[0].tab_point(2)?);
    let mut h = Hold::on(g[0].tab_point(2)?);
    h.to(gap(&g[1], 1), 30);
    // Given up: nothing changed.
    keys(&[VK_ESCAPE]);
    pause(80);
    h.rest();
    let g = settled(2)?;
    ensure!(order_of(&g[0]) == [a, b, c] && order_of(&g[1]) == [d, e], "Escape changed something: {g:?}");
    if g[0].chosen.is_empty() {
        click_with(&[VK_CONTROL], g[0].tab_point(0)?);
    }
    let mut h = Hold::on(g[0].tab_point(2)?);
    h.to(gap(&g[1], 1), 30);
    h.rest();
    pause(300);
    // One tab does not make a group: Beta lives alone.
    let g = settled(1)?;
    ensure!(order_of(&g[0]) == [d, a, c, e], "not carried together: {:?}", order_of(&g[0]));
    ensure!(g[0].chosen.is_empty(), "still chosen after the move");
    ensure!(b.visible(), "Beta disappeared");
    // Two of the four, away from any bar.
    let (x, y) = g[0].tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a), "Alpha not active: {}", front());
    // In a narrow bar, the active tab is wider: the others are not where they were.
    click_with(&[VK_SHIFT], one()?.tab_point(2)?);
    ensure!(one()?.chosen.len() == 2, "not two chosen tabs: {:?}", one()?.chosen);
    let mut h = Hold::on(one()?.tab_point(1)?);
    // High enough for the whole window: lower, it would be brought back inside the screen, away from the pointer.
    let to = (700, 560);
    h.to((700, 250), 25);
    h.to(to, 25);
    h.rest();
    pause(200);
    let g = settled(2)?;
    let new = g.iter().find(|g| order_of(g) == [a, c]).ok_or_else(|| format!("no new group: {g:?}"))?;
    ensure!(new.bar.and_then(Win::rect).is_some_and(|r| r.contains(to.0, to.1)), "not under the pointer: {new:?}");
    ensure!(g.iter().any(|g| order_of(g) == [d, e]), "the first group changed: {g:?}");
    // Left alone, Beta kept the place of the group it was in, where the user saw it. The others go back to theirs.
    let left = b.rect();
    order("quit");
    for t in p.all() {
        let to = if t.win == b { left } else { Some(t.start) };
        ensure!(until(|| t.win.rect() == to), "not returned: {:?} instead of {to:?}", t.win.rect());
    }
    ensure!(
        b.visible_rect().is_some_and(|r| r.close_to(host, 1)),
        "Beta moved: {:?} instead of {host:?}",
        b.visible_rect()
    );
    ensure!(until(|| !journal_path().exists()), "journal left behind");
    Ok(())
}

/// A name of its own: typed over the tab, kept by moves and restarts, taken back.
pub fn tab_names() -> Check {
    let Set { a, b, c, app } = trio()?;
    let named = |i: usize| one().map(|g| g.marks[i].0.clone()).unwrap_or_default();
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    pause(60);
    click(x, y);
    ensure!(
        until(|| win::foreground().class() == "TabSpaceRename"),
        "no field after a double click on a tab: {}",
        front()
    );
    for k in *b"NOTES" {
        keys(&[k.into()]);
    }
    keys(&[VK_RETURN]);
    ensure!(until(|| named(1).eq_ignore_ascii_case("notes")), "tab not named: {:?}", named(1));
    ensure!(until(|| win::foreground() == b.win), "the keyboard did not go back to the application: {}", front());
    ensure!(b.win.title() == "Beta", "the title of the application changed: {:?}", b.win.title());
    drop(app);
    pause(300);
    let app = Instance::again();
    steady()?;
    ensure!(named(1).eq_ignore_ascii_case("notes"), "name lost by a restart: {:?}", named(1));
    // Detached, then taken back.
    order(&format!("detach {}", b.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "not detached");
    order(&format!("add {} {}", a.win.0, b.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "not taken back");
    let at = one()?.tabs.iter().position(|t| t.0 == b.win).unwrap_or(0);
    ensure!(named(at).eq_ignore_ascii_case("notes"), "name lost by the way: {:?}", named(at));
    let log = fs::read_to_string(state_dir().join("diagnostic.log")).unwrap_or_default().to_lowercase();
    ensure!(!log.contains("notes"), "the name is in the diagnostic log");
    order(&format!("name-tab {}", b.win.0));
    ensure!(until(|| named(at).is_empty()), "name not taken back: {:?}", named(at));
    drop((app, c));
    Ok(())
}

/// Several windows asked to close: pinned ones stay, and one that asks a question is shown and waited for.
pub fn closing_many() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &["asks"]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let d = TestWindow::new("Delta", (190, 350, 700, 460), &[]);
    let _p = Instance::start();
    order(&format!("group {}", ids(&[a.win, b.win, c.win, d.win])));
    steady()?;
    let (x, y) = one()?.tab_point(3)?;
    click(x, y);
    ensure!(until(|| win::foreground() == d.win), "Delta not active: {}", front());
    order(&format!("close-all {}", ids(&[b.win, c.win])));
    ensure!(until(|| !c.win.exists()), "Gamma not closed");
    ensure!(until(|| b.heard().iter().any(|l| l == "asked to close")), "Beta was not asked");
    ensure!(until(|| win::foreground().owner() == Some(b.win)), "the question is not in front: {}", front());
    // Asked again, it does not get a second question.
    order(&format!("close-all {}", b.win.0));
    pause(300);
    ensure!(b.heard().is_empty(), "asked twice");
    win::foreground().request_close();
    pause(200);
    ensure!(b.win.exists() && a.win.exists(), "a window was closed against its answer");
    let g = steady()?;
    ensure!(order_of(&g) == [a.win, b.win, d.win], "wrong tabs left: {g:?}");
    Ok(())
}

/// Back to the tab used before, further with the keys held; tabs by their number.
pub fn recent() -> Check {
    let s = trio()?;
    order("set recent-tab ctrl+alt+f9");
    order("set tab-keys ctrl+alt");
    pause(150);
    let f9 = windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_F9;
    let reach = |w: Win, what: &str| {
        ensure!(until(|| win::foreground() == w), "{what}: {}", front());
        Ok(())
    };
    // Order of use: Alpha, Beta, Gamma.
    keys(&[VK_CONTROL, VK_MENU, f9]);
    reach(s.b.win, "the tab used before")?;
    pause(200);
    keys(&[VK_CONTROL, VK_MENU, f9]);
    reach(s.a.win, "back again")?;
    pause(200);
    // Held: Beta, then Gamma.
    key_part(VK_CONTROL, true);
    key_part(VK_MENU, true);
    for w in [s.b.win, s.c.win] {
        key_part(f9, true);
        key_part(f9, false);
        let there = until(|| win::foreground() == w);
        if !there {
            key_part(VK_MENU, false);
            key_part(VK_CONTROL, false);
        }
        ensure!(there, "keys held: {}", front());
        pause(80);
    }
    key_part(VK_MENU, false);
    key_part(VK_CONTROL, false);
    pause(200);
    keys(&[VK_CONTROL, VK_MENU, f9]);
    reach(s.a.win, "after the keys were released")?;
    keys(&[VK_CONTROL, VK_MENU, b'3'.into()]);
    reach(s.c.win, "tab 3")?;
    keys(&[VK_CONTROL, VK_MENU, b'1'.into()]);
    reach(s.a.win, "tab 1")?;
    keys(&[VK_CONTROL, VK_MENU, b'7'.into()]);
    pause(150);
    reach(s.a.win, "a number without tab")
}

/// By name, by application, by use, in both directions; pinned tabs stay first.
pub fn sorted() -> Check {
    let s = trio()?;
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    let sort = |how: &str| order(&format!("sort {} {how}", a.0));
    sort("name down");
    ordered(&[c, b, a], "by name, from Z")?;
    sort("name");
    ordered(&[a, b, c], "by name")?;
    order(&format!("name-tab {} Zulu", a.0));
    sort("name");
    ordered(&[b, c, a], "by the name given to a tab")?;
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == c), "Gamma not active");
    sort("use");
    ordered(&[c, a, b], "last used first")?;
    order(&format!("pin {}", b.0));
    sort("name down");
    ordered(&[b, a, c], "pinned tab first")
}

/// On each side of the windows: they never move for the bar, the clicks fall on the right tab, moves, sizes, maximized and
/// minimized states work, tabs come and go.
pub fn sides() -> Check {
    for side in ["bottom", "left", "right"] {
        let s = trio()?;
        let before = one()?;
        let whole = |g: &GroupView| g.stance.edge(g.dpi()).outer(g.frame);
        order(&format!("look {} side {side}", s.a.win.0));
        let at = |e: String| format!("{side}: {e}");
        let g = steady().map_err(at)?;
        ensure!(format!("{:?}", g.stance.side).eq_ignore_ascii_case(side), "{side}: the bar is {:?}", g.stance.side);
        ensure!(whole(&g) == whole(&before), "{side}: the group moved: {:?} {:?}", whole(&before), whole(&g));
        for (i, w) in [(1, s.b.win), (2, s.c.win), (0, s.a.win)] {
            let (x, y) = one()?.tab_point(i)?;
            click(x, y);
            ensure!(until(|| win::foreground() == w), "{side}: tab {i} not reached: {}", front());
        }
        // By the title bar, by the bar, by a corner.
        let f = steady().map_err(at)?.frame;
        drag((f.l + 300, f.t + 14), (f.l + 380, f.t + 54), 20);
        let g = steady().map_err(at)?;
        ensure!(g.frame == f.offset(80, 40), "{side}: by the title bar: {:?}", g.frame);
        let e = g.empty_point()?;
        drag(e, (e.0 - 60, e.1 - 30), 20);
        let g2 = steady().map_err(at)?;
        ensure!(g2.frame == g.frame.offset(-60, -30), "{side}: by the bar: {:?} to {:?}", g.frame, g2.frame);
        // Reordered, then taken out and put back.
        let mut h = Hold::on(g2.tab_point(0)?);
        let to = g2.tab_point(2)?;
        h.to(if g2.stance.side.vertical() { (to.0, to.1 + 12) } else { (to.0 + 90, to.1) }, 20);
        h.rest();
        ordered(&[s.b.win, s.c.win, s.a.win], side)?;
        order(&format!("detach {}", s.b.win.0));
        let g = steady().map_err(at)?;
        ensure!(g.tabs.len() == 2, "{side}: not detached");
        raise(s.b.win);
        let v = s.b.win.visible_rect().unwrap_or_default();
        let mut h = Hold::on((v.l + 200, v.t + 12));
        h.to(gap(&g, 1), 30);
        h.rest();
        pause(200);
        ordered(&[s.c.win, s.b.win, s.a.win], "dropped on the bar")?;
        // Maximized, minimized and back.
        let f = steady().map_err(at)?.frame;
        s.b.win.show_async(SW_MAXIMIZE);
        pause(500);
        let g = steady().map_err(at)?;
        let work = Monitor::at_rect(g.frame).work;
        ensure!(g.max && whole(&g) == work, "{side}: maximized: {:?} in {work:?}", g.frame);
        s.b.win.show_async(SW_RESTORE);
        pause(500);
        let g = steady().map_err(at)?;
        ensure!(g.frame.close_to(f, 1), "{side}: restored at {:?} instead of {f:?}", g.frame);
        s.b.win.show_async(SW_MINIMIZE);
        ensure!(until(|| one().is_ok_and(|g| g.min && !g.shown)), "{side}: not minimized");
        s.b.win.show_async(SW_RESTORE);
        ensure!(until(|| one().is_ok_and(|g| !g.min && g.shown)), "{side}: not back");
        steady().map_err(at)?;
        // Icons only, then the usual bar.
        order(&format!("look {} bar icons", s.a.win.0));
        steady().map_err(at)?;
        order(&format!("look {} bar none", s.a.win.0));
        order(&format!("look {} side none", s.a.win.0));
        let g = steady().map_err(at)?;
        ensure!(g.stance == before.stance, "{side}: not back to the settings: {:?}", g.stance);
        order("quit");
        // Beta was detached, then carried by hand: that is its place now.
        ensure!(
            until(|| [&s.a, &s.c].iter().all(|t| t.win.rect() == Some(t.start))),
            "{side}: not returned at the end"
        );
        ensure!(s.b.win.visible_rect().is_some_and(Monitor::shows), "{side}: Beta is not on screen");
        pause(300);
    }
    Ok(())
}

/// The bar comes when the pointer rests on its line, and goes when it leaves; the windows never move.
pub fn hiding() -> Check {
    for side in ["top", "left"] {
        let s = trio()?;
        order(&format!("look {} side {side}", s.a.win.0));
        order(&format!("look {} hide always", s.a.win.0));
        move_to(1500, 900);
        pause(700);
        let g = one()?;
        ensure!(!g.out && g.aligned(), "{side}: the bar did not hide: {g:?}");
        let line = g.strip();
        ensure!(line.w().min(line.h()) <= scale(14, g.dpi()), "{side}: more than a line is left: {line:?}");
        let f = g.frame;
        let on = if side == "left" { (line.l + 3, (line.t + line.b) / 2) } else { ((line.l + line.r) / 2, line.t + 3) };
        // Only crossed: nothing appears.
        move_to(on.0, on.1);
        pause(40);
        move_to(f.l + 300, f.t + 200);
        pause(300);
        ensure!(!one()?.out, "{side}: a pointer that passes opened the bar");
        move_to(on.0, on.1);
        ensure!(until(|| one().is_ok_and(|g| g.out)), "{side}: the bar does not come");
        // It must not go away and come back under a pointer that does not move.
        for _ in 0..12 {
            pause(100);
            ensure!(one()?.out, "{side}: the bar blinks under the pointer");
        }
        let g = one()?;
        ensure!(g.frame == f && g.aligned(), "{side}: the windows moved: {:?}", g.frame);
        let (x, y) = g.tab_point(1)?;
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "{side}: tab not reached: {}", front());
        move_to(f.l + 400, f.t + 300);
        ensure!(until(|| one().is_ok_and(|g| !g.out)), "{side}: the bar stays");
        // By the keyboard, whatever the pointer does.
        order("set show-bar ctrl+alt+f9");
        pause(100);
        let f9 = windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_F9;
        keys(&[VK_CONTROL, VK_MENU, f9]);
        ensure!(until(|| one().is_ok_and(|g| g.out)), "{side}: shortcut without effect");
        pause(1800);
        ensure!(one()?.out, "{side}: opened by the keyboard, the bar went away by itself");
        keys(&[VK_CONTROL, VK_MENU, f9]);
        ensure!(until(|| one().is_ok_and(|g| !g.out)), "{side}: the shortcut does not hide the bar");
        ensure!(one()?.frame == f, "{side}: the windows moved");
        order(&format!("look {} hide never", s.a.win.0));
        steady()?;
    }
    Ok(())
}

/// A group kept on top is above the others, whatever is clicked; nothing of it stays, even after a crash.
pub fn on_top() -> Check {
    for end in ["off", "detach", "quit", "crash"] {
        let mut s = trio()?;
        let all = [s.a.win, s.b.win, s.c.win];
        order(&format!("look {} on-top yes", s.a.win.0));
        ensure!(until(|| all.iter().all(|w| w.topmost())), "windows not on top");
        ensure!(one()?.top && one()?.bar.is_some_and(Win::topmost), "the bar is not on top");
        let out = TestWindow::new("Stranger", (900, 150, 500, 700), &[]);
        click(1300, 800);
        ensure!(until(|| win::foreground() == out.win), "Stranger not active: {}", front());
        ensure!(in_front(s.a.win, out.win), "another application covers the group");
        let (x, y) = one()?.tab_point(1)?;
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "tab not reached: {}", front());
        steady()?;
        s.b.win.show_async(SW_MINIMIZE);
        ensure!(until(|| all.iter().all(|w| w.minimized())), "not minimized");
        s.b.win.show_async(SW_RESTORE);
        ensure!(until(|| all.iter().all(|w| !w.minimized())), "not restored");
        steady()?;
        ensure!(all.iter().all(|w| w.topmost()), "no longer on top after a return");
        match end {
            "off" => _ = order(&format!("look {} on-top no", s.a.win.0)),
            "detach" => {
                order(&format!("detach {}", s.c.win.0));
                ensure!(until(|| !s.c.win.topmost()), "a detached window stays on top");
                ensure!(s.a.win.topmost(), "the group left the top with a detached window");
                order(&format!("dissolve {}", s.a.win.0));
            }
            "quit" => _ = order("quit"),
            _ => s.app.0.kill().map_err(|e| e.to_string())?,
        }
        ensure!(until(|| all.iter().all(|w| !w.topmost())), "{end}: a window stays on top of everything");
        pause(300);
    }
    Ok(())
}

/// A file carried by another program: resting on a tab brings its window, where it can be released. The bar itself takes
/// nothing, and the file is never touched.
pub fn file_drag() -> Check {
    let file = std::env::temp_dir().join(format!("tabspace-test-{}.txt", std::process::id()));
    fs::write(&file, "disposable").map_err(|e| e.to_string())?;
    let done = with_file(&file);
    let kept = fs::read_to_string(&file);
    fs::remove_file(&file).map_err(|e| e.to_string())?;
    done?;
    ensure!(kept.is_ok_and(|t| t == "disposable"), "the file changed");
    Ok(())
}

fn with_file(file: &std::path::Path) -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &["takes"]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let app = Instance::start();
    order(&format!("group {}", ids(&[a.win, b.win, c.win])));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    let carries = format!("drags={}", file.display());
    let source = TestWindow::new("Source", (1150, 600, 420, 260), &[&carries]);
    click(1300, 612);
    ensure!(until(|| win::foreground() == source.win), "the source is not in front");
    let from = (1350, 760);
    let released = |what: &str, effect: u32| {
        let mut all = Vec::new();
        let told = until(|| {
            all.extend(source.heard());
            all.iter().any(|l| l.starts_with("released"))
        });
        ensure!(told, "{what}: still carrying");
        ensure!(all.iter().any(|l| *l == format!("released effect={effect}")), "{what}: {all:?}");
        Ok(())
    };
    let g = one()?;
    ensure!(g.active == Some(a.win), "Alpha should be in use");

    // Crossed on the way: nothing opens.
    let mut h = Hold::on(from);
    let (x, y) = g.tab_point(1)?;
    h.to((x, y + 160), 30);
    h.to((x, y - 60), 12);
    pause(500);
    ensure!(one()?.active == Some(a.win), "a tab opened when crossed");
    // Rests on Beta: its window comes, and the program that carries keeps the keyboard.
    h.to((x, y), 8);
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(b.win))), "Beta did not open: {:?}", one()?.active);
    let middle = ((g.frame.l + g.frame.r) / 2, (g.frame.t + g.frame.b) / 2);
    ensure!(until(|| win::top_at(middle.0, middle.1, &[]) == Some(b.win)), "Beta is not in sight");
    ensure!(win::foreground() == source.win, "the keyboard was taken from the source: {}", front());
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "not aligned: {:?}", one()?);
    // On to its window, and released there.
    h.to(middle, 20);
    drop(h);
    released("on Beta", 1)?;
    ensure!(until(|| b.heard().iter().any(|l| l == "received")), "Beta received nothing");

    // Released on the bar: refused, and nothing changes.
    let mut h = Hold::on(from);
    h.to(g.tab_point(2)?, 30);
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(c.win))), "Gamma did not open");
    drop(h);
    released("on the bar", 0)?;
    ordered(&[a.win, b.win, c.win], "released on the bar")?;

    // The group works as before.
    let (x, y) = g.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active: {}", front());
    // A hidden bar comes out first, then the tab under it.
    order(&format!("look {} hide always", a.win.0));
    ensure!(
        until(|| one().is_ok_and(|g| !g.out && g.stance.hiding == tabspace::model::bar::Hiding::Always)),
        "not hidden"
    );
    click(from.0, 640);
    released("a click on the source", 0)?;
    let bar = one()?.bar.and_then(Win::rect).ok_or("no bar")?;
    let mut h = Hold::on(from);
    h.to(((bar.l + bar.r) / 2, bar.t + 2), 30);
    ensure!(until(|| one().is_ok_and(|g| g.out)), "the hidden bar did not come");
    let (x, y) = one()?.tab_point(1)?;
    h.to((x, y), 10);
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(b.win))), "no tab opened on the hidden bar");
    keys(&[VK_ESCAPE]);
    released("Escape", 0)?;
    drop(h);
    drop(app);
    for t in [&a, &b, &c] {
        ensure!(until(|| t.win.rect() == Some(t.start)), "not returned: {:?}", t.win.rect());
    }
    Ok(())
}

/// Starting with Windows is off until asked for, points to this program only, and leaves nothing behind once off. The
/// real key is never touched: a test has its own, which Windows does not read.
pub fn startup() -> Check {
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_BINARY, RRF_RT_REG_SZ, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
    };
    let root = format!(r"Software\{}", tabspace::recovery::journal::instance_name("TabSpaceTest"));
    ensure!(root.len() > r"Software\TabSpaceTest-".len(), "this test has no instance of its own");
    let (tree, name) = (win::wide(&root), win::wide("TabSpace"));
    let read = |key: &str| {
        let (key, mut b, mut size) = (win::wide(key), [0u16; 1024], 2048u32);
        // SAFETY: `size` is that of the buffer, and the texts live during the call.
        let error = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                b.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (error == 0).then(|| String::from_utf16_lossy(&b[..(size as usize / 2).saturating_sub(1)]))
    };
    let run = format!(r"{root}\Microsoft\Windows\CurrentVersion\Run");
    let real = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let before = read(real);
    let app = Instance::start();
    let says = |what: &str| until(|| dump().contains(&format!("startup {what}")));
    let check = || {
        ensure!(says("Off") && read(&run).is_none(), "on without being asked");
        order("start-with-windows on");
        ensure!(says("On"), "not on");
        let line = read(&run).unwrap_or_default();
        ensure!(line == format!("\"{}\"", exe("tabspace.exe").display()), "wrong command: {line}");
        // Turned off in the Task Manager: the choice of the user there is respected, and told.
        let (key, off) =
            (win::wide(&format!(r"{root}\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run")), [3u8; 12]);
        // SAFETY: the texts and the value live during the call, which receives the size of the value.
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_BINARY, off.as_ptr().cast(), 12);
        }
        ensure!(says("Blocked"), "what Windows turned off is not told");
        order("start-with-windows off");
        ensure!(says("Off") && read(&run).is_none(), "still there once off");
        // Off twice is not an error.
        order("start-with-windows off");
        ensure!(says("Off"), "not off");
        Ok(())
    };
    let done = check();
    // SAFETY: the text lives during the call. This key was created by this test only.
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, tree.as_ptr()) };
    drop(app);
    done?;
    ensure!(read(real) == before, "the real key changed");
    Ok(())
}

/// What groups of 3, 10, 25 and 50 windows cost: memory, rest, one switch, and actions on half of the tabs.
pub fn measured() -> Check {
    use super::compare::{stats, usage};
    let app = Instance::start();
    let pid = app.0.id();
    let all = |w: &[TestWindow]| ids(&w.iter().map(|t| t.win).collect::<Vec<_>>());
    println!("    without group: {:.1} MB", usage(&[pid]).1);
    let mut wins: Vec<TestWindow> = Vec::new();
    for count in [3, 10, 25, 50] {
        while wins.len() < count {
            wins.push(TestWindow::new(&format!("Window {}", wins.len()), (300, 260, 900, 560), &[]));
        }
        let whole = |n: usize| {
            let t = Instant::now();
            let there = || groups().iter().any(|g| g.tabs.len() == n && g.aligned());
            while !there() && t.elapsed().as_secs() < 15 {
                pause(5);
            }
            ensure!(there(), "{count} windows: no group of {n}");
            Ok(t.elapsed().as_secs_f64() * 1000.0)
        };
        order(&format!("group {}", all(&wins)));
        let formed = whole(count)?;
        // Two tabs in turn, chosen by command, from the order to the window in front.
        let g = one()?;
        let (x, y) = g.tab_point(g.first)?;
        click(x, y);
        pause(400);
        let mut switch = Vec::new();
        let cpu = usage(&[pid]).0;
        for i in 0..24 {
            let g = one()?;
            let (x, y) = g.tab_point(g.first + (i + 1) % 2)?;
            let want = g.tabs[g.first + (i + 1) % 2].0;
            move_to(x, y);
            pause(60);
            only_ours(g.bar.ok_or("no bar")?, "a click");
            let t = Instant::now();
            press(x, y);
            while win::foreground() != want && t.elapsed().as_millis() < 1000 {
                std::hint::spin_loop();
            }
            switch.push(t.elapsed().as_secs_f64() * 1000.0);
            button(MOUSEEVENTF_LEFTUP);
            // Not twice on one tab: that opens the field for its name.
            pause(20);
        }
        let cost = (usage(&[pid]).0 - cpu) / 24.0;
        let half = &wins[..count.div_ceil(2)];
        let mut line = format!(
            "    {count} windows: grouped in {formed:.0} ms; click to window {}; {cost:.1} ms of processor",
            stats(&mut switch)
        );
        let mut timed = |what: &str, command: String, done: &dyn Fn() -> bool| {
            let t = Instant::now();
            order(&command);
            while !done() && t.elapsed().as_secs() < 15 {
                pause(3);
            }
            line += &format!("; {what} {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
            ensure!(done(), "{count} windows: {what} not done");
            Ok(())
        };
        let n = half.len();
        timed("half pinned", format!("pin {}", all(half)), &|| one().is_ok_and(|g| g.pinned == n))?;
        order(&format!("unpin {}", all(half)));
        timed("bar on the left", format!("look {} side left", wins[0].win.0), &|| {
            one().is_ok_and(|g| g.aligned() && g.stance.side == tabspace::model::bar::Side::Left)
        })?;
        order(&format!("look {} side none", wins[0].win.0));
        whole(count)?;
        if count > 3 {
            timed("half to a new group", format!("split {}", all(half)), &|| {
                let g = groups();
                g.len() == 2 && g.iter().all(GroupView::aligned)
            })?;
            timed("and back", format!("move-all {} to {}", all(half), wins[count - 1].win.0), &|| {
                one().is_ok_and(|g| g.tabs.len() == count && g.aligned())
            })?;
        }
        pause(1200);
        let (before, t) = (usage(&[pid]), Instant::now());
        pause(4000);
        let rest = (usage(&[pid]).0 - before.0) / t.elapsed().as_secs_f64();
        let t = Instant::now();
        order(&format!("dissolve {}", wins[0].win.0));
        let gone = t.elapsed().as_secs_f64() * 1000.0;
        ensure!(until(|| groups().is_empty()), "not dissolved");
        println!(
            "{line}; dissolved in {gone:.0} ms; {:.1} MB private, {:.1} MB working set; at rest {rest:.2} ms per second",
            before.1, before.2
        );
    }
    drop(app);
    Ok(())
}
