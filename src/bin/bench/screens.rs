//! Spaces of each screen, made by TabSpace: what the screens show, the keyboard, the moves, the failures and the way back.
//!
//! Only windows of the bench, in a TabSpace of the bench. A screen that goes away is simulated: none is unplugged.

use super::commanding::{asks, cli};
use super::movement::composition::Glance;
use super::reliability::write_settings;
use super::thumbnails::{COLOR, FREEZE, tell};
use super::*;
use tabspace::model::geom::Rect;
use tabspace::model::input::Binding;
use tabspace::model::settings::{Settings, ThemeChoice};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, WM_CHAR, WM_DISPLAYCHANGE};

/// A Space as the TabSpace under test describes it.
#[derive(Debug, Clone, Default)]
pub struct Room {
    id: u32,
    screen: Rect,
    shown: bool,
    home: bool,
    /// Made for a full screen.
    full: bool,
    /// Number of the window or of the group.
    members: Vec<isize>,
}

fn rooms() -> Vec<Room> {
    let mut out: Vec<Room> = Vec::new();
    let (mut screen, mut shown) = (Rect::default(), 0);
    for l in dump().lines() {
        let get = |k: &str| l.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or("").to_owned();
        let word = |n: usize| l.split(' ').nth(n).unwrap_or("").to_owned();
        if l.starts_with("screen ") {
            (screen, shown) = (rect(&word(1)), get("shown=").parse().unwrap_or(0));
        } else if l.starts_with("screen-space ") {
            let id = word(1).parse().unwrap_or(0);
            let (home, full) = (get("home=") == "true", get("full=") == "true");
            out.push(Room { id, screen, shown: id == shown, home, full, members: Vec::new() });
        } else if let (true, Some(r)) = (l.starts_with("screen-member "), out.last_mut()) {
            r.members.push(word(2).parse().unwrap_or(0));
        }
    }
    out
}

fn room(id: u32) -> Result<Room, String> {
    rooms().into_iter().find(|r| r.id == id).ok_or_else(|| format!("no Space {id}"))
}

/// Spaces of this screen, in order.
fn on_screen(m: &Monitor) -> Vec<Room> {
    rooms().into_iter().filter(|r| r.screen == m.full).collect()
}

fn go(id: u32) -> Check {
    asks(&["screen-spaces", "switch", &format!("id:{id}")])
}

pub fn send(w: Win, to: u32) {
    order(&format!("to-screen-space {} {to}", w.0));
}

/// Adds a Space to this screen, and goes back to the first one.
pub fn second_space(m: &Monitor) -> Result<(u32, u32), String> {
    let work = m.work;
    move_to((work.l + work.r) / 2, work.b - 30);
    let first = on_screen(m).first().ok_or("the screen has no Space")?.id;
    asks(&["screen-spaces", "create"])?;
    let all = on_screen(m);
    ensure!(all.len() == 2 && all[1].shown, "no new Space: {all:?}");
    go(first)?;
    Ok((first, all[1].id))
}

fn two_screens() -> Result<[Monitor; 2], String> {
    // The main one first, as TabSpace names them.
    let all: Vec<Monitor> = tabspace::platform::screens::known().iter().map(|k| k.monitor).collect();
    match all[..] {
        [a, b, ..] => Ok([a, b]),
        _ => skipped("a second screen is needed"),
    }
}

pub fn start(change: impl FnOnce(&mut Settings)) -> Instance {
    for f in ["groups.txt", "commands.txt", "rules.txt", "screen-spaces.txt", "only-screens"] {
        let _ = fs::remove_file(state_dir().join(f));
    }
    write_settings(|s| {
        s.screens.on = true;
        s.screens.every_window = true;
        change(s);
    });
    Instance::again()
}

fn colour(i: usize) -> u32 {
    0x20_30c0 + (i as u32) * 0x16_0d00
}

/// Is the window visible at the middle of this place?
fn seen_at(r: Rect, c: u32) -> bool {
    let (x, y) = ((r.l + r.r) / 2, (r.t + r.b) / 2);
    Glance::open(Rect::new(x, y, x + 1, y + 1)).is_ok_and(|mut g| {
        let p = g.row()[0] & 0xff_ffff;
        p == (c & 0xff) << 16 | c & 0xff00 | c >> 16
    })
}

pub fn out(w: Win) -> bool {
    w.rect().is_some_and(|r| !Monitor::shows(r))
}

fn at(w: Win, r: Rect) -> bool {
    w.rect() == Some(r)
}

/// A window of this colour at a place of a screen.
fn window(name: &str, m: &Monitor, dx: i32, dy: i32, i: usize) -> TestWindow {
    let w = TestWindow::new(name, (m.work.l + dx, m.work.t + dy, 420, 340), &[]);
    tell(&w, COLOR, colour(i));
    w
}

/// Each screen changes alone, the keyboard goes where the user is, and choosing a window goes to its Space.
pub fn switch() -> Check {
    let [m, n] = two_screens()?;
    let w: Vec<TestWindow> = vec![
        window("Room 0", &m, 60, 120, 0),
        window("Room 1", &m, 560, 120, 1),
        window("Room 2", &m, 60, 520, 2),
        window("Room 3", &n, 60, 120, 3),
        window("Room 4", &n, 60, 520, 4),
    ];
    let app = start(|_| {});
    let (a, b) = second_space(&m)?;
    let (c, d) = second_space(&n)?;
    let home: Vec<Rect> = w.iter().map(|w| w.win.rect().unwrap_or_default()).collect();
    let sees = |i: usize| seen_at(home[i], colour(i));
    let on = |list: &[usize]| until(|| (0..5).all(|i| sees(i) == list.contains(&i)));
    send(w[2].win, b);
    send(w[4].win, d);
    ensure!(on(&[0, 1, 3]), "sent to other Spaces, still visible: {:?}", rooms());
    ensure!(out(w[2].win) && out(w[4].win) && w[2].win.visible() && !w[2].win.minimized(), "not put outside");

    click(home[3].l + 150, home[3].t + 200);
    ensure!(until(|| win::foreground() == w[3].win), "no keyboard on the second screen");
    go(b)?;
    ensure!(on(&[2, 3]), "the first screen did not change alone");
    ensure!(win::foreground() == w[3].win, "the other screen lost the keyboard");
    go(d)?;
    ensure!(on(&[2, 4]), "the second screen did not change alone");
    ensure!(until(|| win::foreground() == w[4].win), "the keyboard did not go to the Space shown: {}", front());
    go(c)?;
    ensure!(until(|| win::foreground() == w[3].win), "the last used window has no keyboard: {}", front());
    go(a)?;
    ensure!(on(&[0, 1, 3]), "not back");
    ensure!((0..4).filter(|&i| i != 2).all(|i| at(w[i].win, home[i])), "a window drifted");
    println!("    each screen alone, keyboard kept and given back");

    // Next and previous, on the screen of the pointer.
    move_to(m.work.l + 30, m.work.b - 30);
    asks(&["screen-spaces", "next"])?;
    ensure!(on(&[2, 3]), "next: {:?}", rooms());
    asks(&["screen-spaces", "previous"])?;
    ensure!(on(&[0, 1, 3]), "previous: {:?}", rooms());

    // A window of a hidden Space is chosen, as Alt+Tab or the taskbar would do.
    win::claim_front();
    w[4].win.activate();
    ensure!(on(&[0, 1, 4]), "choosing a window did not go to its Space");
    ensure!(until(|| win::foreground() == w[4].win), "chosen, without the keyboard: {}", front());
    pause(700);
    ensure!(room(a)?.shown && room(d)?.shown, "the Spaces changed again alone: {:?}", rooms());
    println!("    choosing a window goes to its Space, once");

    // The window in front closes: Windows chooses another one, and no Space changes.
    go(c)?;
    let gone = window("Room 5", &m, 560, 520, 5);
    ensure!(
        until(|| win::foreground() == gone.win) || {
            click(m.work.l + 700, m.work.t + 700);
            true
        },
        ""
    );
    ensure!(until(|| win::foreground() == gone.win), "the new window has no keyboard");
    ensure!(until(|| room(a).is_ok_and(|r| r.members.contains(&gone.win.0))), "new window left out");
    gone.win.request_close();
    ensure!(until(|| !gone.win.exists()), "it does not close");
    pause(500);
    ensure!(room(a)?.shown && room(c)?.shown, "closing a window changed the Space: {:?}", rooms());
    go(a)?;
    ensure!(!room(a)?.members.contains(&gone.win.0), "a closed window is still there");
    println!("    a closed window changes no Space");

    // Minimized: it stays so, and comes back at its place.
    w[0].win.minimize();
    ensure!(until(|| w[0].win.minimized()), "not minimized");
    go(b)?;
    go(a)?;
    pause(300);
    ensure!(w[0].win.minimized(), "a minimized window was opened");
    w[0].win.unminimize();
    ensure!(until(|| at(w[0].win, home[0])), "minimized, then elsewhere");
    // Opened from the taskbar while its Space is away: its screen goes there.
    w[0].win.minimize();
    ensure!(until(|| w[0].win.minimized()), "not minimized");
    go(b)?;
    w[0].win.unminimize();
    win::claim_front();
    w[0].win.activate();
    ensure!(
        until(|| room(a).is_ok_and(|r| r.shown) && at(w[0].win, home[0])),
        "opened out of its Space: {:?}",
        rooms()
    );
    // A dialog leaves and comes back with its window.
    // SAFETY: message understood by our own test window.
    unsafe { PostMessageW(w[0].win.hwnd(), WM_CHAR, usize::from(b'!'), 0) };
    let title = win::wide("Dialog");
    let dialog = || {
        // SAFETY: zero-terminated name.
        let d = Win::from_hwnd(unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) });
        (d.exists() && d.owner() == Some(w[0].win)).then_some(d)
    };
    ensure!(until(|| dialog().is_some_and(Win::visible)), "no dialog");
    let d0 = dialog().ok_or("no dialog")?;
    let there = d0.rect().unwrap_or_default();
    go(b)?;
    ensure!(until(|| out(d0) && out(w[0].win)), "the dialog stayed without its window");
    go(a)?;
    ensure!(until(|| at(d0, there)), "the dialog did not come back");
    d0.request_close();
    ensure!(until(|| !d0.exists()), "the dialog does not close");
    println!("    minimized window and dialog follow");

    // Turned off: everything is back, and TabSpace remembers.
    go(b)?;
    asks(&["screen-spaces", "disable"])?;
    ensure!(
        until(|| (0..5).all(|i| at(w[i].win, home[i]))),
        "turned off, a window is missing: {:?}, {home:?}",
        w.iter().map(|w| w.win.rect()).collect::<Vec<_>>()
    );
    asks(&["screen-spaces", "enable"])?;
    ensure!(until(|| out(w[0].win) && at(w[2].win, home[2])), "turned on again, forgotten: {:?}", rooms());
    drop(app);
    ensure!(until(|| (0..5).all(|i| at(w[i].win, home[i]))), "quit, a window is missing");
    let app = Instance::again();
    ensure!(until(|| out(w[0].win) && at(w[2].win, home[2])), "started again, forgotten: {:?}", rooms());
    drop(app);
    ensure!(until(|| (0..5).all(|i| at(w[i].win, home[i]))), "quit again, a window is missing");
    println!("    off, on, quit and started again: every window at its place");
    Ok(())
}

