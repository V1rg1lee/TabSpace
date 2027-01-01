//! Scenarios of the corners, the edges and the gestures.
//!
//! The pointer goes to real corners and edges of the screen. A test window covers them first, so that a wheel or a button
//! never reaches another program.

use super::commanding::{asks, hint};
use super::compare::usage;
use super::shortcuts::{reach, says, take_keyboard};
use super::spaces::{set_fullscreen, started_with};
use super::tabs::wheel;
use super::workspaces::{items, manager, picture, press_on, titled};
use super::*;
use tabspace::model::input::{Corner, corner_at, edge_at};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_MOUSE, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, MOUSEEVENTF_MOVE, MOUSEINPUT,
    RegisterHotKey, SendInput, UnregisterHotKey, VK_ESCAPE, VK_F9, VK_SHIFT,
};

/// The right side of the main screen: its two corners, and the middle of the edge.
struct Places {
    top: (i32, i32),
    bottom: (i32, i32),
    edge: (i32, i32),
    inside: (i32, i32),
    s: Rect,
}

fn places() -> Result<Places, String> {
    let all = Monitor::all();
    let s = *all.iter().find(|s| (s.l, s.t) == (0, 0)).ok_or("no main screen")?;
    let p = Places {
        top: (s.r - 1, s.t),
        bottom: (s.r - 1, s.b - 1),
        edge: (s.r - 1, s.t + 300),
        inside: (s.r - 300, s.t + 300),
        s,
    };
    let free = corner_at(p.top, &all, 4).map(|c| c.1) == Some(Corner::TopRight)
        && edge_at(p.edge, &all, 40) == Some(Side::Right);
    ensure!(free, "another screen is on the right of the main one: these scenarios need its corners");
    Ok(p)
}

// The grouped windows leave the corner exposed. A fullscreen application
// underneath would correctly suppress hot corners. Cover only a narrow strip
// before starting the group, so the group keeps the foreground.
fn corner_backdrop() -> Result<TestWindow, String> {
    let p = places()?;
    let w = TestWindow::new("Corner backdrop", (p.s.r - 180, 0, 240, p.s.h()), &[]);
    w.win.place(Rect::new(p.s.r - 180, -40, p.s.r + 60, p.s.b + 40), ZOrder::Keep);
    ensure!(until(|| win::top_at(p.top.0, p.top.1, &[]) == Some(w.win)), "test corner not covered");
    Ok(w)
}

/// Two test windows in a group, over the right edge and the top right corner.
fn covered(settings: &str) -> Result<(Places, TestWindow, TestWindow, Instance), String> {
    let p = places()?;
    let [a, b] = ["Alpha", "Beta"].map(|n| TestWindow::new(n, (p.s.r - 640, 200, 700, 420), &[]));
    let app = started_with(settings, &[&a, &b])?;
    activate(a.win)?;
    Ok((p, a, b, app))
}

fn activate(w: Win) -> Check {
    let g = one()?;
    let i = g.tabs.iter().position(|t| t.0 == w).ok_or("tab lost")?;
    let (x, y) = g.tab_point(i)?;
    click(x, y);
    ensure!(until(|| win::foreground() == w && one().is_ok_and(|g| g.active == Some(w))), "not active: {}", front());
    Ok(())
}

fn state(word: &str) -> String {
    let text = dump();
    let line = text.lines().find(|l| l.starts_with("pointing ")).unwrap_or_default();
    line.split(' ').find_map(|w| w.strip_prefix(&format!("{word}="))).unwrap_or_default().to_owned()
}

/// Over the window that covers this place, or nowhere.
fn hover((x, y): (i32, i32), cover: &[&TestWindow]) -> Check {
    move_to(x, y);
    pause(20);
    let under = win::top_at(x, y, &[]);
    ensure!(under.is_some_and(|w| cover.iter().any(|c| c.win == w)), "another window is at {x},{y}: {:?}", stack());
    Ok(())
}

