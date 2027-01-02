//! Scenarios of the switcher: its shortcut, its mouse, Alt+Tab when the user gave it to TabSpace, and what is left of the
//! keyboard when TabSpace stops in the middle.

use super::compare::{cycles, usage};
use super::spaces::{Desktops, arrived, chord, set_fullscreen, started_with};
use super::*;
use tabspace::platform::keyboard;
use tabspace::spaces::Layout;
use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, SuspendThread, THREAD_SUSPEND_RESUME};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F9, VK_LEFT, VK_SHIFT, VK_SPACE, VK_TAB};

#[derive(Debug, Clone, Default)]
struct Item {
    chosen: bool,
    group: bool,
    place: Rect,
    win: Win,
    tabs: usize,
    away: bool,
}

/// The switcher, as TabSpace describes it.
#[derive(Debug, Clone, Default)]
struct Panel {
    win: Win,
    place: Rect,
    tab: i32,
    all: bool,
    shown: bool,
    hold: String,
    images: usize,
    opened: f64,
    items: Vec<Item>,
    chips: Vec<Rect>,
}

fn panel() -> Option<Panel> {
    let mut out: Option<Panel> = None;
    for l in dump().lines() {
        let get = |k: &str| l.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or("").to_owned();
        if let Some(rest) = l.strip_prefix("switcher ") {
            out = Some(Panel {
                win: Win(rest.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0)),
                place: rect(&get("rect=")),
                tab: get("tab=").parse().unwrap_or(-1),
                all: get("all=") == "true",
                shown: get("shown=") == "true",
                hold: get("hold="),
                images: get("images=").parse().unwrap_or(0),
                opened: get("opened=").parse().unwrap_or(0.0),
                ..Panel::default()
            });
        } else if let (Some(rest), Some(p)) = (l.strip_prefix("item "), out.as_mut()) {
            let w: Vec<&str> = rest.split(' ').collect();
            p.items.push(Item {
                chosen: w[0] == "*",
                group: w[1].starts_with("group"),
                place: rect(w[2]),
                win: Win(get("win=").parse().unwrap_or(0)),
                tabs: get("tabs=").parse().unwrap_or(0),
                away: get("away=") == "true",
            });
        } else if let (Some(rest), Some(p)) = (l.strip_prefix("chip "), out.as_mut()) {
            p.chips.push(rect(rest.split(' ').nth(1).unwrap_or("")));
        }
    }
    out
}

impl Panel {
    fn chosen(&self) -> Item {
        self.items.iter().find(|i| i.chosen).cloned().unwrap_or_default()
    }
}

fn picture(name: &str) -> Check {
    if env::var_os("BENCH_SHOTS").is_none() {
        return Ok(());
    }
    // The live images come a little after the panel.
    pause(250);
    demo::shot(name, panel().ok_or("no switcher")?.place)
}

fn open() -> Result<Panel, String> {
    chord(VK_F9);
    ensure!(until(|| win::foreground().class() == "TabSpaceSwitcher"), "the switcher is not open: {}", front());
    panel().ok_or_else(|| "the switcher is gone".into())
}

fn chosen(w: Win, what: &str) -> Check {
    ensure!(until(|| panel().is_some_and(|p| p.chosen().win == w)), "{what}: {:?}", panel());
    Ok(())
}

fn gone(back: Win, what: &str) -> Check {
    ensure!(until(|| win::foreground() == back && panel().is_none()), "{what}: {}, {:?}", front(), panel());
    Ok(())
}

fn use_window(w: &TestWindow) -> Check {
    let r = w.win.rect().ok_or("window gone")?;
    click((r.l + r.r) / 2, r.b - 20);
    ensure!(until(|| win::foreground() == w.win), "not in front: {}", front());
    // Written down once Windows has announced it.
    pause(60);
    Ok(())
}