/// Groups, one of them in split view, leave and come back whole, go to the other screen and change while they are away.
pub fn groups_move() -> Check {
    let [m, n] = two_screens()?;
    let w: Vec<TestWindow> = (0..5).map(|i| window(&format!("Room {i}"), &m, 80 + 40 * i, 120, i as usize)).collect();
    let app = start(|s| s.screens.every_window = false);
    order(&format!("group {} {} {}", w[0].win.0, w[1].win.0, w[2].win.0));
    order(&format!("group {} {}", w[3].win.0, w[4].win.0));
    let of = |w: Win| groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == w));
    ensure!(until(|| groups().len() == 2 && groups().iter().all(GroupView::aligned)), "no groups");
    order(&format!("select {}", w[0].win.0));
    pause(300);
    order(&format!("pane show {} row", w[1].win.0));
    ensure!(until(|| of(w[0].win).is_some_and(|g| g.split.is_some())), "no split view");
    pause(400);
    let places = |list: &[usize]| list.iter().map(|&i| w[i].win.rect().unwrap_or_default()).collect::<Vec<_>>();
    let (a, b) = second_space(&m)?;
    let (c, _) = second_space(&n)?;
    let home = places(&[0, 1, 2]);
    for round in 0..3 {
        go(b)?;
        ensure!(until(|| (0..5).all(|i| out(w[i].win))), "round {round}: a window stayed");
        let g = of(w[0].win).ok_or("no group")?;
        ensure!(g.bar.is_some_and(|b| !b.visible()), "the bar stayed");
        go(a)?;
        ensure!(until(|| places(&[0, 1]) == home[..2]), "round {round}: {:?} instead of {home:?}", places(&[0, 1]));
    }
    ensure!(until(|| of(w[0].win).is_some_and(|g| g.shown)), "no bar");
    println!("    split view and group: 3 round trips, same places");

    // To the hidden Space, then to the other screen and back: the logical size does not change.
    send(w[3].win, b);
    ensure!(until(|| out(w[3].win) && out(w[4].win) && !out(w[0].win)), "the group did not leave alone");
    go(b)?;
    ensure!(until(|| !out(w[3].win) && out(w[0].win)), "the group sent there is not seen");
    pause(500);
    let first = w[3].win.visible_rect().unwrap_or_default();
    for round in 0..3 {
        send(w[3].win, c);
        ensure!(
            until(|| of(w[3].win).is_some_and(|g| Monitor::at_rect(g.frame).full == n.full)),
            "not on the other screen"
        );
        pause(500);
        let r = w[3].win.visible_rect().unwrap_or_default();
        let want = (first.w() * n.dpi as i32 / m.dpi as i32, first.h() * n.dpi as i32 / m.dpi as i32);
        ensure!((r.w() - want.0).abs() <= 2 && (r.h() - want.1).abs() <= 2, "round {round}: {r:?} instead of {want:?}");
        ensure!(of(w[3].win).is_some_and(|g| g.aligned() && g.shown), "round {round}: group not whole");
        send(w[3].win, b);
        ensure!(until(|| of(w[3].win).is_some_and(|g| Monitor::at_rect(g.frame).full == m.full)), "not back");
        pause(500);
        let r = w[3].win.visible_rect().unwrap_or_default();
        ensure!(
            (r.w() - first.w()).abs() <= 2 && (r.h() - first.h()).abs() <= 2,
            "round {round}: {r:?}, was {first:?}"
        );
    }
    println!("    3 round trips between {} and {} dpi, same size", m.dpi, n.dpi);

    // While away: a tab closes, another one is chosen, the group is dissolved by the end of its application.
    go(b)?;
    order(&format!("select {}", w[2].win.0));
    ensure!(until(|| room(a).is_ok_and(|r| r.shown) && !out(w[2].win)), "choosing a tab did not go to its Space");
    go(b)?;
    let mut w = w;
    w[2].child.kill().map_err(|e| e.to_string())?;
    pause(400);
    go(a)?;
    ensure!(until(|| of(w[0].win).is_some_and(|g| g.tabs.len() == 2 && g.shown) && !out(w[0].win)), "group lost");
    go(b)?;
    w[1].child.kill().map_err(|e| e.to_string())?;
    ensure!(until(|| of(w[0].win).is_none()), "a group of one");
    pause(300);
    go(a)?;
    ensure!(until(|| !out(w[0].win)), "the last window of a group that ended is lost: {:?}", rooms());
    println!("    changes while away: nothing lost");
    drop(app);
    ensure!(until(|| [3, 4].iter().all(|&i: &usize| at(w[i].win, w[i].start))), "quit: a window is not where it was");
    // Its group ended: as without these Spaces, it keeps the place it had there.
    ensure!(w[0].win.rect().is_some_and(Monitor::shows), "quit: the window left alone is lost");
    Ok(())
}