/// A movement as a mouse makes it. `move_to` puts the pointer somewhere, which Windows does not tell to the hooks.
fn slide(dx: i32) {
    let mut i = INPUT { r#type: INPUT_MOUSE, ..Default::default() };
    i.Anonymous.mi = MOUSEINPUT { dx, dwFlags: MOUSEEVENTF_MOVE, ..Default::default() };
    // SAFETY: one complete event of the announced size.
    unsafe { SendInput(1, &i, std::mem::size_of::<INPUT>() as i32) };
}

fn at_rest(w: Win, ms: u64) -> bool {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(ms) {
        if win::foreground() != w {
            return false;
        }
        pause(20);
    }
    true
}

/// A corner starts its command once, after a rest, and never by accident.
pub fn corners() -> Check {
    let _backdrop = corner_backdrop()?;
    let text = "corners = yes\ncorner-delay = 350\nbind = corner-top-right tabs.next\n\
                bind = corner-bottom-right mission-control.open\n";
    let (p, a, b, app) = covered(text)?;
    // Up to the corner, for the buttons.
    for w in [&a, &b] {
        ensure!(w.win.rect().is_some_and(|r| r.r > p.s.r), "the window does not cover the edge");
    }

    // Crossed, not rested on.
    for _ in 0..3 {
        move_to(p.top.0, p.top.1);
        pause(120);
        move_to(p.inside.0, p.inside.1);
        pause(200);
    }
    ensure!(at_rest(a.win, 300), "a corner that was only crossed did something");

    // Rested on: said first, then done, once.
    let t = Instant::now();
    move_to(p.top.0, p.top.1);
    ensure!(until(|| hint().contains("Next tab")), "nothing announced");
    ensure!(win::foreground() == a.win, "done before it was said");
    ensure!(until(|| win::foreground() == b.win), "the corner does nothing: {}", front());
    println!("      from the corner to the tab: {} ms, of which 350 of rest", t.elapsed().as_millis());
    ensure!(at_rest(b.win, 1500), "the same visit counted twice");
    ensure!(hint().is_empty(), "still announced: {}", hint());
    move_to(p.inside.0, p.inside.1);
    pause(200);

    // Something is being dragged: nothing, even once it is dropped there.
    a.win.place(Rect::new(p.s.r - 500, -40, p.s.r + 60, 360), ZOrder::Keep);
    pause(400);
    activate(b.win)?;
    let grip = (p.s.r - 200, 200);
    hover(grip, &[&a, &b])?;
    press(grip.0, grip.1);
    hover(p.top, &[&a, &b])?;
    pause(900);
    button(MOUSEEVENTF_LEFTUP);
    ensure!(at_rest(b.win, 900), "something dropped in a corner started a command");
    move_to(p.inside.0, p.inside.1);
    pause(900);

    // Only with the keys asked for.
    order("set corner-keys Shift");
    move_to(p.top.0, p.top.1);
    ensure!(at_rest(b.win, 900), "without the keys");
    key_part(VK_SHIFT, true);
    let done = until(|| win::foreground() == a.win);
    key_part(VK_SHIFT, false);
    ensure!(done, "with the keys: {}", front());
    move_to(p.inside.0, p.inside.1);
    order("set corner-keys none");
    pause(900);

    // A game or a film has the whole screen.
    let film = TestWindow::new("Film", (300, 200, 600, 400), &[]);
    set_fullscreen(&film, true);
    let r = film.win.rect().ok_or("window lost")?;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    ensure!(until(|| win::foreground() == film.win && film.win.fullscreen()), "not in full screen: {}", front());
    move_to(p.top.0, p.top.1);
    ensure!(at_rest(film.win, 1200) && hint().is_empty(), "a corner over a film");
    move_to(p.inside.0, p.inside.1);
    drop(film);
    pause(300);
    activate(a.win)?;

    // Paused, then not any more.
    asks(&["settings", "pause-inputs"])?;
    ensure!(state("on") == "false", "still looking at the pointer");
    move_to(p.top.0, p.top.1);
    ensure!(at_rest(a.win, 900), "paused, and yet");
    move_to(p.inside.0, p.inside.1);
    asks(&["settings", "pause-inputs"])?;
    pause(900);

    // Mission Control gets the keyboard, although no key and no button was pressed.
    move_to(p.bottom.0, p.bottom.1);
    let open = || dump().lines().any(|l| l.starts_with("overview "));
    ensure!(until(open), "Mission Control did not open");
    let ours = || win::foreground().class() == "TabSpaceOverview";
    ensure!(until(ours), "Mission Control does not have the keyboard: {}", front());
    move_to(p.inside.0, p.inside.1);
    pause(200);
    keys(&[VK_ESCAPE]);
    ensure!(until(|| !open()), "Mission Control stays");

    // Turned off, nothing looks at the pointer any more.
    order("set corners no");
    let before = state("looks");
    pause(700);
    ensure!(state("on") == "false" && state("looks") == before, "still looking: {before} then {}", state("looks"));
    drop((app, a, b));
    Ok(())
}

/// The wheel on an edge starts its command and nothing else; everywhere else it goes where it always went.
pub fn edges() -> Check {
    let text = "edges = yes\nbind = wheel-right-down tabs.next\n";
    let (p, a, b, app) = covered(text)?;
    let both = [&a, &b];
    let turned = |delta: i32| both.iter().flat_map(|w| w.heard()).filter(|l| *l == format!("wheel {delta}")).count();
    ensure!(state("hook") == "false", "a hook before the pointer is on the edge");

    // Inside the window, as usual.
    hover(p.inside, &both)?;
    wheel(-120);
    pause(300);
    ensure!(turned(-120) == 1 && win::foreground() == a.win, "the wheel does not reach the window");

    let on_edge = || -> Check {
        hover(p.edge, &both)?;
        ensure!(until(|| state("hook") == "true"), "the wheel is not watched");
        Ok(())
    };
    on_edge()?;
    wheel(-120);
    ensure!(until(|| win::foreground() == b.win), "the edge does nothing: {}", front());
    pause(300);
    ensure!(turned(-120) == 0, "the window scrolled too");

    // The other direction has no command: the window keeps it.
    wheel(120);
    pause(300);
    ensure!(turned(120) == 1 && win::foreground() == b.win, "a direction without a command was taken");

    // Parts of a notch, as a precise wheel sends them.
    for _ in 0..3 {
        wheel(-30);
        pause(20);
    }
    ensure!(at_rest(b.win, 200), "three quarters of a notch");
    wheel(-30);
    ensure!(until(|| win::foreground() == a.win), "four quarters: {}", front());
    pause(300);
    // Twelve notches at once: not twelve commands.
    let switches = || dump().lines().find_map(|l| Some(l.strip_prefix("switches ")?.split(' ').count())).unwrap_or(0);
    let before = switches();
    for _ in 0..12 {
        wheel(-120);
    }
    pause(500);
    let done = switches() - before;
    ensure!(done <= 2, "{done} commands for one turn of the wheel");

    // With a key, the wheel means something else.
    let now = win::foreground();
    key_part(VK_CONTROL, true);
    wheel(-120);
    pause(300);
    key_part(VK_CONTROL, false);
    ensure!(win::foreground() == now, "Ctrl and the wheel were taken");
    turned(0);

    // A click on the edge is an ordinary click.
    hover(p.edge, &both)?;
    press(p.edge.0, p.edge.1);
    button(MOUSEEVENTF_LEFTUP);
    pause(100);
    ensure!(both.iter().flat_map(|w| w.heard()).any(|l| l.starts_with("click ")), "a click on the edge was lost");

    // The first movement away removes the hook.
    ensure!(until(|| state("hook") == "true"), "the wheel is not watched any more");
    slide(-30);
    pause(30);
    ensure!(state("hook") == "false", "the hook stays on the mouse");
    wheel(-120);
    pause(300);
    ensure!(turned(-120) == 1, "the wheel is still taken away from the edge");

    // TabSpace ends with the pointer on the edge: the wheel is free again.
    on_edge()?;
    drop(app);
    pause(200);
    hover(p.edge, &both)?;
    wheel(-120);
    ensure!(until(|| turned(-120) == 1), "the wheel does not work after TabSpace");
    drop((a, b));
    Ok(())
}

/// Moves by small steps with the shortcut held.
fn gesture(to: (i32, i32), steps: i32, end: impl FnOnce() -> Check) -> Check {
    let from = win::cursor();
    only_ours(win::foreground(), "a gesture");
    let held = [VK_CONTROL, VK_MENU, VK_F9];
    held.iter().for_each(|&k| key_part(k, true));
    let began = until(|| state("gesture") == "true");
    for i in 1..=steps {
        move_to(from.0 + to.0 * i / steps, from.1 + to.1 * i / steps);
        pause(10);
    }
    pause(40);
    let ended = end();
    held.iter().rev().for_each(|&k| key_part(k, false));
    ensure!(began, "the gesture did not begin");
    ended
}

/// A movement with a shortcut held starts its command when the keys are released, or nothing.
pub fn gestures() -> Check {
    let text = "gesture-keys = Ctrl+Alt+F9\ngesture-distance = 80\nbind = gesture-right tabs.next\n\
                bind = gesture-left tabs.previous\nbind = gesture-down mission-control.open\n\
                bind = gesture-down-right tabs.next\nbind = gesture-up-left-up tabs.previous\n";
    let (p, a, b, app) = covered(text)?;
    ensure!(state("on") == "false", "a gesture needs no look at the pointer before its keys");
    let centre = (p.s.r - 320, 420);
    let start = || hover(centre, &[&a, &b]);
    let says_hint = |want: &'static str| {
        move || {
            ensure!(until(|| hint().contains(want)), "{:?} instead of {want:?}", hint());
            Ok(())
        }
    };
    start()?;
    gesture((160, 10), 12, says_hint("Next tab"))?;
    ensure!(until(|| win::foreground() == b.win), "to the right: {}", front());
    ensure!(hint().is_empty(), "the words stay after the gesture");
    start()?;
    gesture((-160, 0), 12, says_hint("Previous tab"))?;
    ensure!(until(|| win::foreground() == a.win), "to the left: {}", front());

    // Too short, slanted, come back to the start, or without a command.
    for (to, what) in [((40, 0), "a short movement"), ((150, 130), "a slanted movement")] {
        start()?;
        gesture(to, 10, || Ok(()))?;
        ensure!(at_rest(a.win, 300), "{what} did something");
    }
    start()?;
    gesture((160, 0), 8, || {
        move_to(centre.0, centre.1);
        pause(60);
        Ok(())
    })?;
    ensure!(at_rest(a.win, 300), "the pointer came back, and yet");
    start()?;
    gesture((0, -160), 8, says_hint("does nothing"))?;
    ensure!(at_rest(a.win, 300), "a direction without a command did something");

    // Several movements: what they start shows before the end, and each one counts.
    let path = |points: &'static [(i32, i32)], want: &'static str| {
        move || {
            for (to, steps) in points.iter().map(|p| ((centre.0 + p.0, centre.1 + p.1), 10)) {
                let from = win::cursor();
                for i in 1..=steps {
                    move_to(from.0 + (to.0 - from.0) * i / steps, from.1 + (to.1 - from.1) * i / steps);
                    pause(10);
                }
            }
            pause(40);
            ensure!(until(|| hint().contains(want)), "{:?} instead of {want:?}", hint());
            Ok(())
        }
    };
    start()?;
    gesture((0, 140), 10, path(&[(140, 146)], "Next tab"))?;
    ensure!(until(|| win::foreground() == b.win), "down then right: {}", front());
    start()?;
    gesture((0, -130), 10, path(&[(-130, -130), (-130, -260)], "Previous tab"))?;
    ensure!(until(|| win::foreground() == a.win), "up, left, up: {}", front());
    // The start of a gesture is not the gesture, and one movement too many is another one.
    for (points, want) in [
        (&[(-130, -130)][..], "does nothing"),
        (&[(-130, -130), (-130, -260), (10, -260)], "does nothing"),
        (&[(-130, -130), (-130, -260), (10, -260), (10, -120)], "not recognized"),
    ] {
        start()?;
        gesture((0, -130), 10, path(points, want))?;
        ensure!(at_rest(a.win, 300), "{points:?} did something");
    }

    // Cancelled by Escape, or by a button of the mouse, which is not lost.
    start()?;
    gesture((160, 0), 8, || {
        key_part(VK_ESCAPE, true);
        key_part(VK_ESCAPE, false);
        ensure!(until(|| state("gesture") == "false"), "Escape does not cancel");
        Ok(())
    })?;
    ensure!(at_rest(a.win, 300), "cancelled, and yet");
    for w in [&a, &b] {
        w.heard();
    }
    start()?;
    gesture((160, 0), 8, || {
        let (x, y) = win::cursor();
        press(x, y);
        pause(60);
        button(MOUSEEVENTF_LEFTUP);
        ensure!(until(|| state("gesture") == "false"), "a button does not cancel");
        Ok(())
    })?;
    ensure!(at_rest(a.win, 300), "cancelled by a button, and yet");
    ensure!(a.heard().iter().any(|l| l.starts_with("click ")), "the click was lost");

    start()?;
    gesture((5, 150), 10, says_hint("Mission Control"))?;
    let open = || dump().lines().any(|l| l.starts_with("overview "));
    ensure!(until(|| open() && win::foreground().class() == "TabSpaceOverview"), "Mission Control: {}", front());
    keys(&[VK_ESCAPE]);
    ensure!(until(|| !open()), "Mission Control stays");

    // TabSpace ends in the middle of a gesture. No key stays down.
    activate(a.win)?;
    start()?;
    gesture((160, 0), 8, || {
        drop(app);
        Ok(())
    })?;
    // SAFETY: calls without pointer.
    let down = [VK_CONTROL, VK_MENU, VK_SHIFT, VK_F9].iter().any(|&k| unsafe { GetAsyncKeyState(k.into()) } < 0);
    ensure!(!down, "a key is still down");
    drop((a, b));
    Ok(())
}

