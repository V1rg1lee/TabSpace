//! Scenarios on virtual desktops.
//!
//! The desktops of the user are written down first and compared at the end. A test creates its own, and the program itself
//! refuses to rename or remove any other one (`recovery/isolation`). They go at the end of the test, or at the start of
//! the next run if this one is killed.

use super::demo::{app, shot};
use super::reliability::{kill_tree, write_settings};
use super::*;
use tabspace::model::settings::Settings;
use tabspace::spaces::{Desktop, Layout};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, VK_DOWN, VK_END, VK_ESCAPE, VK_F2, VK_MENU, VK_RETURN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, PostMessageW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, SendMessageW, WM_APP, WM_GETTEXT,
};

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
    pub fn before_count(&self) -> u32 {
        self.before.desktops().len() as u32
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

pub fn find(name: &str) -> Option<Desktop> {
    let full = format!("{PREFIX} {name}");
    Layout::read()?.desktops().iter().find(|d| d.name == full).cloned()
}

/// Desktops of the tests that exist now.
fn ours() -> Vec<u128> {
    let all = Layout::read();
    let made = isolation::test_desktops();
    all.iter().flat_map(Layout::desktops).map(|d| d.id).filter(|id| made.contains(id)).collect()
}

fn clean_up(sp: &Spaces, home: u128) {
    for id in ours() {
        sp.remove(id, home);
    }
    if let Some(l) = Layout::read() {
        isolation::forget_desktops(|id| l.position(id).is_none());
    }
}

/// Removes the desktops left by an interrupted run.
pub fn remove_leftovers() {
    let (left, all) = (ours(), Layout::read());
    let Some(home) = all.iter().flat_map(Layout::desktops).map(|d| d.id).find(|id| !left.contains(id)) else { return };
    if left.is_empty() {
        return;
    }
    let sp = Spaces::open();
    if sp.current().is_some_and(|c| left.contains(&c)) {
        sp.switch(home);
    }
    clean_up(&sp, home);
    println!("{} desktop(s) of an interrupted test removed", left.len());
}

pub fn group_with(w: Win) -> Option<GroupView> {
    groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == w))
}

/// Waits for the end of the move of the group of `w`, then checks that all its windows are on `to`.
pub fn arrived(d: &Desktops, w: Win, to: u128) -> Result<GroupView, String> {
    ensure!(until(|| group_with(w).is_some_and(|g| !g.moving && g.space == to)), "not arrived: {:?}", group_with(w));
    let g = group_with(w).ok_or("group lost")?;
    for t in &g.tabs {
        ensure!(d.sp.desktop_of(t.0) == to, "a window did not follow");
    }
    // Read each time: the user may go along with the group.
    let here = || Layout::read().is_some_and(|l| l.current() == to);
    ensure!(until(|| group_with(w).is_some_and(|g| g.shown == here())), "bar shown: {}, expected {}", !here(), here());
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
    let (x, y) = g.tab_point(1)?;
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
    let (x, y) = one()?.tab_point(1)?;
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
    let (x, y) = g.tab_point(2)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.c.win), "tabs inactive on the other desktop");

    // Leaving while the user looks at it, with another window behind: that one takes the keyboard.
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    ensure!(desks.sp.desktop_of(d.win) == there, "Delta opened elsewhere");
    click(x, y);
    ensure!(until(|| win::foreground() == s.c.win), "Gamma not active");
    order(&format!("space {} id {:x}", s.a.win.0, desks.home()));
    arrived(&desks, s.a.win, desks.home())?;
    ensure!(until(|| win::foreground() == d.win), "the keyboard is not given to the window that stays: {}", front());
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
    unsafe { PostMessageW(s.b.win.hwnd(), WM_APP + 7, 2500, 0) };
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