/// TabSpace is killed with windows away. Its guardian, or `restore` alone, gives them back.
pub fn crash() -> Check {
    let [m, n] = two_screens()?;
    for (what, guard) in [("at rest", true), ("in the middle of a switch", true), ("at rest", false)] {
        let w: Vec<TestWindow> = (0..6)
            .map(|i| window(&format!("Room {i}"), if i < 4 { &m } else { &n }, 80 + 60 * (i % 4), 120, i as usize))
            .collect();
        if !guard {
            // SAFETY: only one thread of the bench reads the environment; read by the next TabSpace.
            unsafe { env::set_var("TABSPACE_FAULT", "no-guardian") };
        }
        let mut app = start(|_| {});
        // SAFETY: same as above.
        unsafe { env::remove_var("TABSPACE_FAULT") };
        order(&format!("group {} {}", w[0].win.0, w[1].win.0));
        ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
        let (a, b) = second_space(&m)?;
        let (_, d) = second_space(&n)?;
        go(b)?;
        go(d)?;
        ensure!(until(|| w.iter().all(|w| out(w.win))), "{what}: not all away: {:?}", rooms());
        if what != "at rest" {
            tell(&w[2], FREEZE, 600);
            let _ = cli(&["screen-spaces", "switch", &format!("id:{a}")]);
        }
        let _ = app.0.kill();
        let _ = app.0.wait();
        if !guard {
            pause(300);
            ensure!(w.iter().any(|w| out(w.win)), "something else gave the windows back");
            let ok = Command::new(exe("tabspace.exe")).arg("restore").status().is_ok_and(|s| s.success());
            ensure!(ok, "the recovery command failed");
        }
        let missing = || w.iter().filter(|w| !at(w.win, w.start)).count();
        ensure!(until(|| missing() == 0), "{what}, guardian {guard}: {} windows not returned", missing());
        println!("    killed {what}, {}: 6 of 6 windows returned", if guard { "guardian" } else { "`restore` alone" });
    }
    // Sent to a hidden Space of the other screen: that is where it goes.
    let w = window("Room 0", &m, 80, 120, 0);
    let mut app = start(|_| {});
    let (_, d) = second_space(&n)?;
    send(w.win, d);
    ensure!(until(|| out(w.win)), "not away");
    let _ = app.0.kill();
    let _ = app.0.wait();
    let want = (420 * n.dpi as i32 / m.dpi as i32, 340 * n.dpi as i32 / m.dpi as i32);
    let right =
        |r: Rect| Monitor::at_rect(r).full == n.full && (r.w() - want.0).abs() < 12 && (r.h() - want.1).abs() < 12;
    ensure!(until(|| w.win.rect().is_some_and(right)), "not on its new screen: {:?}, {want:?} wanted", w.win.rect());
    println!("    killed after a move to a hidden Space of the other screen: there, same logical size");
    Ok(())
}

/// A screen goes away, then comes back. Simulated: the bench says which screens are to be believed.
pub fn screen_lost() -> Check {
    let [m, n] = two_screens()?;
    let w = [window("Room 0", &m, 80, 120, 0), window("Room 1", &n, 80, 120, 1), window("Room 2", &n, 80, 520, 2)];
    for go_back in [false, true] {
        let app = start(|s| s.screens.go_back = go_back);
        let (_, _) = second_space(&m)?;
        let (c, d) = second_space(&n)?;
        asks(&["screen-spaces", "rename"])?;
        keys(&[windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE]);
        send(w[2].win, d);
        ensure!(until(|| out(w[2].win)), "not away");
        let believe = |which: &str| {
            fs::write(state_dir().join("only-screens"), which).map_err(|e| e.to_string())?;
            super::reliability::tell(WM_DISPLAYCHANGE, 32);
            pause(1300);
            Ok::<_, String>(())
        };
        believe("1")?;
        let all = rooms();
        ensure!(
            all.iter().all(|r| r.screen == m.full) && all.len() == 4,
            "the Spaces are not on the screen left: {all:?}"
        );
        ensure!(all.iter().filter(|r| r.home).count() == 2, "their screen is forgotten: {all:?}");
        // The window that was away can still be reached.
        go(d)?;
        ensure!(
            until(|| w[2].win.rect().is_some_and(|r| Monitor::at_rect(r).full == m.full && Monitor::shows(r))),
            "lost"
        );
        believe("12")?;
        if !go_back {
            ensure!(rooms().iter().filter(|r| r.home).count() == 2, "moved without asking: {:?}", rooms());
            asks(&["screen-spaces", "go-back"])?;
        }
        ensure!(
            until(|| [c, d].iter().all(|&s| room(s).is_ok_and(|r| r.screen == n.full && !r.home))),
            "not back: {:?}",
            rooms()
        );
        go(d)?;
        ensure!(
            until(|| w[2].win.rect().is_some_and(|r| Monitor::at_rect(r).full == n.full && Monitor::shows(r))),
            "not back"
        );
        println!("    screen lost and found, Spaces back {}", if go_back { "alone, as set" } else { "on request" });
        drop(app);
    }
    let _ = fs::remove_file(state_dir().join("only-screens"));
    Ok(())
}

/// Applications that do not answer, close or open windows at the worst time.
pub fn awkward() -> Check {
    let [m, _] = two_screens()?;
    let mut w: Vec<TestWindow> =
        (0..4).map(|i| window(&format!("Room {i}"), &m, 80 + 440 * (i % 2), 120 + 380 * (i / 2), i as usize)).collect();
    let app = start(|_| {});
    let (a, b) = second_space(&m)?;
    send(w[2].win, b);
    send(w[3].win, b);
    let home: Vec<Rect> = w.iter().map(|w| w.start).collect();
    ensure!(until(|| out(w[2].win) && out(w[3].win)), "not away");
    // Busy: it follows once it answers, and nobody waits for it.
    tell(&w[0], FREEZE, 1500);
    pause(100);
    let t = Instant::now();
    go(b)?;
    ensure!(until(|| at(w[2].win, home[2])) && t.elapsed().as_millis() < 900, "a busy application delays the others");
    ensure!(until(|| out(w[0].win)), "it never left");
    go(a)?;
    ensure!(until(|| at(w[0].win, home[0])), "it did not come back");
    // Frozen while it is away, at the time of the return.
    go(b)?;
    ensure!(until(|| out(w[1].win)), "not away");
    tell(&w[1], FREEZE, 2500);
    pause(100);
    go(a)?;
    ensure!(until(|| at(w[1].win, home[1])), "busy at the return, then lost: {:?}", w[1].win.rect());
    println!("    busy when leaving, busy when returning: follows");
    // A burst.
    for n in 0..9 {
        go(if n % 2 == 0 { b } else { a })?;
    }
    ensure!(
        until(|| at(w[2].win, home[2]) && at(w[3].win, home[3]) && out(w[0].win) && out(w[1].win)),
        "lost in a burst"
    );
    // A window that opens beside another one that is away comes where the user is.
    let r = w[0].win.rect().unwrap_or_default();
    let late = TestWindow::new("Late", (r.l, r.t, 400, 300), &[]);
    win::claim_front();
    late.win.activate();
    ensure!(until(|| late.win.rect().is_some_and(Monitor::shows)), "a new window stays outside the screens");
    ensure!(until(|| room(b).is_ok_and(|x| x.members.contains(&late.win.0))), "not in the Space on screen");
    // One closes while its Space is away.
    w[0].child.kill().map_err(|e| e.to_string())?;
    pause(300);
    go(a)?;
    ensure!(until(|| at(w[1].win, home[1])), "the other one did not come");
    ensure!(!rooms().iter().any(|x| x.members.contains(&w[0].win.0)), "a closed window is remembered");
    // Every window at once, whatever happens.
    asks(&["screen-spaces", "show-all"])?;
    ensure!(
        until(|| [&w[1], &w[2], &w[3], &late].iter().all(|w| w.win.rect().is_some_and(Monitor::shows))),
        "show-all left one"
    );
    println!("    burst, new window, closed window, everything shown");
    // An unreadable file: a fresh start, and the old one is kept.
    drop(app);
    fs::write(state_dir().join("screen-spaces.txt"), [0xff, 0xfe, 0x00, 0xd8]).map_err(|e| e.to_string())?;
    let app = Instance::again();
    ensure!(until(|| !rooms().is_empty()), "no Space after a damaged file");
    ensure!(state_dir().join("screen-spaces.unreadable").exists(), "the damaged file was thrown away");
    let _ = fs::remove_file(state_dir().join("screen-spaces.unreadable"));
    drop(app);
    Ok(())
}

/// Time until the screen shows the other Space, with several numbers of windows. Not a check: figures for `BENCHMARKS.md`.
pub fn measure() -> Check {
    let [m, _] = two_screens()?;
    for count in [2_usize, 10, 26, 50] {
        // The two that are looked at come last, over the others.
        let w: Vec<TestWindow> =
            (0..count).map(|i| window(&format!("Room {i}"), &m, 80 + 440 * (i as i32 % 2), 120, i % 2)).collect();
        let app = start(|_| {});
        let (a, b) = second_space(&m)?;
        let last = [count - 2, count - 1];
        let home = last.map(|i| w[i].start);
        for i in (1..count).step_by(2) {
            send(w[i].win, b);
        }
        ensure!(until(|| out(w[last[1]].win)), "not away");
        pause(400);
        let mut took: Vec<f64> = Vec::new();
        for n in 0..20 {
            let shown = usize::from(n % 2 == 0);
            let to = if shown == 1 { b } else { a };
            let t = Instant::now();
            order(&format!("show-screen-space {to}"));
            while !(seen_at(home[shown], colour(shown)) && !seen_at(home[1 - shown], colour(1 - shown))) {
                ensure!(t.elapsed().as_millis() < 3000, "a switch never ended");
            }
            took.push(t.elapsed().as_secs_f64() * 1000.0);
            pause(60);
        }
        took.sort_by(f64::total_cmp);
        println!("    {count:2} windows: {:.0} ms (worst {:.0}), start of the order included", took[10], took[19]);
        drop(app);
    }
    Ok(())
}