/// The group of `trio`, and two windows outside it, used one after the other: the group last.
fn five() -> Result<(Set, TestWindow, TestWindow), String> {
    let s = trio()?;
    order("set switcher ctrl+alt+f9");
    let [d, e] = [("Delta", 60), ("Epsilon", 700)].map(|(n, x)| TestWindow::new(n, (x, 800, 520, 190), &[]));
    use_window(&e)?;
    use_window(&d)?;
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not active: {}", front());
    pause(60);
    for w in [&s.a, &s.b, &s.c, &d, &e] {
        let _ = w.heard();
    }
    Ok((s, d, e))
}

/// Opened by its shortcut: groups and windows in the order of use, tabs, numbers, Escape, and keys that stay held.
pub fn keyboard_only() -> Check {
    let (s, d, e) = five()?;
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    let p = open()?;
    let order_now: Vec<Win> = p.items.iter().map(|i| i.win).collect();
    ensure!(order_now == [a, d.win, e.win], "order of use: {p:?}");
    ensure!(p.items[0].group && p.items[0].tabs == 3 && !p.items[1].group, "one tile for the group: {p:?}");
    ensure!(p.chosen().win == d.win && p.hold == "no", "the last one used is not chosen: {p:?}");
    ensure!(until(|| panel().is_some_and(|p| p.images == 3)), "live images: {:?}", panel());
    picture("switcher-window")?;
    keys(&[VK_ESCAPE]);
    gone(a, "Escape")?;

    open()?;
    keys(&[VK_RETURN]);
    gone(d.win, "Enter on a window")?;
    // The group again: it was used just before.
    let p = open()?;
    ensure!(p.chosen().win == a && p.chips.len() == 3, "the group is not chosen: {p:?}");
    let name = p.win.title();
    ensure!(name.contains("group") && name.contains("3 tabs"), "said to a screen reader: {name:?}");
    keys(&[VK_DOWN]);
    keys(&[VK_RIGHT]);
    chosen(b, "the tab after")?;
    ensure!(panel().is_some_and(|p| p.tab == 1), "not in the tabs: {:?}", panel());
    picture("switcher-tabs")?;
    keys(&[VK_RETURN]);
    gone(b, "Enter on a tab")?;
    ensure!(steady()?.active == Some(b), "the group does not follow");

    // A number goes straight to a tab. Up leaves the tabs, and the last tile comes before the first.
    use_window(&e)?;
    open()?;
    keys(&[b'3'.into()]);
    gone(c, "a number")?;
    open()?;
    keys(&[VK_SHIFT, VK_TAB]);
    keys(&[VK_SHIFT, VK_TAB]);
    chosen(d.win, "Shift+Tab twice")?;
    keys(&[VK_TAB]);
    keys(&[VK_DOWN]);
    keys(&[VK_UP]);
    ensure!(until(|| panel().is_some_and(|p| p.tab == -1 && p.chosen().win == c)), "Up: {:?}", panel());
    keys(&[VK_ESCAPE]);
    gone(c, "Escape from the group")?;

    // Pressed again with the keys held: letting them go chooses.
    only_ours(win::foreground(), "a shortcut");
    [VK_CONTROL, VK_MENU, VK_F9].iter().for_each(|&k| key_part(k, true));
    key_part(VK_F9, false);
    ensure!(until(|| panel().is_some_and(|p| p.hold == "no")), "not open: {:?}", panel());
    keys_down_up(VK_F9);
    ensure!(until(|| panel().is_some_and(|p| p.hold == "keys" && p.chosen().win == d.win)), "held: {:?}", panel());
    [VK_MENU, VK_CONTROL].iter().for_each(|&k| key_part(k, false));
    gone(d.win, "keys released")?;

    // Nothing of this was typed in the windows.
    for w in [&s.a, &s.b, &s.c, &d, &e] {
        let heard = w.heard();
        ensure!(!heard.iter().any(|l| l.starts_with("key")), "typed elsewhere: {heard:?}");
    }
    let log = fs::read_to_string(state_dir().join("diagnostic.log")).unwrap_or_default();
    ensure!(!log.contains("Delta") && !log.contains("Epsilon"), "the log says what was used");
    Ok(())
}

fn keys_down_up(vk: u16) {
    key_part(vk, true);
    key_part(vk, false);
}