/// The page where all of it is chosen, with the keyboard and the mouse.
pub fn inputs_managed() -> Check {
    let _backdrop = corner_backdrop()?;
    let (p, a, b, app) = covered("")?;
    asks(&["settings", "inputs"])?;
    ensure!(until(|| titled("Corners, edges and gestures") && manager().is_some_and(Win::visible)), "no page");
    let first = items();
    ensure!(!first.iter().any(|i| i.kind == "on"), "something is on from the start: {first:?}");
    let kept = |line: &str| {
        let text = || fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default();
        ensure!(until(|| text().lines().any(|l| l == line)), "not written: {line}");
        Ok::<(), String>(())
    };
    // The gestures come with keys of their own, and everything that they can do shows at once.
    press_on("The mouse draws a gesture while keys are held")?;
    kept("gesture-keys = Ctrl+Alt+F9")?;
    says("New gesture of several movements")?;
    picture("inputs-gestures")?;
    press_on("The mouse draws a gesture while keys are held")?;
    kept("gesture-keys = none")?;
    press_on("The pointer rests in a corner")?;
    says("Top right corner")?;
    press_on("Top right corner")?;
    ensure!(until(|| titled("Top right corner")), "no choice of a command");
    // Nothing that closes a window can start from there.
    ensure!(!items().iter().any(|i| i.text.starts_with("Close ")), "a corner could close something");
    press_on("Next tab")?;
    ensure!(until(|| titled("Corners, edges and gestures")), "not back");
    kept("corners = yes")?;
    kept("bind = corner-top-right tabs.next")?;
    ensure!(items().iter().any(|i| i.text == "Top right corner" && i.detail.starts_with("Next tab")), "not shown");
    press_on("Short")?;
    kept("corner-delay = 250")?;
    picture("inputs")?;
    order("workspace close");
    ensure!(until(|| manager().is_none()), "still open");
    activate(a.win)?;
    move_to(p.top.0, p.top.1);
    ensure!(until(|| win::foreground() == b.win), "the corner chosen in the page does nothing: {}", front());
    move_to(p.inside.0, p.inside.1);
    drop((app, a, b));
    Ok(())
}