/// Mission Control: the Spaces of both screens, a window dropped on one of them, going there, and what is never seen.
pub fn mission_control() -> Check {
    use super::mission::{carry, click_on, drop_here, middle, seen, shows};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        VK_CONTROL, VK_DELETE, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT,
    };
    let [m, n] = two_screens()?;
    let w: Vec<TestWindow> = vec![
        window("Room 0", &m, 60, 120, 0),
        window("Room 1", &m, 560, 120, 1),
        window("Room 2", &m, 660, 220, 2),
        window("Room 3", &n, 60, 120, 3),
    ];
    let app = start(|s| s.animations = false);
    order(&format!("group {} {}", w[1].win.0, w[2].win.0));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    let gid = one()?.id;
    let (a, b) = second_space(&m)?;
    let (c, d) = second_space(&n)?;
    let home = w[0].win.rect().unwrap_or_default();
    move_to(m.work.l + 40, m.work.b - 40);
    let mark = |id: u32| move |s: &(u128, Rect, usize)| s.0 >> 96 != 0 && s.0 as u32 == id;
    let o = look()?;
    let tile = |o: &super::mission::Seen, id: u32| o.spaces.iter().find(|s| mark(id)(s)).copied();
    for (id, cards) in [(a, 2), (b, 0), (c, 1), (d, 0)] {
        let t = tile(&o, id).ok_or_else(|| format!("Space {id} is not in Mission Control: {:?}", o.spaces))?;
        ensure!(t.2 == cards, "Space {id}: {} cards instead of {cards}", t.2);
    }
    ensure!(o.selected as u32 == a, "not opened on the Space of this screen");
    // The group is dropped on the hidden Space, then the window on the other screen, on a hidden Space too.
    let card = |o: &super::mission::Seen, g: u32| o.cards.iter().find(|c| c.0 == g).map(|c| c.1).ok_or("no card");
    let grip = |r: Rect| (r.l + 30, r.t + 14);
    carry(grip(card(&o, gid)?), middle(tile(&o, b).ok_or("gone")?.1), 120);
    drop_here();
    shows("group dropped on a hidden Space", |o| {
        tile(o, b).is_some_and(|t| t.2 == 1) && tile(o, a).is_some_and(|t| t.2 == 1)
    })?;
    ensure!(until(|| out(w[1].win) && out(w[2].win)), "dropped on a hidden Space, still on screen");
    let o = seen().ok_or("Mission Control closed")?;
    if tile(&o, a).map(|t| t.0) != Some(o.selected) {
        click_on(tile(&o, a).ok_or("gone")?.1);
        pause(200);
    }
    let o = seen().ok_or("Mission Control closed")?;
    carry(grip(card(&o, 0)?), middle(tile(&o, d).ok_or("gone")?.1), 120);
    drop_here();
    let o = shows("window dropped on the other screen", |o| tile(o, d).is_some_and(|t| t.2 == 1))?;
    ensure!(until(|| out(w[0].win)), "dropped on a hidden Space of the other screen, still on screen");
    println!("    a group and a window dropped on hidden Spaces of both screens");

    // A new Space beside the selected one, moved, then removed.
    click_on(o.new);
    let o = shows("new Space", |o| o.spaces.len() == 5 + desktops_besides(o))?;
    let made = o.selected;
    let at = |o: &super::mission::Seen| o.spaces.iter().position(|s| s.0 == made);
    let was = at(&o);
    keys(&[VK_CONTROL, VK_LEFT]);
    let o = shows("moved to the left", |o| at(o) < was)?;
    ensure!(o.selected == made, "another Space is selected");
    keys(&[VK_CONTROL, VK_RIGHT]);
    shows("moved to the right", |o| at(o) == was)?;
    keys(&[VK_DELETE]);
    let o = shows("removed", |o| at(o).is_none())?;
    println!("    made, moved and removed");

    // To the hidden Space of the other screen, by its picture.
    click_on(tile(&o, d).ok_or("gone")?.1);
    shows("selected", |o| o.selected as u32 == d)?;
    keys(&[VK_RETURN]);
    ensure!(until(|| seen().is_none() && room(d).is_ok_and(|r| r.shown)), "Enter did not go there");
    ensure!(until(|| win::foreground() == w[0].win), "the window there has no keyboard: {}", front());
    ensure!(w[0].win.rect().is_some_and(|r| Monitor::at_rect(r).full == n.full), "not on the other screen");
    ensure!(room(a)?.shown, "the first screen changed too");
    // A window of a hidden Space, by a click on its card.
    let o = look()?;
    click_on(tile(&o, b).ok_or("gone")?.1);
    let o = shows("selected", |o| o.selected as u32 == b)?;
    let r = card(&o, gid)?;
    let (x, y) = middle(r);
    click(x, y);
    ensure!(until(|| seen().is_none() && room(b).is_ok_and(|r| r.shown)), "a click did not go there");
    let g = one()?;
    ensure!(until(|| g.active == Some(win::foreground())), "the group has no keyboard: {}", front());
    println!("    to a Space and to a window, with the keyboard");
    look()?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| seen().is_none()), "Escape does not close");
    drop(app);
    ensure!(until(|| at_all(&w[1..], |w| w.start)), "quit: a window is not where it was");
    let r = w[0].win.rect().unwrap_or_default();
    ensure!(Monitor::shows(r) && (r.w() - home.w() * n.dpi as i32 / m.dpi as i32).abs() <= 24, "{r:?}, was {home:?}");
    Ok(())
}

fn look() -> Result<super::mission::Seen, String> {
    use super::mission::seen;
    order("mission-control");
    ensure!(until(|| seen().is_some_and(|s| win::foreground().0 == s.win)), "Mission Control does not open");
    pause(150);
    seen().ok_or_else(|| "closed at once".into())
}

fn at_all(w: &[TestWindow], place: impl Fn(&TestWindow) -> Rect) -> bool {
    w.iter().all(|w| at(w.win, place(w)))
}

/// Desktops of Windows among the entries.
fn desktops_besides(o: &super::mission::Seen) -> usize {
    o.spaces.iter().filter(|s| s.0 & !0xffff_ffff != 0x7ab5_ace0_0000_0000_0000_0000_u128 << 32).count()
}

/// A workspace saved with Spaces on both screens, restored where nothing of it is left, undone, then without these Spaces.
pub fn in_workspace() -> Check {
    use super::workspaces::{open, results, saved};
    let [m, n] = two_screens()?;
    let r = |m: &Monitor, dx: i32| (m.work.l + dx, m.work.t + 130, 480, 380);
    let w = [
        open("editor", "One", r(&m, 80)),
        open("terminal", "Two", r(&m, 140)),
        open("browser", "Three", r(&m, 600)),
        open("notes", "Four", r(&n, 80)),
    ];
    let app = start(|_| {});
    order(&format!("group {} {}", w[0].win.0, w[1].win.0));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    let (a, b) = second_space(&m)?;
    let (_, d) = second_space(&n)?;
    send(w[0].win, b);
    send(w[3].win, d);
    go(b)?;
    // The group is on screen in the second Space, the browser waits in the first, the notes in the second of the other.
    ensure!(until(|| !out(w[0].win) && out(w[2].win) && out(w[3].win)), "not arranged: {:?}", rooms());
    let frame = one()?.frame;
    let file = saved("workspace save Dev")?;
    let lines: Vec<&str> = file.lines().filter(|l| l.starts_with("screen-space")).collect();
    ensure!(
        lines.len() == 3 && file.contains("2 shown") && file.contains("1 hidden") && file.contains("2 hidden"),
        "{lines:?}"
    );
    ensure!(
        !file.contains("\nframe = -3") && !file.contains("DISPLAY"),
        "a place outside the screens, or a screen named: {file}"
    );
    drop(app);
    pause(500);

    let _ = fs::remove_file(state_dir().join("screen-spaces.txt"));
    let app = Instance::start_with_workspaces();
    ensure!(until(|| rooms().len() == 2), "not a fresh start: {:?}", rooms());
    order("workspace restore Dev");
    pause(150);
    let lines = results(15)?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    ensure!(until(|| !out(w[0].win) && out(w[2].win) && out(w[3].win)), "not as saved: {:?}", rooms());
    let (one_, two) = (on_screen(&m), on_screen(&n));
    ensure!(one_.len() == 2 && one_[1].shown && two.len() == 2 && two[0].shown, "Spaces: {one_:?} {two:?}");
    ensure!(one()?.frame.close_to(frame, 2), "the group: {:?} instead of {frame:?}", one()?.frame);
    go(one_[0].id)?;
    ensure!(until(|| at(w[2].win, w[2].start)), "the browser is not at its place: {:?}", w[2].win.rect());
    println!("    saved with 3 Spaces of 2 screens, restored from nothing");

    // Undone: everything on screen, as before.
    order("workspace undo");
    pause(150);
    results(15)?;
    ensure!(until(|| w.iter().all(|w| !out(w.win))), "undone, still away: {:?}", rooms());
    println!("    undone");
    drop(app);

    // Turned off: nothing waits anywhere.
    write_settings(|_| {});
    let app = Instance::start_with_workspaces();
    order("workspace restore Dev");
    pause(150);
    let lines = results(15)?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")) && w.iter().all(|w| !out(w.win)), "{lines:?}");
    ensure!(rooms().is_empty(), "turned on by a workspace");
    println!("    with these Spaces off: everything stays on screen");
    drop(app);
    let _ = a;
    Ok(())
}