/// With the mouse. A window that closes leaves its tile, and nothing is ever offered in its place.
pub fn mouse_and_closing() -> Check {
    let (s, d, e) = five()?;
    let middle = |r: Rect| ((r.l + r.r) / 2, (r.t + r.b) / 2);
    let p = open()?;
    let (x, y) = middle(p.items[2].place);
    click(x, y);
    gone(e.win, "a click on a window")?;
    let p = open()?;
    ensure!(p.chosen().win == s.a.win, "the group is not chosen: {p:?}");
    let (x, y) = middle(p.chips[2]);
    move_to(x, y);
    chosen(s.c.win, "the pointer on a tab")?;
    click(x, y);
    gone(s.c.win, "a click on a tab")?;
    let p = open()?;
    let r = d.win.rect().ok_or("Delta gone")?;
    let out = (r.l + 30, r.b - 20);
    ensure!(!p.place.contains(out.0, out.1), "the switcher covers the test window");
    click(out.0, out.1);
    gone(d.win, "a click elsewhere")?;

    // Closed while it is shown, then chosen just after it closed.
    let p = open()?;
    ensure!(p.items.len() == 3, "{p:?}");
    drop(e);
    ensure!(until(|| panel().is_some_and(|p| p.items.len() == 2)), "a closed window is still there: {:?}", panel());
    keys(&[VK_ESCAPE]);
    gone(d.win, "Escape")?;
    order("set switcher-previews no");
    let p = open()?;
    pause(150);
    ensure!(panel().is_some_and(|p| p.images == 0), "images against the settings: {p:?}");
    keys(&[VK_ESCAPE]);
    gone(d.win, "Escape without images")
}

/// The groups by commands: the last one, the next one, and what they become when groups merge or go.
pub fn groups_in_order() -> Check {
    let all: Vec<TestWindow> = (0..6)
        .map(|i| TestWindow::new(["A1", "A2", "B1", "B2", "C1", "C2"][i], (90 + 60 * i as i32, 240, 640, 420), &[]))
        .collect();
    let _app = Instance::start();
    for i in [0, 2, 4] {
        order(&format!("group {} {}", all[i].win.0, all[i + 1].win.0));
    }
    tabs::settled(3)?;
    let go = |i: usize| -> Check {
        let g = groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == all[i].win)).ok_or("group lost")?;
        raise(g.bar.ok_or("no bar")?);
        let at = g.tabs.iter().position(|t| t.0 == all[i].win).ok_or("tab lost")?;
        let (x, y) = g.tab_point(at)?;
        click(x, y);
        ensure!(until(|| win::foreground() == all[i].win), "tab {i} not in front: {}", front());
        pause(60);
        Ok(())
    };
    let to = |line: &str, i: usize| -> Check {
        commanding::asks(&line.split('.').collect::<Vec<_>>())?;
        ensure!(until(|| win::foreground() == all[i].win), "{line}: {} instead of {i}", front());
        pause(60);
        Ok(())
    };
    go(1)?;
    go(3)?;
    go(4)?;
    to("groups.last-used", 3)?;
    to("groups.last-used", 4)?;
    // Always the same order, whatever was used, and the tab in use in each.
    to("switcher.next-group", 1)?;
    to("switcher.next-group", 3)?;
    to("switcher.next-group", 4)?;
    to("switcher.previous-group", 3)?;
    // Merged: the last group is the one that holds both.
    go(4)?;
    order(&format!("merge {} {}", all[3].win.0, all[1].win.0));
    if !until(|| groups().len() == 2) {
        return Err(format!("not merged: {:?}", groups().len()));
    }
    // The merged group comes to the front. Its bar would otherwise slip under the pointer between the aim and the click.
    ensure!(until(|| all[..4].iter().any(|w| w.win == win::foreground())), "merged, but behind: {}", front());
    pause(150);
    go(4)?;
    commanding::asks(&["groups", "last-used"])?;
    ensure!(until(|| all[..4].iter().any(|w| w.win == win::foreground())), "after a merge: {}", front());
    // Dissolved: only one group left, and nowhere to go.
    commanding::asks(&["groups", "dissolve"])?;
    ensure!(until(|| groups().len() == 1), "not dissolved");
    go(4)?;
    let (code, text) = commanding::cli(&["groups", "last-used"]);
    ensure!(code == 1 && text.contains("no other group"), "a group that is alone: {code} {text}");
    ensure!(win::foreground() == all[4].win, "went somewhere: {}", front());
    Ok(())
}