/// An application left alone receives the keys, the corners and the wheel do nothing over it, and the others get everything
/// back.
pub fn left_alone() -> Check {
    let text = "corners = yes\ncorner-delay = 200\nedges = yes\ngesture-keys = Ctrl+Alt+F9\npalette = Ctrl+K\n\
                bind = corner-top-right tabs.next\nbind = wheel-right-down tabs.next\nbind = gesture-right tabs.next\n";
    let (p, a, b, app) = covered(text)?;
    let e = workspaces::open("editor", "Editor", (p.s.r - 700, 180, 760, 500));
    let front_of = |w: &TestWindow| -> Check {
        raise(w.win);
        let r = w.win.rect().ok_or("window lost")?;
        click(r.l + 80, r.b - 60);
        ensure!(until(|| win::foreground() == w.win), "not in front: {}", front());
        pause(150);
        Ok(())
    };
    let ctrl_k = |w: &TestWindow| {
        w.heard();
        keys(&[VK_CONTROL, b'K'.into()]);
        pause(250);
        w.heard().iter().any(|l| l.starts_with("key \u{b}"))
    };
    // Nothing is left alone yet.
    front_of(&e)?;
    ensure!(!ctrl_k(&e), "a shortcut of TabSpace went to the application");
    ensure!(until(|| commanding::palette().is_some()), "no palette");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| commanding::palette().is_none()), "the palette stays");

    // Chosen in the page.
    asks(&["settings", "inputs"])?;
    ensure!(until(|| manager().is_some_and(Win::visible)), "no page");
    take_keyboard()?;
    reach("Applications left alone")?;
    ensure!(until(|| titled("Applications left alone")), "no list of applications");
    press_on("Test-editor")?;
    picture("inputs-alone")?;
    for kind in ["Shortcuts", "Corners", "Edges", "Gestures"] {
        press_on(kind)?;
        ensure!(until(|| items().iter().any(|i| i.text == kind && i.kind == "on")), "{kind} not chosen");
    }
    order("workspace close");
    ensure!(until(|| manager().is_none()), "still open");

    front_of(&e)?;
    ensure!(ctrl_k(&e) && commanding::palette().is_none(), "the application does not receive its keys");
    hover(p.edge, &[&e])?;
    pause(400);
    ensure!(state("hook") == "false", "the wheel is watched over it");
    wheel(-120);
    ensure!(until(|| e.heard().iter().any(|l| l == "wheel -120")), "its wheel was taken");
    move_to(p.top.0, p.top.1);
    pause(900);
    ensure!(hint().is_empty() && win::foreground() == e.win, "a corner while it is in front");
    move_to(p.inside.0, p.inside.1);

    // The others have everything back, and it is left alone again each time it comes back.
    for _ in 0..3 {
        activate(a.win)?;
        ensure!(!ctrl_k(&a), "the shortcuts did not come back");
        ensure!(until(|| commanding::palette().is_some()), "the shortcuts did not come back: no palette");
        keys(&[VK_ESCAPE]);
        ensure!(until(|| commanding::palette().is_none() && win::foreground() == a.win), "the palette stays");
        front_of(&e)?;
        ensure!(ctrl_k(&e) && commanding::palette().is_none(), "the application is not left alone any more");
    }
    activate(a.win)?;
    raise(a.win);
    hover(p.edge, &[&a, &b])?;
    ensure!(until(|| state("hook") == "true"), "the wheel is not watched any more");
    wheel(-120);
    ensure!(until(|| win::foreground() == b.win), "the edge does nothing any more: {}", front());
    drop((app, a, b, e));
    Ok(())
}