/// TabSpace dies after a move, then in the middle of another, and quits at the start of a third one.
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

    // Killed, killed with the processes it started, then asked to quit.
    for end in ["kill", "kill the tree", "quit"] {
        let _ = fs::remove_file(state_dir().join("fault-1"));
        // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
        unsafe { env::set_var("TABSPACE_FAULT", "slow-move:1") };
        let mut s = trio()?;
        // SAFETY: idem.
        unsafe { env::remove_var("TABSPACE_FAULT") };
        order(&format!("space {} new {PREFIX} 8", s.a.win.0));
        let gone = || [&s.a, &s.b, &s.c].iter().filter(|w| w.win.cloaked()).count();
        ensure!(until(|| gone() == 1), "{} window(s) moved, expected a stop after the first", gone());
        match end {
            "kill" => s.app.0.kill().map_err(|e| e.to_string())?,
            "quit" => drop(order("quit")),
            _ => ensure!(kill_tree(s.app.0.id()), "TabSpace not killed"),
        }
        ensure!(all(&s, desks.home()), "{end} in the middle of a move: windows not brought back");
        ensure!(until(|| find("8").is_none()), "{end}: the desktop of the unfinished move stays");
        // The helper must not finish the move of a TabSpace that is dead.
        pause(1800);
        ensure!(gone() == 0, "a window left after the recovery");
        drop(s);
    }
    // Asked to quit right after the request, while the desktop is being created: it would stay without an owner.
    for wait in [0, 15, 30, 60] {
        let s = trio()?;
        order(&format!("space {} new {PREFIX} 9", s.a.win.0));
        pause(wait);
        order("quit");
        ensure!(all(&s, desks.home()), "quit after {wait} ms: windows not brought back");
        pause(300);
        ensure!(until(|| find("9").is_none()), "quit after {wait} ms: the new desktop stays");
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
        let (x, y) = one()?.tab_point(2)?;
        click(x, y);
        let t = Instant::now();
        ensure!(until(|| win::foreground() == s.c.win), "{fault}: tabs wait for the helper");
        ensure!(t.elapsed().as_millis() < 500, "{fault}: tab shown after {} ms", t.elapsed().as_millis());
        pause(if fault == "hang" { 2900 } else { 500 });
        ensure!(until(|| dump().contains("spaces_ok=false")), "{fault}: failure not detected");
        let same = || Layout::read().as_ref() == Some(&desks.before);
        ensure!(until(same), "{fault}: orphan desktop, {:?}", Layout::read());
        let g = steady()?;
        let (x, y) = g.tab_point(1)?;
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

/// A desktop that no test created is neither renamed nor removed, by the bench or by the TabSpace of a test.
///
/// Played on a desktop of the test struck off the list: the ones of the user are never put at risk.
pub fn desktops_protected() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("18")?;
    let name = || Layout::read().and_then(|l| l.label(there));
    let known = name();
    isolation::forget_desktops(|id| id == there);
    let refused = !desks.sp.rename(there, &format!("{PREFIX} wrong")) && !desks.sp.remove(there, desks.home());
    let helper = |args: &[&str]| {
        Command::new(exe("tabspace.exe")).arg("--desktops").args(args).status().is_ok_and(|s| s.success())
    };
    let id = format!("{there:x}");
    let by_helper = !helper(&["rename", &id, &format!("{PREFIX} wrong")]) && !helper(&["remove", "0", &id]);
    pause(300);
    let kept = name() == known;
    ensure!(isolation::adopt_desktop(there), "test desktop not written down again");
    ensure!(refused && by_helper && kept, "bench refused: {refused}, helper refused: {by_helper}, kept: {kept}");
    desks.restore()
}

/// Shortcuts of the tests, different from the default ones: the TabSpace in daily use may hold those.
pub const KEYS: &str =
    "next-tab = Ctrl+Alt+F7\nprevious-tab = Ctrl+Alt+F8\nspaces = Ctrl+Alt+F9\nmission-control = Ctrl+Alt+F10\n";
