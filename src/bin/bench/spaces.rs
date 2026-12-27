//! Scenarios on virtual desktops.
//!
//! The desktops of the user are written down first and compared at the end. A test creates its own, whose names start
//! with [`PREFIX`], and only those are ever removed: at the end of the test, or by the next run if this one is killed.

use super::reliability::kill_tree;
use super::*;
use tabspace::spaces::{Desktop, Layout};
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const PREFIX: &str = "TabSpace test";

/// Desktops as they were before the test, restored with this value.
pub struct Desktops {
    pub sp: Spaces,
    before: Layout,
}

impl Desktops {
    pub fn enter() -> Result<Self, String> {
        let sp = Spaces::open();
        ensure!(sp.can_move(), "internal interfaces missing: feature unavailable on this version");
        let before = Layout::read().ok_or("the desktops cannot be read in the registry")?;
        ensure!(sp.count() == Some(before.desktops().len() as u32), "the registry and Explorer disagree");
        ensure!(sp.current() == Some(before.current()), "the registry names another current desktop");
        Ok(Self { sp, before })
    }
    pub fn home(&self) -> u128 {
        self.before.current()
    }
    /// New desktop of the test, without going there.
    pub fn add(&self, name: &str) -> Result<u128, String> {
        let id = self.sp.create().ok_or("desktop not created")?;
        ensure!(self.sp.rename(id, &format!("{PREFIX} {name}")), "desktop not named");
        ensure!(until(|| find(name).is_some_and(|d| d.id == id)), "new desktop missing in the registry");
        Ok(id)
    }
    pub fn go(&self, to: u128) -> Check {
        ensure!(self.sp.switch(to), "switch refused");
        ensure!(until(|| Layout::read().is_some_and(|l| l.current() == to)), "the switch is not in the registry");
        Ok(())
    }
    /// Removes the desktops of the test, then checks that those of the user did not change.
    pub fn restore(&self) -> Check {
        self.clean();
        ensure!(until(|| Layout::read().as_ref() == Some(&self.before)), "the desktops of the user changed");
        Ok(())
    }
    fn clean(&self) {
        if self.sp.current() != Some(self.home()) {
            self.sp.switch(self.home());
        }
        clean_up(&self.sp, self.home());
    }
}

impl Drop for Desktops {
    fn drop(&mut self) {
        self.clean();
    }
}

fn find(name: &str) -> Option<Desktop> {
    let full = format!("{PREFIX} {name}");
    Layout::read()?.desktops().iter().find(|d| d.name == full).cloned()
}

fn clean_up(sp: &Spaces, home: u128) {
    for d in Layout::read().iter().flat_map(Layout::desktops).filter(|d| d.name.starts_with(PREFIX) && d.id != home) {
        sp.remove(d.id, home);
    }
}

/// Removes the desktops left by an interrupted run.
pub fn remove_leftovers() {
    let Some(l) = Layout::read() else { return };
    let ours = |d: &&Desktop| d.name.starts_with(PREFIX);
    let Some(home) = l.desktops().iter().find(|d| !ours(d)).filter(|_| l.desktops().iter().any(|d| ours(&d))) else {
        return;
    };
    let sp = Spaces::open();
    if l.desktops().iter().any(|d| ours(&d) && d.id == l.current()) {
        sp.switch(home.id);
    }
    clean_up(&sp, home.id);
    println!("desktops of an interrupted test removed");
}

fn group_with(w: Win) -> Option<GroupView> {
    groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == w))
}

/// Waits for the end of the move of the group of `w`, then checks that all its windows are on `to`.
fn arrived(d: &Desktops, w: Win, to: u128) -> Result<GroupView, String> {
    ensure!(until(|| group_with(w).is_some_and(|g| !g.moving && g.space == to)), "not arrived: {:?}", group_with(w));
    let g = group_with(w).ok_or("group lost")?;
    for t in &g.tabs {
        ensure!(d.sp.desktop_of(t.0) == to, "a window did not follow");
    }
    let here = Layout::read().is_some_and(|l| l.current() == to);
    ensure!(until(|| group_with(w).is_some_and(|g| g.shown == here)), "bar shown: {}, expected {here}", !here);
    Ok(g)
}