/// A group on another Space: out of the list, then in it, then gone to.
pub fn over_spaces() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("61")?;
    let [a, b] = [("Alpha", 150), ("Beta", 420)].map(|(n, x)| TestWindow::new(n, (x, 240, 640, 420), &[]));
    let d = TestWindow::new("Delta", (300, 700, 640, 260), &[]);
    let app = started_with("switcher = Ctrl+Alt+F9\n", &[&a, &b])?;
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");
    order(&format!("space {} id {there:x}", a.win.0));
    arrived(&desks, a.win, there)?;
    use_window(&d)?;
    let p = open()?;
    ensure!(p.items.len() == 1 && !p.all, "another Space shows: {p:?}");
    keys(&[VK_SPACE]);
    ensure!(until(|| panel().is_some_and(|p| p.all && p.items.len() == 2)), "every Space: {:?}", panel());
    let p = panel().ok_or("gone")?;
    ensure!(p.items.iter().any(|i| i.group && i.away) && p.chosen().win == d.win, "{p:?}");
    picture("switcher-spaces")?;
    keys(&[VK_TAB]);
    chosen(a.win, "the group of the other Space")?;
    keys(&[VK_RETURN]);
    let on = |id: u128, w: Win| until(|| Layout::read().is_some_and(|l| l.current() == id) && win::foreground() == w);
    ensure!(on(there, a.win), "the group of another Space is not in front: {}", front());
    ensure!(until(|| panel().is_none()), "still there: {:?}", panel());
    // As the user prefers, and by its number from another Space.
    order("set switcher-spaces all");
    let p = open()?;
    ensure!(p.all && p.items[0].win == a.win, "{p:?}");
    ensure!(until(|| panel().is_some_and(|p| p.items.len() == 2)), "a window elsewhere is missing: {:?}", panel());
    let at = panel().and_then(|p| p.items.iter().find(|i| i.win == d.win).map(|i| i.place)).unwrap_or_default();
    click((at.l + at.r) / 2, (at.t + at.b) / 2);
    ensure!(on(desks.home(), d.win), "a window of another Space: {}", front());
    open()?;
    keys(&[b'2'.into()]);
    ensure!(on(there, b.win), "a tab of another Space: {}", front());
    drop((app, a, b, d));
    desks.restore()
}

/// Several screens, of different densities: the switcher opens on the one in use, at its density, and goes from one to the
/// other.
pub fn over_screens() -> Check {
    let all: Vec<Monitor> = Monitor::all().into_iter().map(Monitor::at_rect).collect();
    if all.len() < 2 {
        return skipped("a second screen is needed");
    }
    let on = |m: &Monitor, name: &str, x: i32| TestWindow::new(name, (m.work.l + x, m.work.t + 160, 560, 380), &[]);
    let [a, b] = [("Alpha", 100), ("Beta", 200)].map(|(n, x)| on(&all[0], n, x));
    let d = on(&all[1], "Delta", 120);
    let app = started_with("switcher = Ctrl+Alt+F9\n", &[&a, &b])?;
    let mut widths = Vec::new();
    for (i, w) in [&d, &a, &d].into_iter().enumerate() {
        let m = &all[usize::from(i != 1)];
        use_window(w)?;
        let p = open()?;
        let r = p.win.rect().ok_or("no rectangle")?;
        ensure!(m.work.l <= r.l && r.r <= m.work.r && m.work.t <= r.t && r.b <= m.work.b, "{r:?} not on {:?}", m.work);
        ensure!(p.items.len() == 2, "a window of the other screen is missing: {p:?}");
        let tile = p.items[0].place.w();
        ensure!((tile - scale(208, m.dpi)).abs() <= 2, "a tile of {tile} pixels at {} dpi", m.dpi);
        widths.push((m.dpi, tile));
        // The other one is chosen already: it was used just before. At first, nobody knows which tab that is.
        let to = p.chosen().win;
        ensure!((to == d.win) == (i == 1), "chosen at first: {p:?}");
        keys(&[VK_RETURN]);
        gone(to, "from one screen to the other")?;
    }
    println!("    densities and widths of a tile: {widths:?}");
    // From another screen, the frame of the group did not move.
    ensure!(one()?.aligned() && Monitor::at_rect(one()?.frame).full == all[0].full, "the group moved: {:?}", one()?);
    drop((app, a, b, d));
    Ok(())
}