const F7: u16 = 0x76;
const F8: u16 = 0x77;
const F9: u16 = 0x78;
pub const F10: u16 = 0x79;

pub fn chord(key: u16) {
    keys(&[VK_CONTROL, VK_MENU, key]);
}

/// Starts TabSpace with these settings and groups the windows.
pub fn started_with(text: &str, wins: &[&TestWindow]) -> Result<Instance, String> {
    let _ = fs::remove_file(state_dir().join("groups.txt"));
    write_settings(|s| *s = Settings::parse(text));
    let app = Instance::again();
    if wins.is_empty() {
        return Ok(app);
    }
    let ids: Vec<String> = wins.iter().map(|w| w.win.0.to_string()).collect();
    order(&format!("group {}", ids.join(" ")));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == wins.len() && g.aligned())), "not grouped: {:?}", groups());
    Ok(app)
}

/// Text of the open name field, empty without one.
pub fn field_text() -> String {
    let mut text = [0u16; 64];
    let mut n = 0;
    // SAFETY: zero-terminated classes; Windows copies WM_GETTEXT between processes, within the length given.
    unsafe {
        let frame = FindWindowW(win::wide("TabSpaceRename").as_ptr(), std::ptr::null());
        let edit = FindWindowExW(frame, std::ptr::null_mut(), win::wide("EDIT").as_ptr(), std::ptr::null());
        if !frame.is_null() && !edit.is_null() {
            let to = text.as_mut_ptr() as isize;
            SendMessageTimeoutW(edit, WM_GETTEXT, text.len(), to, SMTO_ABORTIFHUNG, 1000, &mut n);
        }
    }
    String::from_utf16_lossy(&text[..n.min(text.len())])
}

fn navigator_window() -> Win {
    // SAFETY: search by zero-terminated class name.
    Win::from_hwnd(unsafe { FindWindowW(win::wide("TabSpaceNavigator").as_ptr(), std::ptr::null()) })
}

fn opened() -> Result<Rect, String> {
    chord(F9);
    ensure!(until(|| navigator_window().visible() && win::foreground() == navigator_window()), "navigator not open");
    pause(120);
    navigator_window().rect().ok_or_else(|| "navigator gone".into())
}