/// The Space made for a full screen, if there is one.
fn full_room() -> Option<Room> {
    rooms().into_iter().find(|r| r.full)
}

/// A full screen that stays gets a Space beside the others, on its screen only, and everything goes back when it ends.
pub fn full_screen() -> Check {
    use super::spaces::set_fullscreen;
    use super::workspaces::open;
    let [m, n] = two_screens()?;
    let r = |m: &Monitor, dx: i32| (m.work.l + dx, m.work.t + 130, 480, 380);
    let film = open("film", "Film", r(&m, 80));
    let (other, far) = (window("Beside", &m, 700, 130, 1), window("Far", &n, 80, 130, 2));
    let (home, beside, there) = (film.win.rect(), other.start, far.start);
    let mut app = start(|s| s.screens.give_full("test-film.exe", true));
    let (a, b) = second_space(&m)?;
    asks(&["screen-spaces", "toggle-linked"])?;
    film.win.activate();
    ensure!(until(|| win::foreground() == film.win), "the film is not in front");
    // Too short to count.
    set_fullscreen(&film, true);
    pause(450);
    set_fullscreen(&film, false);
    pause(1300);
    ensure!(full_room().is_none() && at(other.win, beside), "a short full screen changed something: {:?}", rooms());
    println!("    a short full screen changes nothing");

    let whole = m.full;
    let t = Instant::now();
    set_fullscreen(&film, true);
    ensure!(until(|| full_room().is_some() && out(other.win)), "no Space of its own: {:?}", rooms());
    println!("    its own Space after {} ms", t.elapsed().as_millis());
    let own = full_room().ok_or("no Space")?;
    let order_ = on_screen(&m).iter().map(|r| r.id).collect::<Vec<_>>();
    ensure!(own.shown && own.screen == m.full && order_ == [a, own.id, b], "at the wrong place: {order_:?}");
    ensure!(film.win.rect() == Some(whole) && at(far.win, there), "the film moved, or the other screen changed");

    // There and back: the picture still covers the screen, and the keyboard follows.
    for _ in 0..3 {
        asks(&["screen-spaces", "toggle-full"])?;
        ensure!(until(|| out(film.win) && at(other.win, beside)), "the rest is not back: {:?}", rooms());
        ensure!(until(|| win::foreground() != film.win), "the keyboard stayed with the film");
        asks(&["screen-spaces", "toggle-full"])?;
        ensure!(until(|| film.win.rect() == Some(whole) && out(other.win)), "the film is not back");
        ensure!(until(|| win::foreground() == film.win), "the keyboard is elsewhere");
    }
    // Longer than the wait: nothing takes a Space that went away for a full screen that is over.
    asks(&["screen-spaces", "toggle-full"])?;
    pause(1300);
    ensure!(full_room().is_some_and(|r| !r.shown), "its Space did not wait: {:?}", rooms());
    println!("    there and back three times, still in full screen");

    // Everything stops while it is away.
    let _ = app.0.kill();
    let _ = app.0.wait();
    ensure!(
        until(|| film.win.rect() == Some(whole) && at(other.win, beside)),
        "not brought back: {:?}",
        film.win.rect()
    );
    println!("    killed while it is away: the full screen is back on its screen");
    let app = Instance::again();
    ensure!(until(|| full_room().is_some()), "forgotten after the restart: {:?}", rooms());
    go(own.id)?;
    ensure!(until(|| win::foreground() == film.win && out(other.win)), "not in front after the restart");
    set_fullscreen(&film, false);
    ensure!(until(|| full_room().is_none() && at(other.win, beside)), "the Space did not end: {:?}", rooms());
    ensure!(
        film.win.rect() == home && room(a)?.shown && room(a)?.members.contains(&film.win.0),
        "not back: {:?}",
        rooms()
    );
    println!("    over: its Space goes away, everything at its place");

    // Closed in full screen, with something else opened there meanwhile.
    film.win.activate();
    set_fullscreen(&film, true);
    ensure!(until(|| full_room().is_some() && out(other.win)), "no Space the second time: {:?}", rooms());
    let late = window("Late", &m, 300, 300, 3);
    late.win.activate();
    let own = full_room().ok_or("no Space")?.id;
    ensure!(until(|| room(own).is_ok_and(|r| r.members.contains(&late.win.0))), "the new window is nowhere");
    drop(film);
    ensure!(until(|| full_room().is_none()), "closed, its Space stays: {:?}", rooms());
    ensure!(until(|| at(other.win, beside) && !out(late.win)), "a window was lost with the Space");
    println!("    closed in full screen: what was opened there is not lost");

    // Another application does the same without being asked for.
    set_fullscreen(&other, true);
    pause(1500);
    ensure!(full_room().is_none() && !out(late.win), "an application that was not chosen");
    set_fullscreen(&other, false);
    drop(app);
    Ok(())
}

/// A browser in full screen refuses to move without being told its size, and may come back by itself when another window
/// takes the front. On each screen, alone then in a group.
pub fn browser() -> Check {
    use super::spaces::set_fullscreen;
    use super::workspaces::program;
    let screens = two_screens()?;
    let kinds: [&[&str]; 2] = [&["refits"], &["refits", "returns"]];
    for (i, m, kind) in screens.iter().enumerate().flat_map(|(i, m)| kinds.map(|k| (i, m, k))) {
        let what = format!("screen {i}, {}", kind.join(" and "));
        let r = |dx: i32| (m.work.l + dx, m.work.t + 130, 480, 380);
        let film = TestWindow::with(&program("film"), "Film", r(80), kind);
        let tab = window("Tab", m, 120, 160, 2);
        let rest = window("Rest", m, 640, 130, 1);
        let home = film.win.rect();
        let mut app = start(|s| s.screens.give_full("test-film.exe", true));
        second_space(m)?;
        let whole = || film.win.rect() == Some(m.full) && out(rest.win) && win::foreground() == film.win;
        let back = || -> Check {
            asks(&["screen-spaces", "toggle-full"])?;
            ensure!(until(whole), "{what}: the film is not back: {:?} {}", film.win.rect(), front());
            Ok(())
        };
        for grouped in [false, true] {
            if grouped {
                order(&format!("group {} {}", film.win.0, tab.win.0));
                ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
                order(&format!("select {}", film.win.0));
            }
            let at = film.win.visible_rect().ok_or("no film")?;
            click(at.l + 200, at.t + 12);
            ensure!(until(|| win::foreground() == film.win), "the film is not in front");
            set_fullscreen(&film, true);
            ensure!(until(|| full_room().is_some() && out(rest.win)), "no Space of its own: {:?}", rooms());
            let mut seen: Vec<u128> = Vec::new();
            for _ in 0..3 {
                let t = Instant::now();
                asks(&["screen-spaces", "toggle-full"])?;
                // It may come back later: what counts is the last time it was seen.
                let mut last = 0;
                while t.elapsed() < Duration::from_millis(1500) {
                    if !out(film.win) {
                        last = t.elapsed().as_millis();
                    }
                    pause(4);
                }
                ensure!(out(film.win), "{what}, grouped {grouped}: the film stays: {:?}", film.win.rect());
                ensure!(!out(rest.win) && win::foreground() != film.win, "{what}: the rest is not there: {}", front());
                seen.push(last);
                back()?;
                pause(300);
                ensure!(full_room().is_some_and(|r| r.shown), "{what}: its Space is over: {:?}", rooms());
            }
            println!("    {what}, grouped {grouped}: away three times, last seen after {seen:?} ms");
            // The next look comes after 250 ms: until then, it would be seen behind the others.
            ensure!(seen.iter().all(|&ms| ms < 200), "{what}: seen for too long");
            if !grouped {
                asks(&["screen-spaces", "toggle-full"])?;
                ensure!(until(|| out(film.win)), "{what}: not away before the crash");
                pause(400);
                let _ = app.0.kill();
                let _ = app.0.wait();
                let there = || film.win.rect().is_some_and(|r| r.close_to(m.full, 2)) && !out(rest.win);
                ensure!(until(there), "{what}: lost after a crash: {:?}", film.win.rect());
                app = Instance::again();
                ensure!(until(|| full_room().is_some()), "{what}: forgotten after the restart: {:?}", rooms());
                back()?;
            }
            set_fullscreen(&film, false);
            ensure!(until(|| full_room().is_none() && !out(rest.win)), "{what}: not over: {:?}", rooms());
            if !grouped {
                ensure!(until(|| film.win.rect() == home), "{what}: not at its place: {:?}", film.win.rect());
            }
        }
        println!("    {what}: back after a crash, and at its place at the end");
        drop(app);
    }
    Ok(())
}