fn aligned(w: Win) -> Result<GroupView, String> {
    ensure!(until(|| group_with(w).is_some_and(|g| g.aligned())), "not aligned: {:?}", group_with(w));
    group_with(w).ok_or_else(|| "group lost".into())
}

/// One group per virtual desktop, switched with the native shortcut.
pub fn native_switch() -> Check {
    let desks = Desktops::enter()?;
    let s = trio()?;
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    let e = TestWindow::new("Epsilon", (340, 340, 640, 420), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    pause(500);
    order(&format!("space {} new {PREFIX} 1", d.win.0));
    ensure!(until(|| d.win.cloaked() && e.win.cloaked()), "the group did not change desktop");
    ensure!(until(|| groups().get(1).is_some_and(|g| !g.shown)), "its bar should disappear with it");
    ensure!(!s.a.win.cloaked() && one()?.shown, "the first group should stay");
    let there = find("1").ok_or("the new desktop has no name")?.id;
    arrived(&desks, d.win, there)?;
    // Other desktops may exist in between: move one by one.
    let hop = |key: u16, there: &dyn Fn() -> bool| {
        (0..8).any(|_| {
            keys(&[VK_LWIN, VK_CONTROL, key]);
            let t = Instant::now();
            while !there() && t.elapsed().as_millis() < 700 {
                pause(5);
            }
            there()
        })
    };
    ensure!(hop(VK_RIGHT, &|| !d.win.cloaked() && s.a.win.cloaked()), "switch to the new desktop");
    ensure!(until(|| groups().get(1).is_some_and(|g| g.shown) && !groups()[0].shown), "bars after the switch");
    pause(700);
    let g = groups().get(1).cloned().ok_or("group lost")?;
    ensure!(g.tabs.len() == 2 && g.aligned(), "group of the second desktop: {g:?}");
    bar_ok(&g)?;
    let (x, y) = g.tab_point(1);
    click(x, y);
    ensure!(until(|| win::foreground() == e.win), "tabs inactive on the second desktop");
    ensure!(hop(VK_LEFT, &|| d.win.cloaked() && !s.a.win.cloaked()), "back to the first desktop");
    pause(700);
    steady()?;
    drop(s.app);
    pause(900);
    // Since 0.3.0, a Space that was asked for belongs to the user: TabSpace gives the windows their place back, there.
    ensure!(d.win.rect() == Some(d.start), "Delta not returned: {:?}", d.win.rect());
    ensure!(desks.sp.desktop_of(d.win) == there, "Delta left the desktop chosen for it");
    desks.restore()?;
    ensure!(until(|| !d.win.cloaked()), "Delta lost with the desktop of the test");
    Ok(())
}

/// A group goes to a desktop that exists, and comes back, while the user stays where they are.
pub fn there_and_back() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("2")?;
    let s = trio()?;
    order(&format!("rename {} Work", s.a.win.0));
    let (x, y) = one()?.tab_point(1);
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "Beta not active");
    let before = steady()?;
    let t = Instant::now();
    order(&format!("space {} id {there:x}", s.a.win.0));
    let g = arrived(&desks, s.a.win, there)?;
    println!("    group moved in {} ms at most", t.elapsed().as_millis());
    let same =
        |g: &GroupView| (g.active, g.frame, g.name.clone()) == (before.active, before.frame, before.name.clone());
    ensure!(same(&g), "changed on the way: {g:?}");
    ensure!(desks.sp.current() == Some(desks.home()), "the user was taken to another desktop");
    ensure!(until(|| !win::foreground().cloaked()), "the keyboard stays with a window that is not here");
    ensure!(
        g.tabs.iter().all(|t| t.0.cloaked()) && !g.bar.is_some_and(|b| b.visible()),
        "something of the group stays on screen"
    );

    desks.go(there)?;
    ensure!(until(|| !s.b.win.cloaked()), "group invisible on its own desktop");
    ensure!(until(|| group_with(s.b.win).is_some_and(|g| g.shown)), "no bar on its own desktop");
    let g = aligned(s.b.win)?;
    ensure!(same(&g), "changed after the switch: {g:?}");
    bar_ok(&g)?;
    let (x, y) = g.tab_point(2);
    click(x, y);
    ensure!(until(|| win::foreground() == s.c.win), "tabs inactive on the other desktop");

    // Leaving while the user looks at it, with another window behind: that one takes the keyboard.
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    ensure!(desks.sp.desktop_of(d.win) == there, "Delta opened elsewhere");
    click(x, y);
    ensure!(until(|| win::foreground() == s.c.win), "Gamma not active");
    order(&format!("space {} id {:x}", s.a.win.0, desks.home()));
    arrived(&desks, s.a.win, desks.home())?;
    ensure!(until(|| win::foreground() == d.win), "the keyboard is not given to the window that stays");
    order(&format!("space {} id {there:x}", s.a.win.0));
    arrived(&desks, s.a.win, there)?;
    // Closed, Delta makes Windows choose another window here. Leaving at the same moment would bring us back.
    drop(d);
    ensure!(until(|| win::foreground() == s.c.win), "the group does not take over from a closed window");
    pause(200);

    // Called back from another desktop: it appears where the user is.
    desks.go(desks.home())?;
    pause(300);
    ensure!(desks.sp.current() == Some(desks.home()), "taken back to the other desktop");
    order(&format!("space {} id {:x}", s.a.win.0, desks.home()));
    let g = arrived(&desks, s.a.win, desks.home())?;
    ensure!(g.active == Some(s.c.win), "another tab came in front: {g:?}");
    steady()?;
    drop(s);
    desks.restore()
}