/// The Spaces on screen: by the keyboard, by the mouse, a new name, a new Space.
pub fn navigator() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("11")?;
    let at = Layout::read().and_then(|l| l.position(there)).ok_or("test desktop missing")?;
    let home_at = Layout::read().and_then(|l| l.position(desks.home())).ok_or("desktop missing")?;
    ensure!(at < 9, "too many desktops for this test");
    let [a, b] = [("Alpha", 150), ("Beta", 420)].map(|(n, x)| TestWindow::new(n, (x, 240, 640, 420), &[]));
    let app = started_with(KEYS, &[&a, &b])?;
    let [d, e] = [("Delta", 300), ("Epsilon", 340)].map(|(n, x)| TestWindow::new(n, (x, 300, 640, 420), &[]));
    order(&format!("group {} {}", d.win.0, e.win.0));
    pause(400);
    order(&format!("space {} id {there:x}", d.win.0));
    let front = arrived(&desks, d.win, there)?.active.ok_or("no active tab")?;
    let (x, y) = group_with(a.win).ok_or("group lost")?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");

    opened()?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| !navigator_window().exists()), "Escape does not close");
    ensure!(until(|| win::foreground() == a.win), "the keyboard does not come back after Escape");
    opened()?;
    chord(F9);
    ensure!(until(|| !navigator_window().exists()), "the shortcut does not close");

    // A digit, a click, then the arrows: each time the group of that Space gets the keyboard.
    opened()?;
    keys(&[0x31 + at as u16]);
    let on = |id: u128, w: Win| until(|| Layout::read().is_some_and(|l| l.current() == id) && win::foreground() == w);
    ensure!(on(there, front), "digit: keyboard on another window than the tab in use there");
    ensure!(!navigator_window().exists(), "the navigator stays open");
    ensure!(until(|| group_with(d.win).is_some_and(|g| g.shown)), "no bar after the switch");
    let r = opened()?;
    let s = |v| scale(v, Monitor::at_rect(r).dpi);
    click(r.l + s(150), r.t + s(60) + s(52) * home_at as i32 + s(26));
    ensure!(on(desks.home(), a.win), "click: not back to the first Space");
    opened()?;
    for _ in home_at..at {
        keys(&[VK_DOWN]);
    }
    keys(&[VK_RETURN]);
    ensure!(on(there, front), "arrows and Enter: wrong Space");

    // F2 opens the field on the current name, whose start marks our desktops: only a letter is added.
    opened()?;
    keys(&[VK_F2]);
    pause(250);
    // Nothing is typed unless the field holds the name of a desktop of the test.
    let field = field_text();
    if !field.starts_with(PREFIX) {
        keys(&[VK_ESCAPE]);
        return Err(format!("F2 edits another name: {field:?}"));
    }
    keys(&[VK_END]);
    keys(&[b'B'.into()]);
    pause(60);
    keys(&[VK_RETURN]);
    let named = |id: u128| Layout::read().and_then(|l| l.label(id)).unwrap_or_default();
    ensure!(until(|| named(there).eq_ignore_ascii_case(&format!("{PREFIX} 11b"))), "name: {}", named(there));

    // The last row makes a Space. It has no name yet.
    let known: Vec<u128> = Layout::read().iter().flat_map(Layout::desktops).map(|d| d.id).collect();
    let r = opened()?;
    click(r.l + s(150), r.b - s(12) - s(22));
    let fresh = || Layout::read()?.desktops().iter().find(|d| !known.contains(&d.id)).map(|d| d.id);
    ensure!(until(|| fresh().is_some()), "no new Space");
    let new = fresh().ok_or("new Space lost")?;
    // Windows shows it in the registry before TabSpace has written down that it made it, which the bench requires.
    ensure!(until(|| isolation::test_desktops().contains(&new)), "a new Space that this test did not make");
    ensure!(desks.sp.rename(new, &format!("{PREFIX} 12")), "new Space not named");
    ensure!(until(|| Layout::read().is_some_and(|l| l.current() == new)), "the new Space is not on screen");
    // The registry changes before the application receives the desktop event.
    ensure!(
        until(|| {
            let bars = groups();
            bars.len() == 2
                && bars.iter().all(|g| !g.shown)
                && bars.iter().any(|g| g.space == desks.home())
                && bars.iter().any(|g| g.space == there)
                && Layout::read().is_some_and(|l| l.current() == new)
        }),
        "a bar followed to the empty Space"
    );

    // Go along with a group, only if the settings say so.
    desks.go(there)?;
    order("set follow-moved-group yes");
    order(&format!("space {} id {:x}", d.win.0, desks.home()));
    arrived(&desks, d.win, desks.home())?;
    ensure!(on(desks.home(), front), "the user did not go with the group");
    drop((app, a, b, d, e));
    desks.restore()
}