/// What the corners, the edges and the gestures cost while nobody uses them, and what the shortcuts cost.
pub fn inputs_cost() -> Check {
    let bound =
        "bind = corner-top-right tabs.next\nbind = wheel-right-down tabs.next\nbind = gesture-right tabs.next\n";
    let corners = "corners = yes\n";
    let edges = "corners = yes\nedges = yes\n";
    let all = "corners = yes\nedges = yes\ngesture-keys = Ctrl+Alt+F9\n";
    for (what, on, moving) in [
        ("everything off", "", false),
        ("corners", corners, false),
        ("corners and edges", edges, false),
        ("corners, edges and gestures", all, false),
        ("the same, pointer in movement", all, true),
    ] {
        let (p, a, b, app) = covered(&format!("{on}{bound}"))?;
        move_to(p.inside.0, p.inside.1);
        pause(1500);
        let pid = app.0.id();
        let (before, looks) = (usage(&[pid]), state("looks"));
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(8) {
            if moving {
                move_to(p.inside.0 - (t.elapsed().as_millis() / 8 % 200) as i32, p.inside.1);
            }
            pause(if moving { 8 } else { 100 });
        }
        let after = usage(&[pid]);
        let ms = (after.0 - before.0) as u32;
        println!(
            "    {what}: {ms} ms of processor in 8 s, looks {looks} -> {}, private {:.1} MB",
            state("looks"),
            after.1
        );
        ensure!(on.is_empty() || state("on") == "true", "nothing is watched: {}", dump());
        ensure!(!on.is_empty() || state("on") == "false" && ms < 40, "something runs although all is off");
        ensure!(ms < 400, "too much for something that waits");
        drop((app, a, b));
    }
    let keys: Vec<u32> = (0..40).collect();
    let t = Instant::now();
    // SAFETY: calls without pointer; these identifiers belong to this thread and are given back below.
    let taken = keys.iter().filter(|&&i| unsafe {
        RegisterHotKey(std::ptr::null_mut(), 900 + i as i32, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN, 0x41 + i % 26 + i / 26 * 0x2f)
    } != 0).count();
    let registered = t.elapsed();
    for i in &keys {
        // SAFETY: as above.
        unsafe { UnregisterHotKey(std::ptr::null_mut(), 900 + *i as i32) };
    }
    println!(
        "    {taken} shortcuts given by Windows in {:.2} ms, given back in {:.2} ms",
        registered.as_secs_f64() * 1e3,
        (t.elapsed() - registered).as_secs_f64() * 1e3
    );
    Ok(())
}