/// Windows moved by the Task View or by another program: the others keep their group, and nobody changes desktop.
pub fn taken_away() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("3")?;
    let s = trio()?;
    let start = s.c.start;
    ensure!(desks.sp.move_window(s.c.win, there), "Gamma not moved");
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "Gamma still in the group");
    let g = steady()?;
    ensure!(g.space == desks.home() && !g.tabs.iter().any(|t| t.0.cloaked()), "the group followed: {g:?}");
    ensure!(until(|| s.c.win.rect().is_some_and(|r| (r.w(), r.h()) == (start.w(), start.h()))), "Gamma kept the size");
    ensure!(desks.sp.current() == Some(desks.home()), "the user was taken to another desktop");

    // The active one this time: its group of two ends, and the other window stays.
    let front = win::foreground();
    let other = g.tabs.iter().map(|t| t.0).find(|&w| w != front).ok_or("no other window")?;
    ensure!(desks.sp.move_window(front, there), "active window not moved");
    ensure!(until(|| groups().is_empty()), "group of one window: {:?}", groups());
    ensure!(!other.cloaked() && desks.sp.desktop_of(other) == desks.home(), "the last window left too");
    ensure!(desks.sp.current() == Some(desks.home()), "the user was taken to another desktop");

    // All of them on the other desktop: the group forms again there, and comes back when that desktop is removed.
    for w in [s.a.win, s.b.win, s.c.win] {
        desks.sp.move_window(w, desks.home());
    }
    pause(500);
    order(&format!("group {} {} {}", s.a.win.0, s.b.win.0, s.c.win.0));
    steady()?;
    order(&format!("space {} id {there:x}", s.a.win.0));
    arrived(&desks, s.a.win, there)?;
    ensure!(desks.sp.remove(there, desks.home()), "desktop not removed");
    arrived(&desks, s.a.win, desks.home())?;
    let g = steady()?;
    ensure!(g.tabs.len() == 3, "tabs lost with the desktop: {g:?}");
    drop(s);
    desks.restore()
}