/// Shortcuts chosen in the settings: only the group in use on this desktop moves, and it stops at the last tab.
pub fn shortcuts() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("13")?;
    let [a, b, c] =
        [("Alpha", 150), ("Beta", 420), ("Gamma", 90)].map(|(n, x)| TestWindow::new(n, (x, 240, 640, 420), &[]));
    let app = started_with(&format!("{KEYS}wrap = no\n"), &[&a, &b, &c])?;
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");
    for (i, (key, goal)) in [(F7, &b), (F7, &c), (F7, &c), (F8, &b), (F8, &a), (F8, &a)].into_iter().enumerate() {
        chord(key);
        ensure!(
            until(|| win::foreground() == goal.win),
            "step {i}: {:?} in front instead of {:?}, {:?}",
            win::foreground(),
            goal.win,
            one()
        );
        pause(120);
        ensure!(win::foreground() == goal.win, "went further than the end");
    }
    order("set wrap yes");
    chord(F8);
    ensure!(until(|| win::foreground() == c.win), "does not wrap");
    steady()?;

    // Another window in front, then a group that is elsewhere: nothing moves.
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    let r = d.win.rect().ok_or("Delta gone")?;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    ensure!(until(|| win::foreground() == d.win), "Delta not active");
    chord(F7);
    pause(250);
    ensure!(one()?.active == Some(c.win) && win::foreground() == d.win, "a group that is not in use changed");
    order(&format!("space {} id {there:x}", a.win.0));
    arrived(&desks, a.win, there)?;
    chord(F7);
    pause(250);
    ensure!(one()?.active == Some(c.win), "a group of another desktop changed");
    ensure!(desks.sp.current() == Some(desks.home()), "the shortcut changed desktop");
    drop((app, a, b, c, d));
    desks.restore()
}

/// Spaces, groups and tabs after a restart of TabSpace, then after windows opened again on the first desktop.
pub fn saved() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("14")?;
    let s = trio()?;
    order(&format!("rename {} Work", s.a.win.0));
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "Beta not active");
    order(&format!("space {} id {there:x}", s.a.win.0));
    let before = arrived(&desks, s.a.win, there)?;
    let Set { a, b, c, app } = s;
    drop(app);
    let same = |g: &GroupView| {
        let tabs = |g: &GroupView| g.tabs.iter().map(|t| t.0).collect::<Vec<_>>();
        (g.active, &g.name, g.frame, tabs(g)) == (before.active, &before.name, before.frame, tabs(&before))
    };
    let back = |space: u128| until(|| one().is_ok_and(|g| g.space == space && !g.moving && g.aligned() && same(&g)));

    let app = Instance::again();
    ensure!(back(there), "not found again on its Space: {:?}", groups());
    ensure!(desks.sp.current() == Some(desks.home()), "the restart changed desktop");
    ensure!(!one()?.shown && [&a, &b, &c].iter().all(|w| w.win.cloaked()), "a window or a bar shown here");
    drop(app);

    // As after a restart of the computer: Windows opens everything on the current desktop.
    for (text, space) in [("", desks.home()), ("restore-spaces = yes\n", there)] {
        let kept = fs::read_to_string(state_dir().join("groups.txt")).map_err(|e| e.to_string())?;
        for w in [&a, &b, &c] {
            ensure!(until(|| desks.sp.move_window(w.win, desks.home())), "Windows refuses to move a window");
        }
        ensure!(until(|| [&a, &b, &c].iter().all(|w| !w.win.cloaked())), "windows not brought back");
        write_settings(|s| *s = Settings::parse(text));
        let app = Instance::again();
        ensure!(back(space), "settings {text:?}: {:?}", groups());
        ensure!(desks.sp.current() == Some(desks.home()), "the restart changed desktop");
        drop(app);
        fs::write(state_dir().join("groups.txt"), kept).map_err(|e| e.to_string())?;
    }

    // The desktop is gone: the group stays with the user, and no desktop is made again.
    ensure!(desks.sp.remove(there, desks.home()), "desktop not removed");
    ensure!(until(|| [&a, &b, &c].iter().all(|w| !w.win.cloaked())), "windows not brought back");
    let app = Instance::again();
    ensure!(back(desks.home()), "after the removal of its Space: {:?}", groups());
    ensure!(Layout::read().as_ref() == Some(&desks.before), "a desktop was made again");
    drop((app, a, b, c));
    desks.restore()
}