/// Not a test: pictures of the switcher for the guides, over windows of the bench only.
pub fn pictures() -> Check {
    for theme in ["dark", "light"] {
        let new = |title: &str, r, icon: &str| demo::app(title, r, icon);
        let (wide, side, low) = ((420, 160, 1080, 760), (460, 240, 900, 640), (500, 320, 900, 640));
        let sets = [
            ("Trip", "pink", "star", vec![new("Tickets", side, "icon=14"), new("Hotel", side, "icon=109")]),
            ("Evenings", "orange", "music", vec![new("Volume 2", low, "icon=103"), new("Pictures", low, "icon=108")]),
            (
                "Report",
                "teal",
                "work",
                vec![new("Budget", wide, "icon=165"), new("Draft", wide, "icon=97"), new("Mail", wide, "icon=20")],
            ),
        ];
        let _p = Instance::start();
        order(&format!("set theme {theme}"));
        order("set switcher ctrl+alt+f9");
        for (i, (name, color, icon, wins)) in sets.iter().enumerate() {
            let first = wins[0].win.0;
            order(&format!("group {}", wins.iter().map(|w| w.win.0.to_string()).collect::<Vec<_>>().join(" ")));
            ensure!(until(|| groups().len() == i + 1), "group missing");
            for line in [format!("rename {first} {name}"), format!("look {first} color {color}")] {
                order(&line);
            }
            order(&format!("look {first} icon {icon}"));
            pause(200);
            let g = groups().into_iter().find(|g| g.tabs[0].0 == wins[0].win).ok_or("group missing")?;
            // The windows of the next groups are already there, and cover this one.
            g.active.into_iter().chain(g.bar).for_each(raise);
            let (x, y) = g.tab_point(0)?;
            click(x, y);
            ensure!(until(|| win::foreground() == wins[0].win), "not in front: {}", front());
        }
        open()?;
        // Back to the group in use, the first one.
        keys(&[VK_LEFT]);
        keys(&[VK_DOWN]);
        ensure!(until(|| panel().is_some_and(|p| p.tab >= 0)), "not in the tabs: {:?}", panel());
        picture(&format!("switcher-{theme}"))?;
        keys(&[VK_ESCAPE]);
    }
    Ok(())
}

/// Opened many times: how long it takes, and nothing left behind.
pub fn lasting() -> Check {
    let (s, _d, _e) = five()?;
    let pid = s.app.0.id();
    let turn = || {
        let p = open()?;
        ensure!(until(|| panel().is_some_and(|p| p.images == 3)), "images missing: {:?}", panel());
        keys(&[VK_ESCAPE]);
        gone(s.a.win, "Escape")?;
        Ok::<Panel, String>(p)
    };
    turn()?;
    turn()?;
    let (before, start) = (mission::handles(pid), usage(&[pid]));
    let mut opened = Vec::new();
    for _ in 0..40 {
        opened.push(turn()?.opened);
    }
    let (after, end) = (mission::handles(pid), usage(&[pid]));
    opened.sort_by(f64::total_cmp);
    println!("    opened: median {:.1} ms, slowest {:.1} ms", opened[20], opened[39]);
    println!("    40 times: drawing {} -> {}, windows {} -> {}", before.0, after.0, before.1, after.1);
    println!("    private memory {:.1} -> {:.1} MB", start.1, end.1);
    ensure!(after.0 <= before.0 + 4 && after.1 <= before.1 + 10, "handles left behind");
    let more = (end.1 - start.1) as i32;
    ensure!(more < 3, "memory left behind");
    let quiet = usage(&[pid]).0;
    pause(8000);
    let idle = (usage(&[pid]).0 - quiet) as u32;
    println!("    closed, for 8 s: {idle} ms of processor");
    ensure!(idle < 40, "something runs while the switcher is closed");
    Ok(())
}