/// Not a virtual machine: a window of the bench with the name of one, which keeps the keyboard and the pointer as one does.
pub fn machine() -> Check {
    use super::spaces::set_fullscreen;
    use super::workspaces::program;
    const KEYS: &[u16] = &[VK_CONTROL, VK_MENU, 0x78]; // Ctrl+Alt+F9
    const RIGHT_CTRL: u16 = 0xa3;
    let [m, _] = two_screens()?;
    let r = |dx: i32| (m.work.l + dx, m.work.t + 130, 480, 380);
    let vm = TestWindow::with(&program("virtualboxvm"), "Guest", r(80), &["captures"]);
    let host = window("Host", &m, 700, 130, 1);
    let app = start(|s| {
        s.screens.give_full("test-virtualboxvm.exe", true);
        s.bind(Binding::parse("Ctrl+Alt+F9 screen-spaces.toggle-full").expect("a shortcut of the test"));
    });
    // Windows may refuse the front to a program that got no click: right after `local-full`, it always does.
    let at = vm.win.rect().ok_or("no machine")?;
    click(at.l + 120, at.t + 12);
    ensure!(until(|| win::foreground() == vm.win), "the machine is not in front");
    set_fullscreen(&vm, true);
    ensure!(until(|| full_room().is_some() && out(host.win)), "no Space for the machine: {:?}", rooms());
    ensure!(dump().contains("full=true name=VirtualBox"), "its Space has no name");
    let captured = |w: &TestWindow, what: &str| {
        let mut all = Vec::new();
        until(|| {
            all.extend(w.heard());
            all.iter().any(|l| l == what)
        })
    };
    ensure!(captured(&vm, "captured"), "the test is worth nothing: the keyboard is not captured");
    // The honest part: captured, the shortcut goes to the guest.
    keys(KEYS);
    pause(500);
    ensure!(full_room().is_some_and(|r| r.shown), "a captured shortcut reached TabSpace");
    ensure!(vm.heard().iter().any(|l| l.starts_with("guest key")), "the key went nowhere");
    println!("    keyboard captured: the shortcut goes to the guest, as expected");

    let mut slow: Vec<u128> = Vec::new();
    for i in 0..5 {
        // As with VirtualBox: the release key, then the shortcut.
        key_part(RIGHT_CTRL, true);
        key_part(RIGHT_CTRL, false);
        ensure!(captured(&vm, "released"), "{i}: not released");
        let t = Instant::now();
        keys(KEYS);
        ensure!(until(|| out(vm.win) && !out(host.win) && win::foreground() == host.win), "{i}: the host is not back");
        slow.push(t.elapsed().as_millis());
        let t = Instant::now();
        keys(KEYS);
        ensure!(until(|| vm.win.rect() == Some(m.full) && win::foreground() == vm.win), "{i}: the machine is not back");
        slow.push(t.elapsed().as_millis());
        ensure!(captured(&vm, "captured"), "{i}: the machine did not take the keyboard again");
    }
    slow.sort_unstable();
    println!("    released, then the shortcut: 10 changes, {} ms in the middle, {} ms at worst", slow[5], slow[9]);

    // Another program can always ask, capture or not.
    asks(&["screen-spaces", "toggle-full"])?;
    ensure!(until(|| out(vm.win) && win::foreground() == host.win), "the command line did not free the user");
    ensure!(captured(&vm, "released"), "the keyboard is still captured, out of sight");
    println!("    the command line works during the capture, which ends with it");
    drop(vm);
    ensure!(until(|| full_room().is_none()), "its Space stays without it: {:?}", rooms());
    drop(app);
    Ok(())
}

/// Every kind of group leaves with its Space and comes back the same: bar on a side, below, on top of the others, one
/// button in the taskbar, maximized, minimized, pinned and named.
pub fn kinds() -> Check {
    use super::taskbars::says;
    let [m, n] = two_screens()?;
    let w: Vec<TestWindow> = (0..9)
        .map(|i| {
            window(&format!("Kind {i}"), if i < 6 { &m } else { &n }, 80 + 40 * (i % 3), 130 + 60 * (i / 3), i as usize)
        })
        .collect();
    let app = start(|s| s.taskbar = true);
    for (i, side) in [(0, "left"), (2, "bottom"), (4, "right"), (6, "top")] {
        order(&format!("group {} {}", w[i].win.0, w[i + 1].win.0));
        order(&format!("look {} side {side}", w[i].win.0));
    }
    order(&format!("look {} on-top yes", w[2].win.0));
    order(&format!("look {} color teal", w[0].win.0));
    order(&format!("rename {} Papers", w[0].win.0));
    order(&format!("pin {}", w[1].win.0));
    let of = |w: Win| groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == w));
    ensure!(
        until(|| groups().len() == 4 && groups().iter().all(GroupView::aligned)),
        "groups not made: {:?}",
        groups()
    );
    order(&format!("maximize {}", w[4].win.0));
    pause(600);
    let (a, b) = second_space(&m)?;
    let (c, d) = second_space(&n)?;
    pause(500);
    let state = |i: usize| {
        of(w[i].win)
            .map(|g| (g.frame, g.name, g.stance, g.pinned, g.top, g.max, g.tabs.len(), g.bar.and_then(Win::rect)))
    };
    let buttons = || (0..8).map(|i| says(w[i].win)).collect::<Vec<_>>();
    let (before, shell) = ([0, 2, 4, 6].map(state), buttons());
    for round in 0..3 {
        go(b)?;
        go(d)?;
        ensure!(until(|| (0..9).all(|i| out(w[i].win))), "round {round}: a window stayed: {:?}", rooms());
        ensure!(groups().iter().all(|g| !g.bar.is_some_and(Win::visible)), "round {round}: a bar stayed");
        ensure!(buttons() == shell, "round {round}: the buttons of the taskbar changed");
        go(a)?;
        go(c)?;
        ensure!(
            until(|| [0, 2, 4, 6].map(state) == before),
            "round {round}: {:?}\n  instead of {before:?}",
            [0, 2, 4, 6].map(state)
        );
        ensure!(until(|| groups().iter().all(|g| g.bar.is_some_and(Win::visible))), "round {round}: a bar is missing");
    }
    ensure!(w[2].win.topmost() && !w[0].win.topmost(), "on top of the others: lost, or given to another group");
    println!("    sides, on top, taskbar button, maximized, pinned and named: the same after 3 round trips");

    // Minimized before its Space leaves, opened after: that is where its screen goes.
    w[0].win.minimize();
    w[1].win.minimize();
    ensure!(until(|| of(w[0].win).is_some_and(|g| g.min)), "not minimized");
    go(b)?;
    pause(300);
    let lead = of(w[0].win).and_then(|g| g.active).ok_or("no active tab")?;
    ensure!(lead.minimized(), "opened by the change of Space");
    lead.unminimize();
    win::claim_front();
    lead.activate();
    ensure!(until(|| room(a).is_ok_and(|r| r.shown)), "a minimized group was opened out of its Space");
    ensure!(
        until(|| of(w[0].win).is_some_and(|g| !g.min && Some(g.frame) == before[0].as_ref().map(|b| b.0))),
        "not at its place"
    );
    println!("    a minimized group opens in its Space");
    drop(app);
    ensure!(until(|| w.iter().all(|w| !out(w.win))), "a window stayed away after the end");
    Ok(())
}