/// Without the internal interfaces, Windows itself goes to the desktop of a window that becomes active.
pub fn go_without_helper() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("15")?;
    desks.go(there)?;
    let at = Layout::read().and_then(|l| l.position(there)).ok_or("test desktop missing")?;
    let [a, b] = [("Alpha", 150), ("Beta", 420)].map(|(n, x)| TestWindow::new(n, (x, 240, 640, 420), &[]));
    // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
    unsafe { env::set_var("TABSPACE_FAULT", "crash") };
    let app = started_with(KEYS, &[&a, &b]);
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    let app = app?;
    ensure!(until(|| one().is_ok_and(|g| g.space == there)), "Space of the group unknown: {:?}", groups());
    desks.go(desks.home())?;
    ensure!(until(|| one().is_ok_and(|g| !g.shown)), "the bar follows");
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    let r = d.win.rect().ok_or("Delta gone")?;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    ensure!(until(|| win::foreground() == d.win), "Delta not active");
    // By the keyboard, as the user does: Windows lets only the program in use put a window in front.
    opened()?;
    keys(&[0x31 + at as u16]);
    ensure!(until(|| Layout::read().is_some_and(|l| l.current() == there)), "not gone there");
    ensure!(until(|| one().is_ok_and(|g| g.shown)), "no bar there");
    steady()?;
    desks.go(desks.home())?;
    drop((app, a, b, d));
    desks.restore()
}

/// A window of the bench takes the whole screen, as a video or a game does, or gives it back.
///
/// It does it by itself. Moved from here, by another program, Windows sometimes answered that it was done and left the
/// window where it was (once in about forty times), which no real application goes through.
pub fn set_fullscreen(w: &TestWindow, on: bool) {
    // SAFETY: message of our own test program, without pointer.
    let done = unsafe { SendMessageW(w.win.hwnd(), WM_APP + 10, usize::from(on), 0) };
    assert_eq!(done, 1, "the test window did not answer");
}

/// A group whose active window is in full screen goes to its own Space and comes back, still in full screen.
pub fn fullscreen() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("16")?;
    let s = trio()?;
    order("set follow-moved-group yes");
    let whole = Monitor::at_rect(s.a.start).full;
    set_fullscreen(&s.a, true);
    let covers = || s.a.win.rect() == Some(whole);
    let settled = until(|| covers() && one().is_ok_and(|g| !g.bar.is_some_and(Win::visible)));
    ensure!(settled, "not in full screen: {:?} instead of {whole:?}, {:?}", s.a.win.rect(), one());
    for to in [there, desks.home()] {
        let t = Instant::now();
        order(&format!("space {} id {to:x}", s.a.win.0));
        ensure!(until(|| Layout::read().is_some_and(|l| l.current() == to) && !s.a.win.cloaked()), "not gone along");
        println!("    in full screen on the other desktop after {} ms", t.elapsed().as_millis());
        ensure!(until(|| one().is_ok_and(|g| !g.moving && g.space == to)), "move not finished: {:?}", one());
        pause(400);
        ensure!(covers(), "full screen lost: {:?} instead of {whole:?}", s.a.win.rect());
        ensure!(win::foreground() == s.a.win, "the keyboard is elsewhere");
        ensure!(!one()?.bar.is_some_and(Win::visible), "bar over the full screen");
        ensure!([&s.b, &s.c].iter().all(|w| desks.sp.desktop_of(w.win) == to), "a tab stayed behind");
    }
    set_fullscreen(&s.a, false);
    ensure!(until(|| one().is_ok_and(|g| g.shown && g.aligned())), "group not back after the full screen: {:?}", one());
    steady()?;
    drop(s);
    desks.restore()
}