/// A window shown on all desktops cannot follow a group: it leaves it.
pub fn pinned() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("4")?;
    let s = trio()?;
    ensure!(desks.sp.pin(s.c.win, true), "Gamma not pinned");
    order(&format!("space {} id {there:x}", s.a.win.0));
    ensure!(until(|| groups().iter().any(|g| g.space == there && g.tabs.len() == 2)), "group: {:?}", groups());
    ensure!(!s.c.win.cloaked() && s.a.win.cloaked() && s.b.win.cloaked(), "wrong windows on screen");
    // Nothing but pinned windows: nothing to move, and nothing breaks.
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    desks.sp.pin(d.win, true);
    order(&format!("group {} {}", s.c.win.0, d.win.0));
    ensure!(until(|| group_with(d.win).is_some()), "pinned windows not grouped");
    order(&format!("space {} id {there:x}", d.win.0));
    pause(700);
    let g = group_with(d.win).ok_or("group of pinned windows lost")?;
    ensure!(g.shown && !g.moving && g.tabs.len() == 2, "group of pinned windows: {g:?}");
    drop((s, d));
    desks.restore()
}

/// The helper dies in the middle of a move, once, then twice. A frozen window and one that closes also travel.
pub fn move_fails() -> Check {
    let desks = Desktops::enter()?;
    for (times, moved) in [(1, true), (2, false)] {
        for n in 1..=2 {
            let _ = fs::remove_file(state_dir().join(format!("fault-{n}")));
        }
        // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
        unsafe { env::set_var("TABSPACE_FAULT", format!("half-move:{times}")) };
        let s = trio()?;
        // SAFETY: idem.
        unsafe { env::remove_var("TABSPACE_FAULT") };
        order(&format!("space {} new {PREFIX} 5", s.a.win.0));
        if moved {
            ensure!(until(|| find("5").is_some()), "desktop not created");
            let there = find("5").ok_or("desktop lost")?.id;
            arrived(&desks, s.a.win, there)?;
        } else {
            ensure!(until(|| find("5").is_none() && one().is_ok_and(|g| !g.moving)), "the move did not end");
            pause(400);
            let g = steady()?;
            ensure!(g.space == desks.home() && g.tabs.len() == 3, "after the failure: {g:?}");
            ensure!(!g.tabs.iter().any(|t| t.0.cloaked()), "a window was left on another desktop");
            let journal = fs::read_to_string(state_dir().join("journal.txt")).unwrap_or_default();
            ensure!(!journal.lines().any(|l| l.starts_with("d ")), "the journal still names the desktop");
        }
        drop(s);
        desks.restore()?;
    }
    let there = desks.add("6")?;
    let s = trio()?;
    // SAFETY: message understood by our test windows only.
    unsafe { PostMessageW(s.b.win.hwnd(), windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 7, 2500, 0) };
    order(&format!("space {} id {there:x}", s.a.win.0));
    arrived(&desks, s.a.win, there)?;
    ensure!(until(|| !s.b.win.hung()), "Beta still frozen");
    let Set { a, b, c, app } = s;
    order(&format!("space {} id {:x}", a.win.0, desks.home()));
    drop(c);
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2 && !g.moving && g.space == desks.home())), "{:?}", one());
    steady()?;
    drop((app, a, b));
    desks.restore()
}