/// What can go wrong around a change of Space: the journal, the helper, a move cut in the middle, another desktop.
pub fn faults() -> Check {
    use super::spaces::Desktops;
    use super::taskbars::with_fault;
    let [m, n] = two_screens()?;
    let make = || -> Vec<TestWindow> {
        (0..5)
            .map(|i| window(&format!("Fault {i}"), if i < 4 { &m } else { &n }, 80 + 130 * i, 130 + 40 * i, i as usize))
            .collect()
    };
    let at_home = |w: &[TestWindow]| w.iter().all(|w| at(w.win, w.start));

    // The way back cannot be written down: nothing leaves.
    let w = make();
    let app = start(|_| {});
    let (a, b) = second_space(&m)?;
    let journal = state_dir().join("journal.txt");
    ensure!(until(|| !journal.exists()), "the journal is not empty");
    fs::create_dir_all(journal.join("in-the-way")).map_err(|e| e.to_string())?;
    go(b)?;
    pause(700);
    ensure!(at_home(&w), "a window left without a way back");
    fs::remove_dir_all(&journal).map_err(|e| e.to_string())?;
    go(a)?;
    go(b)?;
    ensure!(until(|| (0..4).all(|i| out(w[i].win))), "does not work again afterwards");
    println!("    journal that cannot be written: nothing leaves, and it works again afterwards");

    // Another desktop of Windows and back, with a Space away.
    let desks = Desktops::enter()?;
    let there = desks.add("local")?;
    desks.go(there)?;
    pause(700);
    ensure!((0..4).all(|i| out(w[i].win)), "the change of desktop brought a window back");
    desks.go(desks.home())?;
    pause(500);
    go(a)?;
    ensure!(until(|| at_home(&w)), "not back after a change of desktop");
    desks.restore()?;
    drop(desks);
    println!("    another desktop of Windows and back: the Spaces of the screens are as they were");
    drop(app);
    drop(w);

    // The helper for the desktops of Windows dies: these Spaces do not need it.
    let w = make();
    let app = with_fault("crash", || start(|_| {}));
    let (a, b) = second_space(&m)?;
    go(b)?;
    ensure!(until(|| (0..4).all(|i| out(w[i].win))), "nothing without the helper");
    go(a)?;
    ensure!(until(|| at_home(&w)), "not back without the helper");
    println!("    without the helper: the same");
    drop(app);
    drop(w);

    // Killed in the middle of a group that goes to the other screen, with a frozen window, a guardian or not.
    for guard in [true, false] {
        let w = make();
        let begin = || start(|_| {});
        let mut app = if guard { begin() } else { with_fault("no-guardian", begin) };
        order(&format!("group {} {} {}", w[0].win.0, w[1].win.0, w[2].win.0));
        ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
        order(&format!("pane show {} row", w[1].win.0));
        pause(500);
        let (_, d) = second_space(&n)?;
        tell(&w[1], FREEZE, 700);
        send(w[0].win, d);
        let _ = app.0.kill();
        let _ = app.0.wait();
        if !guard {
            let ok = Command::new(exe("tabspace.exe")).arg("restore").status().is_ok_and(|s| s.success());
            ensure!(ok, "the recovery command failed");
        }
        // They were promised to another screen: seen on one of them, with their size, is what counts.
        let seen = |w: &TestWindow| w.win.rect().is_some_and(Monitor::shows) && w.win.visible() && !w.win.minimized();
        ensure!(until(|| w.iter().all(seen)), "guardian {guard}: a window is out of reach");
        pause(900);
        ensure!(w.iter().all(seen), "guardian {guard}: a window left afterwards");
        println!(
            "    killed while a split group changes screens, {}: 5 of 5 seen",
            if guard { "guardian" } else { "`restore` alone" }
        );
    }
    Ok(())
}

/// The page of the option and its two lists, with the mouse: what it says first, on, off, an application chosen.
pub fn page() -> Check {
    use super::workspaces::{find, items, manager, open, picture, press_on, titled};
    let [m, _] = two_screens()?;
    let r = |dx: i32| (m.work.l + dx, m.work.t + 130, 380, 300);
    let w = [open("film", "Film", r(40)), open("virtualboxvm", "Guest", r(120))];
    for theme in ["light", "dark"] {
        let app = start(|s| {
            s.screens.on = false;
            s.screens.every_window = false;
            s.theme = Some(theme).filter(|t| *t == "dark").map_or(ThemeChoice::Light, |_| ThemeChoice::Dark);
        });
        let said = |text: &str| items().iter().any(|i| i.text.contains(text) || i.detail.contains(text));
        asks(&["settings", "screen-spaces"])?;
        ensure!(until(|| titled("Spaces of the screens") && manager().is_some_and(Win::visible)), "no page");
        // Windows refuses the keyboard to a window opened by a command: a click on its title gives it.
        let at = manager().and_then(Win::rect).ok_or("no page")?;
        click((at.l + at.r) / 2, at.t + 16);
        ensure!(
            until(|| said("0 groups, and no other window")),
            "the page does not say what is concerned: {:?}",
            items()
        );
        press_on("Every window")?;
        ensure!(until(|| said("0 groups and 2 windows")), "windows not counted: {:?}", items());
        ensure!(rooms().is_empty(), "turned on by a look");
        press_on("Each screen has its own Spaces")?;
        ensure!(until(|| rooms().len() == 2), "not turned on");
        picture(&format!("screen-page-{theme}"))?;
        press_on("Full screens with their own Space")?;
        ensure!(until(|| titled("Full screens")), "no list");
        press_on("VirtualBox")?;
        let line = find("VirtualBox")?;
        ensure!(line.detail.contains("Host key"), "nothing about the keyboard: {}", line.detail);
        picture(&format!("full-screens-{theme}"))?;
        press_on("Back")?;
        ensure!(until(|| said("1 application")), "the choice is not kept: {:?}", items());
        let kept = fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default();
        ensure!(kept.contains("screen-spaces-full = test-virtualboxvm.exe"), "not written");
        press_on("Each screen has its own Spaces")?;
        ensure!(until(|| rooms().is_empty()), "not turned off");
        ensure!(w.iter().all(|w| at_all(std::slice::from_ref(w), |w| w.start)), "a window moved");
        drop(app);
    }
    println!("    what is concerned is said first; on, off, and an application chosen, with the mouse");
    Ok(())
}

/// Pictures for the documentation, in both themes. Windows of the bench only.
pub fn pictures() -> Check {
    use super::demo::{app as shown, shot};
    use super::mission::{click_on, seen};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F2, VK_RETURN};
    let [m, n] = two_screens()?;
    let at = |m: &Monitor, dx: i32, dy: i32, w: i32, h: i32| (m.work.l + dx, m.work.t + dy, w, h);
    for theme in ["dark", "light"] {
        let w = [
            shown("Quarterly report", at(&m, 150, 200, 800, 520), "icon=14"),
            shown("Pictures", at(&m, 170, 220, 800, 520), "icon=108"),
            shown("Notes", at(&m, 1080, 300, 720, 460), "icon=97"),
            shown("Drawings", at(&m, 300, 260, 860, 560), "icon=70"),
            shown("Music", at(&m, 1200, 200, 520, 460), "icon=103"),
            shown("Mail", at(&n, 120, 160, 760, 560), "icon=20"),
            shown("Calculator", at(&n, 700, 300, 420, 520), "icon=15"),
        ];
        let app =
            start(|s| s.theme = Some(theme).filter(|t| *t == "dark").map_or(ThemeChoice::Light, |_| ThemeChoice::Dark));
        order(&format!("group {} {}", w[0].win.0, w[1].win.0));
        ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
        order(&format!("rename {} Planning", w[0].win.0));
        let (a, b) = second_space(&m)?;
        let (c, d) = second_space(&n)?;
        send(w[3].win, b);
        send(w[4].win, b);
        send(w[6].win, d);
        move_to(m.work.l + 40, m.work.b - 40);
        let mark = |id: u32| move |s: &&(u128, Rect, usize)| s.0 >> 96 != 0 && s.0 as u32 == id;
        for (id, name) in [(a, "Work"), (b, "Studio"), (c, "Mail"), (d, "Tools")] {
            let o = look()?;
            // A click on the selected one would go there: from another one.
            let from = if id == a { b } else { a };
            for to in [from, id] {
                if seen().is_some_and(|o| o.selected as u32 != to) {
                    click_on(o.spaces.iter().find(mark(to)).ok_or("no such Space")?.1);
                    pause(150);
                }
            }
            keys(&[VK_F2]);
            ensure!(until(|| win::foreground().class() == "TabSpaceRename"), "no field");
            super::commanding::write(name);
            keys(&[VK_RETURN]);
            pause(150);
            keys(&[VK_ESCAPE]);
            pause(150);
            if seen().is_some() {
                keys(&[VK_ESCAPE]);
            }
            ensure!(until(|| seen().is_none()), "still open");
        }
        let o = look()?;
        pause(500);
        shot(&format!("screen-spaces-{theme}"), Win(o.win).rect().ok_or("closed")?)?;
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open");
        drop(app);
    }
    Ok(())
}