// --- Alt+Tab ------------------------------------------------------------------------------------

/// The switcher of Windows is on screen.
fn native() -> bool {
    ["XamlExplorerHostIslandWindow", "MultitaskingViewFrame", "TaskSwitcherWnd"]
        .contains(&win::foreground().class().as_str())
}

/// Holds Alt and presses Tab. Only from a test window: what is chosen afterwards could be a window of the user.
fn alt_tab() {
    only_ours(win::foreground(), "Alt+Tab");
    key_part(VK_MENU, true);
    keys_down_up(VK_TAB);
}

/// Closes whichever switcher is open without going anywhere, and lets Alt go.
fn leave() {
    keys_down_up(VK_ESCAPE);
    pause(80);
    key_part(VK_MENU, false);
}

fn nothing_held() -> Check {
    let held = || keyboard::held_now();
    ensure!(until(|| !held().alt && !held().ctrl && !held().shift), "a key is still held: {:?}", held());
    Ok(())
}

/// Alt+Tab of Windows works from `from`.
fn windows_has_it(from: Win, what: &str) -> Check {
    alt_tab();
    let ok = until(native);
    let ours = panel().is_some();
    leave();
    ensure!(ok && !ours, "{what}: the switcher of Windows did not open");
    ensure!(until(|| win::foreground() == from), "{what}: {}", front());
    nothing_held()
}

/// The option on: open, next, back, release, Escape, tabs. Off: Windows as before.
pub fn alt_tab_taken() -> Check {
    let (s, d, e) = five()?;
    let (a, b) = (s.a.win, s.b.win);
    windows_has_it(a, "off by default")?;
    order("set alt-tab yes");
    pause(150);

    alt_tab();
    ensure!(until(|| panel().is_some_and(|p| p.shown)), "the switcher did not open");
    let p = panel().ok_or("gone")?;
    ensure!(p.hold == "alt" && p.chosen().win == d.win && !native(), "{p:?}");
    ensure!(win::foreground() == a, "the keyboard left the window in use: {}", front());
    println!("    on screen {:.0} ms after the keys, the wait for a short press included", p.opened);
    keys_down_up(VK_TAB);
    chosen(e.win, "Tab again")?;
    key_part(VK_SHIFT, true);
    keys_down_up(VK_TAB);
    key_part(VK_SHIFT, false);
    chosen(d.win, "Shift+Tab")?;
    key_part(VK_MENU, false);
    gone(d.win, "Alt released")?;
    nothing_held()?;

    // A short press goes back without showing anything. Then into the tabs, with the arrows.
    alt_tab();
    key_part(VK_MENU, false);
    gone(a, "a short press")?;
    alt_tab();
    keys_down_up(VK_TAB);
    keys_down_up(VK_TAB);
    chosen(a, "all the way round")?;
    keys_down_up(VK_DOWN);
    keys_down_up(VK_RIGHT);
    chosen(b, "a tab")?;
    key_part(VK_MENU, false);
    gone(b, "a tab with Alt+Tab")?;

    // Escape stays here, and the key that nobody else has is not typed.
    alt_tab();
    ensure!(until(|| panel().is_some_and(|p| p.shown)), "the switcher did not open again");
    keys_down_up(VK_ESCAPE);
    ensure!(until(|| panel().is_none()), "Escape: {:?}", panel());
    key_part(VK_MENU, false);
    gone(b, "Escape with Alt+Tab")?;
    nothing_held()?;
    // The mouse, with Alt still held.
    alt_tab();
    ensure!(until(|| panel().is_some_and(|p| p.shown)), "the switcher did not open");
    let at = panel().ok_or("gone")?.items.iter().find(|i| i.win == e.win).map(|i| i.place).ok_or("no tile")?;
    click((at.l + at.r) / 2, (at.t + at.b) / 2);
    ensure!(until(|| win::foreground() == e.win), "a click: {}", front());
    key_part(VK_MENU, false);
    gone(e.win, "a click with Alt held")?;

    // Keys typed as usual arrive whole, and none of those of the switcher did.
    for w in [&s.a, &s.b, &s.c, &d, &e] {
        let heard = w.heard();
        ensure!(!heard.iter().any(|l| l.starts_with("key")), "typed elsewhere: {heard:?}");
    }
    keys(&[b'A'.into()]);
    keys(&[VK_TAB]);
    ensure!(until(|| e.heard().iter().any(|l| l == "key \t")), "Tab alone does not arrive");

    order("set alt-tab no");
    pause(150);
    windows_has_it(e.win, "given back")
}