/// Pictures of the navigator and of the menu, on desktops of the test.
pub fn pictures() -> Check {
    let desks = Desktops::enter()?;
    let (work, web) = (desks.add("Development")?, desks.add("Research")?);
    for theme in ["dark", "light"] {
        let _back = TestWindow::new("Background", (-20, -60, 1960, 1200), &["plain"]);
        let wins = [
            app("Quarterly report", (150, 220, 800, 520), "icon=14"),
            app("Pictures", (170, 240, 800, 520), "icon=108"),
            app("Settings", (210, 280, 800, 520), "icon=109"),
            app("Notes", (1080, 330, 720, 460), "icon=97"),
            app("Archive", (1100, 350, 720, 460), "icon=165"),
            app("Music", (300, 350, 720, 460), "icon=103"),
            app("Drawings", (320, 350, 720, 460), "icon=70"),
        ];
        let _p = started_with(&format!("{KEYS}theme = {theme}\n"), &[&wins[0], &wins[1], &wins[2]])?;
        order(&format!("rename {} Planning", wins[0].win.0));
        for (pair, name, to) in [(&wins[3..5], "Editor", work), (&wins[5..7], "Reading", web)] {
            order(&format!("group {} {}", pair[0].win.0, pair[1].win.0));
            pause(300);
            order(&format!("rename {} {name}", pair[0].win.0));
            order(&format!("space {} id {to:x}", pair[0].win.0));
            arrived(&desks, pair[0].win, to)?;
        }
        let g = group_with(wins[0].win).ok_or("group lost")?;
        let (x, y) = g.tab_point(0)?;
        click(x, y);
        pause(400);
        let r = opened()?;
        keys(&[VK_DOWN]);
        pause(150);
        shot(&format!("navigator-{theme}"), Rect::new(r.l - 24, r.t - 24, r.r + 24, r.b + 24))?;
        keys(&[VK_ESCAPE]);
        pause(200);
        move_to(x, y);
        button(MOUSEEVENTF_RIGHTDOWN);
        button(MOUSEEVENTF_RIGHTUP);
        pause(400);
        // Sixth line: "Move the group to Space".
        for _ in 0..6 {
            keys(&[VK_DOWN]);
        }
        keys(&[VK_RIGHT]);
        pause(500);
        shot(&format!("menu-{theme}"), Rect::new(100, 180, 1000, 620))?;
        keys(&[VK_ESCAPE]);
        keys(&[VK_ESCAPE]);
        pause(200);
    }
    desks.restore()
}

/// Real applications opened on purpose (`BENCH_WINDOWS`, their numbers), as a group: to a Space and back, three times,
/// alternately followed and left alone.
pub fn applications() -> Check {
    let desks = Desktops::enter()?;
    let wins: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split([' ', ','])
        .filter_map(|w| w.parse().ok())
        .map(Win)
        .filter(|w| w.exists())
        .collect();
    ensure!(wins.len() > 1, "BENCH_WINDOWS: numbers of at least two windows");
    let there = desks.add("17")?;
    let app = Instance::start();
    let ids: Vec<String> = wins.iter().map(|w| w.0.to_string()).collect();
    order(&format!("group {}", ids.join(" ")));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == wins.len())), "not grouped: {:?}", groups());
    pause(800);
    let first = one()?.active.ok_or("no active tab")?;
    let before = one()?;
    for round in 0..3 {
        let follow = round % 2 == 1;
        order(&format!("set follow-moved-group {}", if follow { "yes" } else { "no" }));
        for to in [there, desks.home()] {
            let t = Instant::now();
            order(&format!("space {} id {to:x}", first.0));
            let g = arrived(&desks, first, to)?;
            println!("    round {round}: {} windows moved in {} ms at most", g.tabs.len(), t.elapsed().as_millis());
            desks.go(to)?;
            ensure!(until(|| wins.iter().all(|w| !w.cloaked())), "a window stays hidden on its own desktop");
            pause(500);
            let g = one()?;
            ensure!(g.active == before.active && g.tabs.len() == wins.len(), "round {round}: {g:?}");
            ensure!(until(|| one().is_ok_and(|g| g.aligned() && g.shown)), "round {round}: not aligned, {:?}", one());
        }
    }
    drop(app);
    ensure!(wins.iter().all(|w| w.exists() && w.visible() && !w.cloaked()), "a window is lost");
    desks.restore()
}