/// TabSpace dies after a move, then in the middle of another.
pub fn crash() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("7")?;
    let mut s = trio()?;
    order(&format!("space {} id {there:x}", s.a.win.0));
    arrived(&desks, s.a.win, there)?;
    pause(300);
    s.app.0.kill().map_err(|e| e.to_string())?;
    let all = |s: &Set, desktop: u128| {
        let ok = |w: &TestWindow| w.win.rect() == Some(w.start) && desks.sp.desktop_of(w.win) == desktop;
        until(|| [&s.a, &s.b, &s.c].iter().all(|w| ok(w)))
    };
    ensure!(all(&s, there), "windows not returned to their places on the desktop where the user put them");
    drop(s);

    for tree in [false, true] {
        let _ = fs::remove_file(state_dir().join("fault-1"));
        // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
        unsafe { env::set_var("TABSPACE_FAULT", "slow-move:1") };
        let mut s = trio()?;
        // SAFETY: idem.
        unsafe { env::remove_var("TABSPACE_FAULT") };
        order(&format!("space {} new {PREFIX} 8", s.a.win.0));
        let gone = || [&s.a, &s.b, &s.c].iter().filter(|w| w.win.cloaked()).count();
        ensure!(until(|| gone() == 1), "{} window(s) moved, expected a stop after the first", gone());
        if tree {
            ensure!(kill_tree(s.app.0.id()), "TabSpace not killed");
        } else {
            s.app.0.kill().map_err(|e| e.to_string())?;
        }
        ensure!(all(&s, desks.home()), "crash in the middle of a move (tree: {tree}): windows not brought back");
        ensure!(until(|| find("8").is_none()), "the desktop of the unfinished move stays (tree: {tree})");
        // The helper must not finish the move of a TabSpace that is dead.
        pause(1800);
        ensure!(gone() == 0, "a window left after the recovery");
        drop(s);
    }
    desks.restore()
}

/// Vision of the product: four fingers change space, each keeps its group of tabs.
pub fn gesture() -> Check {
    let desks = Desktops::enter()?;
    let s = trio()?;
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    let e = TestWindow::new("Epsilon", (340, 340, 640, 420), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    pause(500);
    order(&format!("space {} new {PREFIX} 9", d.win.0));
    ensure!(until(|| d.win.cloaked()), "the group did not change desktop");
    let (mut there, mut back) = (0, 0);
    for _ in 0..3 {
        for (dir, goal, count) in [(-1, d.win, &mut there), (1, s.a.win, &mut back)] {
            for _ in 0..6 {
                swipe(4, dir)?;
                *count += 1;
                pause(650);
                if !goal.cloaked() {
                    break;
                }
            }
            ensure!(!goal.cloaked(), "four fingers without effect (direction {dir})");
            let shown: Vec<bool> = groups().iter().map(|g| g.shown).collect();
            ensure!(shown == [goal == s.a.win, goal == d.win], "bars shown: {shown:?}");
        }
    }
    ensure!(groups().iter().all(|g| g.aligned()), "tabs not aligned after the swipes");
    println!("    3 times forth ({there} swipes) and 3 back ({back}) over {:?} desktops", desks.sp.count());
    drop((s, d, e));
    desks.restore()
}

/// The virtual desktop helper crashes, then hangs: tabs do not suffer from it.
///
/// Replaces the real restart of Explorer, not to be run while a dock owns the `Shell_TrayWnd` window: Windows
/// does not start it again in that case.
pub fn helper_fails() -> Check {
    let desks = Desktops::enter()?;
    for fault in ["crash", "hang", "after-creation"] {
        // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
        unsafe { env::set_var("TABSPACE_FAULT", fault) };
        let s = trio()?;
        order(&format!("space {} new {PREFIX} 10", s.a.win.0));
        // The helper is not answering yet: tabs must not wait for it.
        let (x, y) = one()?.tab_point(2);
        click(x, y);
        let t = Instant::now();
        ensure!(until(|| win::foreground() == s.c.win), "{fault}: tabs wait for the helper");
        ensure!(t.elapsed().as_millis() < 500, "{fault}: tab shown after {} ms", t.elapsed().as_millis());
        pause(if fault == "hang" { 2900 } else { 500 });
        ensure!(until(|| dump().contains("spaces_ok=false")), "{fault}: failure not detected");
        let same = || Layout::read().as_ref() == Some(&desks.before);
        ensure!(until(same), "{fault}: orphan desktop, {:?}", Layout::read());
        let g = steady()?;
        let (x, y) = g.tab_point(1);
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "{fault}: tabs inactive");
        let Set { a, b, c, app } = s;
        drop(app);
        ensure!(until(|| [&a, &b, &c].iter().all(|g| g.win.rect() == Some(g.start))), "{fault}: windows not returned");
    }
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    Ok(())
}