/// Not a test of the series: rest and typing with the options off, then on, then off again.
pub fn integration_cost() -> Check {
    let (_s, _d, e) = five()?;
    use_window(&e)?;
    e.heard();
    let pid = reliability::control().owner_ids().0;
    for on in ["no", "yes", "no"] {
        order(&format!("set alt-tab {on}"));
        order(&format!("set taskbar-groups {on}"));
        pause(800);
        let typed = usage(&[pid]).0;
        let mut waits = Vec::new();
        for _ in 0..60 {
            let t = Instant::now();
            keys(&[b'A'.into()]);
            let heard = || e.said.try_recv().is_ok_and(|l| l == "key a");
            while !heard() {
                ensure!(t.elapsed().as_millis() < 500, "a letter was lost");
                std::thread::yield_now();
            }
            waits.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        waits.sort_unstable_by(f64::total_cmp);
        let rest = usage(&[pid]);
        pause(10_000);
        let end = usage(&[pid]);
        println!(
            "    options {on}: a letter typed arrives in {:.2} ms (median of 60, slowest {:.2}), {:.0} ms of processor for them; \
             at rest for 10 s: {:.0} ms, {:.1} MB",
            waits[30],
            waits[59],
            rest.0 - typed,
            end.0 - rest.0,
            end.1
        );
    }
    Ok(())
}

/// An application that changes its title without end, as a terminal at work does: what it costs, and that nothing is drawn
/// while nobody sees the bar. Once it is back, the bar says the last title.
pub fn titles_cost() -> Check {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_SETTEXT};
    const TURNS: u32 = 120;
    let s = trio()?;
    let rename = |title: &str| {
        // By its own procedure: changed from outside with `SetWindowTextW`, a title is not announced by Windows.
        // SAFETY: a window of our own test programs, and a text that lives during the call.
        unsafe { SendMessageW(s.a.win.hwnd(), WM_SETTEXT, 0, win::wide(title).as_ptr() as isize) };
    };
    let drawn = || {
        let all = dump();
        let word = all.split_whitespace().find_map(|w| w.strip_prefix("renders=")?.parse::<u64>().ok());
        word.ok_or_else(|| format!("no count of drawings: {all}"))
    };
    let pid = reliability::control().owner_ids().0;
    let mut seen = Vec::new();
    for hidden in [false, true] {
        if hidden {
            s.a.win.minimize();
            ensure!(until(|| one().is_ok_and(|g| !g.shown) && s.c.win.minimized()), "not minimized: {:?}", one());
            pause(1500);
        }
        let (from, began) = (drawn()?, cycles(pid));
        for i in 0..TURNS {
            rename(&format!("At work {i}"));
            pause(30);
        }
        pause(300);
        let used = (cycles(pid) - began) as f64 / 1e6;
        let times = drawn()? - from;
        let bar = if hidden { "hidden" } else { "shown" };
        println!(
            "    bar {bar}: {TURNS} titles, {times} drawings, {:.2} million cycles for each title",
            used / f64::from(TURNS)
        );
        seen.push(times);
    }
    ensure!(seen[0] > 0, "the titles were not followed");
    ensure!(seen[1] == 0, "{} drawings that nobody could see", seen[1]);
    rename("The last one");
    s.a.win.unminimize();
    ensure!(until(|| one().is_ok_and(|g| g.shown)), "the group is not back: {:?}", one());
    let said = || one().ok().and_then(|g| g.bar).map(Win::title).unwrap_or_default();
    ensure!(until(|| said().contains("The last one")), "the bar says {:?}", said());
    Ok(())
}