/// Memory, processor and delays of the option, off then on. Not a check: figures for `BENCHMARKS.md`.
pub fn cost() -> Check {
    use super::compare::usage;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    let [m, n] = two_screens()?;
    for on in [false, true] {
        let w: Vec<TestWindow> = (0..10)
            .map(|i| {
                window(
                    &format!("Room {i}"),
                    if i < 6 { &m } else { &n },
                    60 + 90 * (i % 4),
                    80 + 40 * (i % 4),
                    i as usize % 2,
                )
            })
            .collect();
        let app = start(|s| {
            s.screens.on = on;
            s.bind(Binding::parse("Ctrl+Alt+F10 mission-control.open").expect("a shortcut of the test"));
        });
        order(&format!("group {} {}", w[0].win.0, w[1].win.0));
        ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
        let mut rooms = None;
        if on {
            let (a, b) = second_space(&m)?;
            let (_, d) = second_space(&n)?;
            for (i, to) in [(2, b), (3, b), (6, d), (7, d)] {
                send(w[i].win, to);
            }
            ensure!(until(|| out(w[7].win)), "not away");
            rooms = Some((a, b, d));
        }
        let mut pids = vec![app.0.id()];
        pids.extend(super::reliability::guard_of(app.0.id()));
        // Mission Control once: its memory is part of an ordinary day.
        pause(1000);
        let mut opened: Vec<f64> = Vec::new();
        for _ in 0..8 {
            opened.push(super::mission::opened()?.opened);
            keys(&[VK_ESCAPE]);
            ensure!(until(|| super::mission::seen().is_none()), "still open");
        }
        opened.sort_by(f64::total_cmp);
        pause(3000);
        let before = usage(&pids);
        pause(20_000);
        println!(
            "    {}: private {:.1} MB, working set {:.1} MB, processor {:.0} ms in 20 s, Mission Control {:.0} ms (worst {:.0})",
            if on { "on " } else { "off" },
            before.1,
            before.2,
            usage(&pids).0 - before.0,
            opened[4],
            opened[7]
        );
        if let Some((a, b, d)) = rooms {
            let cpu = usage(&pids).0;
            for i in 0..50 {
                order(&format!("show-screen-space {}", if i % 2 == 0 { b } else { a }));
                pause(60);
            }
            pause(600);
            println!("    50 changes: processor {:.1} ms each", (usage(&pids).0 - cpu) / 50.0);
            // To the Space on the other screen that is shown, and back: until the window is seen there.
            let mut took: Vec<f64> = Vec::new();
            order(&format!("show-screen-space {d}"));
            pause(500);
            for i in 0..10 {
                let (to, screen) = if i % 2 == 0 { (d, &n) } else { (a, &m) };
                let t = Instant::now();
                send(w[4].win, to);
                let there = |r: Rect| Monitor::at_rect(r).full == screen.full && Monitor::shows(r);
                ensure!(until(|| w[4].win.rect().is_some_and(there)), "the window did not cross");
                took.push(t.elapsed().as_secs_f64() * 1000.0);
                pause(400);
            }
            took.sort_by(f64::total_cmp);
            println!("    to the other screen: {:.0} ms (worst {:.0}), start of the order included", took[5], took[9]);
        }
        drop(app);
    }
    for (what, flags) in [("busy, 25 ms for each move", "heavy=25"), ("ordinary", "heavy=0")] {
        let mut w: Vec<TestWindow> = (0..6)
            .map(|i| {
                TestWindow::new(
                    &format!("Room {i}"),
                    (m.work.l + 80 + 440 * (i % 2), m.work.t + 120, 420, 340),
                    &[flags],
                )
            })
            .collect();
        w.iter().enumerate().for_each(|(i, w)| tell(w, COLOR, colour(i % 2)));
        let frozen = window("Frozen", &m, 1000, 500, 0);
        let app = start(|_| {});
        let (a, b) = second_space(&m)?;
        [1, 3, 5].iter().for_each(|&i| send(w[i as usize].win, b));
        ensure!(until(|| out(w[5].win)), "not away");
        pause(500);
        let homes = [w[4].start, w[5].start];
        for hung in [false, true] {
            if hung {
                tell(&frozen, FREEZE, 60_000);
            }
            let mut took: Vec<f64> = Vec::new();
            for i in 0..10 {
                let k = usize::from(i % 2 == 0);
                let t = Instant::now();
                order(&format!("show-screen-space {}", if k == 1 { b } else { a }));
                while !(seen_at(homes[k], colour(k)) && !seen_at(homes[1 - k], colour(1 - k))) {
                    ensure!(t.elapsed().as_millis() < 5000, "a change never ended");
                }
                took.push(t.elapsed().as_secs_f64() * 1000.0);
                pause(400);
            }
            took.sort_by(f64::total_cmp);
            let beside = if hung { ", beside a frozen one" } else { "" };
            println!("    6 windows, {what}{beside}: {:.0} ms (worst {:.0})", took[5], took[9]);
        }
        drop(app);
        w.clear();
    }
    Ok(())
}

/// Real applications (`BENCH_WINDOWS`, opened for this test) in the Spaces of two screens for 50 s: changes, moves to the
/// other screen, windows chosen while away, minimized, forced stops. After each step, every window is where its Space says.
pub fn endurance() -> Check {
    let [m, n] = two_screens()?;
    let given = env::var("BENCH_WINDOWS").unwrap_or_default();
    let wins: Vec<Win> =
        given.split_whitespace().filter_map(|v| v.parse().ok()).map(Win).filter(|w| w.exists()).collect();
    ensure!(wins.len() > 2, "BENCH_WINDOWS: numbers of at least three windows opened for this test");
    // They may have been left on top of each other, anywhere.
    let mut app = Some(start(|_| {}));
    order(&format!("group {} {}", wins[0].0, wins[1].0));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    let (a, b) = second_space(&m)?;
    let (c, d) = second_space(&n)?;
    let all = [a, b, c, d];
    let settled = |after: &str| -> Check {
        let wrong = || {
            let g = one().ok();
            rooms().iter().find_map(|r| {
                r.members.iter().find_map(|&id| {
                    let w = match &g {
                        Some(g) if g.id as isize == id => g.active?,
                        _ => *wins.iter().find(|w| w.0 == id)?,
                    };
                    (!w.minimized() && out(w) == r.shown)
                        .then(|| format!("{} of Space {} (shown {})", w.0, r.id, r.shown))
                })
            })
        };
        ensure!(until(|| wrong().is_none()), "after \"{after}\": {:?}", wrong());
        ensure!(wins.iter().all(|w| w.exists()), "after \"{after}\": a window disappeared");
        Ok(())
    };
    let log = super::reliability::diary_len();
    let (began, mut seed, mut turns, mut kills, mut changes) = (Instant::now(), 2026_u32, 0, 0, 0);
    while began.elapsed().as_secs() < 50 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let r = (seed >> 16) as usize;
        let to = all[(r >> 3) % 4];
        let w = wins[(r >> 5) % wins.len()];
        turns += 1;
        let did = match r % 8 {
            0..=2 => {
                go(to)?;
                changes += 1;
                "change of Space"
            }
            3 => {
                send(wins[2], to);
                "window sent"
            }
            4 => {
                send(wins[0], to);
                "group sent"
            }
            5 => {
                // As the taskbar does.
                win::claim_front();
                w.activate();
                ensure!(until(|| !out(w)), "a window chosen while away stays away");
                "window chosen"
            }
            6 => {
                w.show_async(SW_MINIMIZE);
                ensure!(until(|| w.minimized()), "not minimized");
                pause(300);
                w.show_async(SW_RESTORE);
                ensure!(until(|| !w.minimized()), "not restored");
                "minimized and restored"
            }
            _ if kills < 3 => {
                kills += 1;
                if let Some(p) = app.as_mut() {
                    p.0.kill().map_err(|e| e.to_string())?;
                }
                ensure!(until(|| wins.iter().all(|&w| w.minimized() || !out(w))), "killed: a window is still outside");
                ensure!(until(|| !journal_path().exists()), "the guardian did nothing");
                app = Some(Instance::again());
                ensure!(until(|| rooms().len() == 4 && one().is_ok()), "the Spaces or the group did not come back");
                "killed and started again"
            }
            _ => "pause",
        };
        settled(did)?;
        pause(250);
    }
    drop(app);
    ensure!(
        until(|| wins.iter().all(|&w| w.exists() && w.visible() && !out(w))),
        "a window did not come back\n{}",
        super::reliability::diary(log)
    );
    println!(
        "    {turns} actions on {} windows, {changes} changes of Space, {kills} forced stops, no window lost",
        wins.len()
    );
    Ok(())
}