/// Where Windows keeps Alt+Tab: an application left alone, a full screen, a TabSpace that does not answer.
pub fn alt_tab_left() -> Check {
    let (s, d, _e) = five()?;
    let a = s.a.win;
    order("set alt-tab yes");
    pause(150);
    alt_tab();
    ensure!(until(|| panel().is_some()), "the switcher did not open");
    leave();
    gone(a, "Escape")?;

    order("set quiet test-window.exe shortcuts");
    pause(200);
    windows_has_it(a, "an application left alone")?;
    order("set quiet test-window.exe corners");
    pause(200);
    use_window(&d)?;
    set_fullscreen(&d, true);
    ensure!(until(|| d.win.fullscreen()), "not in full screen");
    windows_has_it(d.win, "a full screen")?;
    set_fullscreen(&d, false);
    ensure!(until(|| !d.win.fullscreen()), "still in full screen");

    // The thread that shows the switcher is stopped, as if it were stuck. The one of the keyboard still runs.
    let tid = reliability::control().owner_ids().1;
    // SAFETY: thread of the TabSpace of this test, resumed below.
    let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, tid) };
    ensure!(!thread.is_null(), "thread not opened");
    // SAFETY: valid handle.
    unsafe { SuspendThread(thread) };
    only_ours(d.win, "Alt+Tab");
    key_part(VK_MENU, true);
    keys_down_up(VK_TAB);
    pause(700);
    // Nobody answered the first one: the second one is for Windows.
    keys_down_up(VK_TAB);
    let ok = until(native);
    leave();
    // SAFETY: same handle, stopped once.
    unsafe { ResumeThread(thread) };
    ensure!(ok, "Alt+Tab is dead while TabSpace is stuck: {}", front());
    nothing_held()?;
    ensure!(
        until(|| panel().is_none() && win::foreground() == d.win),
        "once it answers again: {}, {:?}",
        front(),
        panel()
    );
    alt_tab();
    ensure!(until(|| panel().is_some()), "Alt+Tab did not come back");
    leave();
    gone(d.win, "Escape at the end")
}

/// TabSpace is killed in the middle of Alt+Tab: no key stays held, Windows has Alt+Tab back, the windows too.
pub fn alt_tab_crash() -> Check {
    let (mut s, _d, _e) = five()?;
    order("set alt-tab yes");
    pause(150);
    alt_tab();
    ensure!(until(|| panel().is_some_and(|p| p.shown)), "the switcher did not open");
    s.app.0.kill().map_err(|e| e.to_string())?;
    let back = || [&s.a, &s.b, &s.c].iter().all(|w| w.win.rect() == Some(w.start));
    ensure!(until(back), "the windows did not come back");
    // Alt is still held by the user: the next Tab is for Windows.
    keys_down_up(VK_TAB);
    let ok = until(native);
    leave();
    ensure!(ok, "Alt+Tab is dead after the end of TabSpace: {}", front());
    nothing_held()?;
    ensure!(until(|| win::foreground().class().starts_with("TabSpaceTest")), "{}", front());
    let _ = s.a.heard();
    use_window(&s.a)?;
    keys(&[b'A'.into()]);
    ensure!(until(|| s.a.heard().iter().any(|l| l == "key a")), "the keyboard does not work");
    windows_has_it(s.a.win, "after the end of TabSpace")
}
