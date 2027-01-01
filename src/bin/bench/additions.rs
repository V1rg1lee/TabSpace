//! Graphical checks of settings and the actions reached from the sidebar.
use super::commanding::{asks, write};
use super::movement::camera::Camera;
use super::splitting::hover_menu;
use super::workspaces::{find, items, manager, titled};
use super::*;
use tabspace::model::{
    bar::{BarSize, Caption},
    bar_theme::SavedTheme,
    settings::Settings,
    zones::Layout,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F, VK_RETURN};

fn saved() -> Option<Settings> {
    Some(Settings::parse(&fs::read_to_string(state_dir().join("settings.txt")).ok()?))
}

fn selected(label: &str) -> bool {
    dump().lines().any(|l| l.strip_prefix("selected ") == Some(label))
}

fn page(title: &str) -> Check {
    ensure!(
        until(|| titled(title)),
        "page {title:?} missing: {:?}",
        dump().lines().find(|l| l.starts_with("manager "))
    );
    Ok(())
}

fn open() -> Result<Win, String> {
    asks(&["command", "run", "settings.open"])?;
    page("General")?;
    let w = manager().ok_or("no settings window")?;
    ensure!(w.visible() && w.owner_ids().0 == reliability::control().owner_ids().0, "wrong settings window");
    shortcuts::take_keyboard()?;
    Ok(w)
}

fn close() -> Check {
    ensure!(Some(win::foreground()) == manager(), "settings lost focus");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| manager().is_none()), "settings stayed open");
    Ok(())
}

fn hit(w: Win, x: i32, y: i32) -> Check {
    // SAFETY: the screen point is passed by value.
    let at = || Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) });
    ensure!(until(|| at() == w), "expected {w:?} at {x},{y}, got {:?}", at());
    click(x, y);
    Ok(())
}

fn press_item(label: &str) -> Check {
    let r = find(label)?.r;
    hit(manager().ok_or("no settings window")?, r.l + r.w() / 2, r.t + r.h() / 2)
}

fn visit(label: &str) -> Check {
    press_item(label)?;
    page(label)?;
    ensure!(selected(label), "sidebar did not select {label}");
    Ok(())
}

pub fn settings() -> Check {
    let s = trio()?;
    let first = steady()?;
    let w = open()?;
    keys(&[VK_CONTROL, VK_F]);
    page("Search settings")?;
    write("compact");
    ensure!(until(|| items().iter().any(|i| i.focus && i.text == "Appearance")), "search did not focus Appearance");
    keys(&[VK_RETURN]);
    page("Appearance")?;
    ensure!(manager() == Some(w) && selected("Appearance"), "wrong navigation target");
    let a = find("PowerShell")?.r;
    let b = find("Paint")?.r;
    ensure!(a.t == b.t && a.r <= b.l, "preview should start horizontal");
    press_item("Paint")?;
    ensure!(until(|| selected("Paint")), "sample tab not selected");
    ensure!(one()?.active == Some(s.a.win), "preview changed the real active tab");
    press_item("On the left")?;
    ensure!(
        until(|| selected("On the left") && one().is_ok_and(|g| g.stance.side == Side::Left)),
        "bar did not move to the left"
    );
    let a = find("PowerShell")?.r;
    let b = find("Paint")?.r;
    ensure!(a.l == b.l && a.b <= b.t, "preview did not switch to a column");
    shortcuts::reach("Icons only")?;
    ensure!(
        until(|| selected("Icons only") && saved().is_some_and(|s| s.side == Side::Left && s.bar == BarSize::Icons)),
        "appearance was not saved"
    );
    close()?;
    let changed = steady()?;
    ensure!(
        changed.stance.side == Side::Left && changed.stance.size == BarSize::Icons && changed.strip().w() < a.w(),
        "icon column not applied"
    );
    open()?;
    visit("Appearance")?;
    ensure!(selected("Icons only") && selected("On the left"), "choices lost on reopening");
    // The last row may be below the viewport after reopening.
    shortcuts::focus_item("Reset tab appearance")?;
    press_item("Reset tab appearance")?;
    ensure!(until(|| selected("Normal") && selected("On top")), "default cards not selected");
    close()?;
    let reset = steady()?;
    ensure!(
        reset.stance == first.stance && reset.frame.close_to(first.frame, 1),
        "reset lost original appearance or bounds"
    );
    Ok(())
}

pub fn layouts() -> Check {
    let s = trio()?;
    ensure!(order("set snap-picker tabspace"), "picker preference");
    open()?;
    visit("Appearance")?;
    shortcuts::reach("Custom layouts")?;
    page("Custom layouts")?;
    press_item("New layout")?;
    page("Layout 1")?;
    let r = find("Zone 1")?.r;
    hit(manager().ok_or("no editor")?, r.l + r.w() * 40 / 100, r.t + r.h() / 2)?;
    let second = find("Zone 2")?.r;
    ensure!((second.l - r.l - r.w() * 40 / 100).abs() <= 2, "wrong vertical cut");
    press_item("Split horizontally")?;
    ensure!(until(|| selected("Split horizontally")), "did not change split direction");
    press_item("Zone 2")?;
    let third = find("Zone 3")?.r;
    ensure!(third.l == second.l && (third.t - second.t - second.h() / 2).abs() <= 1, "wrong horizontal cut");
    press_item("Undo last cut")?;
    ensure!(until(|| items().iter().all(|i| i.text != "Zone 3")), "undo left the third zone");
    press_item("Zone 2")?;
    find("Zone 3")?;
    press_item("Save layout")?;
    page("Custom layouts")?;
    let mut expected = Layout::default();
    ensure!(expected.split(0, true, 40) && expected.split(1, false, 50), "invalid fixture");
    ensure!(
        until(|| saved().is_some_and(|v| !v.native_snap && v.layouts == [expected.clone()])),
        "layout lost on save"
    );
    press_item("Layout 1")?;
    page("Layout 1")?;
    press_item("Start over")?;
    ensure!(until(|| items().iter().all(|i| i.text != "Zone 2")), "draft not cleared");
    press_item("Cancel")?;
    page("Custom layouts")?;
    ensure!(items().iter().any(|i| i.text == "Zone 3"), "cancel changed saved layout");
    keys(&[VK_ESCAPE]);
    page("Appearance")?;
    close()?;
    let g = steady()?;
    let (_, r) = g.layout().caption.into_iter().find(|(k, _)| *k == Caption::Maximize).ok_or("no maximize button")?;
    move_to(r.l + r.w() / 2, r.t + r.h() / 2);
    let samples = || {
        dump()
            .lines()
            .filter_map(|l| {
                let mut words = l.strip_prefix("snap ")?.split_whitespace();
                Some((Win(words.next()?.parse().ok()?), rect(words.next()?), words.next()? == "true"))
            })
            .collect::<Vec<_>>()
    };
    ensure!(until(|| samples().len() >= 3), "custom picker did not open");
    let areas = samples();
    let (popup, zone, enabled) = areas[2];
    ensure!(
        enabled && popup.owner_ids().0 == s.app.0.id() && popup.class() == "TabSpaceSnap",
        "wrong picker or zone disabled"
    );
    ensure!(
        areas[0].1.r == zone.l && areas[1].1.b == zone.t && areas[1].1.l == zone.l,
        "custom layout not shown first"
    );
    let work = Monitor::at_rect(g.frame).work;
    let target = Rect::new(work.l + work.w() * 40 / 100, work.t + work.h() / 2, work.r, work.b);
    hit(popup, zone.l + zone.w() / 2, zone.t + zone.h() / 2)?;
    ensure!(until(|| !popup.exists()), "picker stayed open");
    let after = steady()?;
    ensure!(
        after.stance.edge(after.dpi()).outer(after.frame).close_to(target, 1) && after.active == g.active,
        "wrong snap target: {after:?}, expected {target:?}"
    );
    Ok(())
}

pub fn themes() -> Check {
    let s = trio()?;
    let sample = include_str!("../../../docs/Blue-Hour.tabspace-theme");
    let expected = SavedTheme::from_file(sample).ok_or("bad example theme")?;
    let input = state_dir().join("import.tabspace-theme");
    let output = state_dir().join("export.tabspace-theme");
    fs::write(&input, sample).map_err(|e| e.to_string())?;
    let pixel = || -> Result<u32, String> {
        let g = one()?;
        let (x, y) = g.empty_point()?;
        // SAFETY: only sample a pixel on our own group's bar.
        let w = Win::from_hwnd(unsafe { WindowFromPoint(POINT { x, y }) });
        ensure!(Some(w) == g.bar && w.owner_ids().0 == s.app.0.id(), "bar covered");
        let p = compare::pixel(x, y);
        ensure!(p != u32::MAX, "unreadable pixel");
        Ok(p)
    };
    let before = pixel()?;
    open()?;
    visit("Tab bar themes")?;
    press_item("Import…")?;
    page("Theme editor")?;
    find("Blue Hour")?;
    for label in [
        "Gradient start",
        "Gradient middle",
        "Gradient end",
        "Active tab",
        "Tab under the pointer",
        "Active text",
        "Inactive text",
        "Accent",
    ] {
        find(label)?;
    }
    press_item("Cancel")?;
    page("Tab bar themes")?;
    ensure!(!items().iter().any(|i| i.text == "Blue Hour"), "cancel installed the draft");
    press_item("Import…")?;
    page("Theme editor")?;
    press_item("Save and apply")?;
    page("Tab bar themes")?;
    ensure!(
        until(|| selected("Blue Hour")
            && saved().is_some_and(|s| s.palette == Some(expected.palette) && s.saved_themes == [expected.clone()])),
        "palette not installed"
    );
    press_item("Export…")?;
    ensure!(
        until(|| fs::read_to_string(&output).ok().and_then(|t| SavedTheme::from_file(&t)) == Some(expected.clone())),
        "export changed the theme"
    );
    close()?;
    ensure!(until(|| pixel().is_ok_and(|p| p != before)), "theme did not change the actual bar");
    open()?;
    visit("Tab bar themes")?;
    press_item("Follow app")?;
    ensure!(
        until(|| selected("Follow app") && saved().is_some_and(|s| s.palette.is_none() && s.saved_themes.len() == 1)),
        "default did not preserve the library"
    );
    close()?;
    ensure!(until(|| pixel() == Ok(before)), "default appearance was not restored");
    Ok(())
}

/// Shade below a window in front of `back`: how much darker each line gets, from the edge outwards.
fn shade(under: Rect, back: Win) -> Result<Vec<i32>, String> {
    const DEPTH: i32 = 70;
    let x = (under.l + under.r) / 2;
    let area = Rect::new(x, under.b + 1, x + 8, under.b + 1 + DEPTH);
    let all = back.visible_rect().ok_or("no backdrop")?;
    ensure!(all.covers(area), "the backdrop {all:?} is too small for {area:?}");
    let shot = Camera::still(under, area)?;
    let light = |p: u32| ((p >> 16 & 0xff) + (p >> 8 & 0xff) + (p & 0xff)) as i32 / 3;
    let lines: Vec<i32> = shot.pixels.chunks(8).map(|l| l.iter().map(|&p| light(p)).sum::<i32>() / 8).collect();
    let plain = *lines.last().ok_or("empty picture")?;
    Ok(lines.iter().map(|l| (plain - l).max(0)).collect())
}

/// Measures the shade of a group against the one of a single window: those behind add theirs (docs/BENCHMARKS.md).
///
/// It only says what is seen, no limit is asserted: every known way to remove it changes windows of other programs.
pub fn shadow() -> Check {
    const TABS: usize = 10;
    let back = TestWindow::new("Backdrop", (60, 60, 1100, 800), &[]);
    let all: Vec<TestWindow> =
        (0..TABS).map(|i| TestWindow::new(&format!("Sheet {i}"), (260, 240, 640, 360), &[])).collect();
    // One window alone first: the others wait elsewhere, on the same screen.
    for w in &all[1..] {
        w.win.minimize();
    }
    ensure!(until(|| all[1..].iter().all(|w| w.win.minimized())), "windows not minimized");
    pause(500);
    let alone = shade(all[0].win.visible_rect().ok_or("no window")?, back.win)?;
    let _app = Instance::start();
    let list: Vec<String> = all.iter().map(|w| w.win.0.to_string()).collect();
    order(&format!("group {}", list.join(" ")));
    let g = steady()?;
    ensure!(g.tabs.len() == TABS, "{} tabs", g.tabs.len());
    pause(800);
    let group = shade(steady()?.frame, back.win)?;
    let sum = |l: &[i32]| l.iter().sum::<i32>();
    println!("  shade of one window {} {alone:?}", sum(&alone));
    println!("  shade of {TABS} tabs {} {group:?}", sum(&group));
    ensure!(sum(&alone) > 0, "one window has no shade: nothing to compare");
    Ok(())
}

/// Picture of the only group, if pictures are asked for.
fn photo(name: &str) -> Check {
    if env::var_os("BENCH_SHOTS").is_none() {
        return Ok(());
    }
    pause(400);
    // The group only: what is around it belongs to the user.
    demo::shot(name, one()?.frame)
}

/// Opens the menu of the only group with its button on the bar.
fn open_group_menu() -> Check {
    let g = one()?;
    let (bar, r) = (g.bar.ok_or("no bar")?, g.layout().menu.ok_or("no menu button")?);
    hit(bar, r.l + r.w() / 2, r.t + r.h() / 2)
}

/// The visible button of a group: its windows leave it, and stay open.
pub fn group_menu() -> Check {
    let s = trio()?;
    let all = [s.a.win, s.b.win, s.c.win];
    open_group_menu()?;
    hover_menu(&s.app, "Detach this window")?;
    photo("group-menu")?;
    keys(&[VK_RETURN]);
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "the active window did not leave");
    steady()?;
    open_group_menu()?;
    hover_menu(&s.app, "Dissolve the group")?;
    keys(&[VK_RETURN]);
    ensure!(until(|| groups().is_empty()), "the group is still there");
    ensure!(all.iter().all(|w| w.exists() && w.visible()), "a window was lost");
    Ok(())
}

/// Everything dissolved at once: nothing comes back at the next start, unless it is asked for before.
pub fn fresh_start() -> Check {
    let all: Vec<TestWindow> =
        (0..4).map(|i| TestWindow::new(&format!("Sheet {i}"), (120 + 60 * i, 200 + 30 * i, 640, 400), &[])).collect();
    let app = Instance::start();
    for pair in all.chunks(2) {
        order(&format!("group {} {}", pair[0].win.0, pair[1].win.0));
    }
    let count = |n: usize| until(|| groups().len() == n);
    ensure!(count(2), "two groups expected, got {}", groups().len());
    asks(&["command", "run", "groups.dissolve-all"])?;
    ensure!(count(0), "{} groups left", groups().len());
    asks(&["command", "run", "groups.restore-dissolved"])?;
    ensure!(count(2), "only {} groups came back", groups().len());
    asks(&["command", "run", "groups.dissolve-all"])?;
    ensure!(count(0), "{} groups left", groups().len());
    drop(app);
    let _app = Instance::again();
    pause(1500);
    ensure!(groups().is_empty(), "a dissolved group came back: {}", groups().len());
    ensure!(all.iter().all(|w| w.win.exists() && w.win.visible()), "a window was lost");
    Ok(())
}

/// New groups put the windows of an application side by side, unless the user wants the order of the choice.
pub fn new_order() -> Check {
    let other = workspaces::program("sheets");
    let at = |i: i32| (120 + 60 * i, 200 + 30 * i, 640, 400);
    let a = TestWindow::new("Alpha", at(0), &[]);
    let b = TestWindow::with(&other, "Sheet", at(1), &[]);
    let c = TestWindow::new("Gamma", at(2), &[]);
    let _app = Instance::start();
    let chosen = format!("group {} {} {}", a.win.0, b.win.0, c.win.0);
    let tabs = || Ok::<_, String>(steady()?.tabs.iter().map(|t| t.0).collect::<Vec<Win>>());
    order(&chosen);
    ensure!(tabs()? == [a.win, c.win, b.win], "not side by side: {:?}", tabs()?);
    asks(&["command", "run", "groups.dissolve-all"])?;
    ensure!(until(|| groups().is_empty()), "the group is still there");
    open()?;
    visit("Groups")?;
    press_item("In a new group, put the windows of each application side by side")?;
    ensure!(until(|| saved().is_some_and(|s| !s.sort_new)), "the choice was not saved");
    close()?;
    order(&chosen);
    ensure!(tabs()? == [a.win, b.win, c.win], "the order of the choice was lost: {:?}", tabs()?);
    Ok(())
}

/// An instance that shows its tips: the others keep quiet, for the scenarios that click.
fn talkative() -> Instance {
    let p = Instance(
        Command::new(exe("tabspace.exe")).env("TABSPACE_TIPS", "1").spawn().expect("tabspace.exe next to bench.exe"),
    );
    until(|| order("dump nul"));
    p
}

/// Button of the tip on screen: its window, and where it is.
fn tip(name: &str, answer: &str) -> Option<(Win, Rect)> {
    dump().lines().find_map(|l| {
        let w: Vec<&str> = l.strip_prefix("tip ")?.split(' ').collect();
        let [win, n, a, r] = w.as_slice() else { return None };
        let v: Vec<i32> = r.split(',').filter_map(|v| v.parse().ok()).collect();
        (*n == name && *a == answer).then_some((Win(win.parse().ok()?), Rect::new(v[0], v[1], v[2], v[3])))
    })
}

fn answer(name: &str, answer: &str) -> Check {
    ensure!(until(|| tip(name, answer).is_some()), "tip {name} missing");
    let front = win::foreground();
    let (w, r) = tip(name, answer).ok_or("tip lost")?;
    hit(w, r.l + r.w() / 2, r.t + r.h() / 2)?;
    ensure!(until(|| !w.exists()), "tip {name} stayed");
    ensure!(win::foreground() == front, "the tip took the keyboard");
    Ok(())
}

/// The first group explains itself once, and groups that come back by themselves can be undone.
pub fn tips() -> Check {
    drop(Instance::start());
    let app = talkative();
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let chosen = format!("group {} {}", a.win.0, b.win.0);
    order(&chosen);
    steady()?;
    ensure!(until(|| tip("Group", "Understood").is_some()), "no tip for the first group");
    photo("tip-group")?;
    answer("Group", "Understood")?;
    order(&format!("dissolve {}", a.win.0));
    ensure!(until(|| groups().is_empty()), "the group is still there");
    order(&chosen);
    steady()?;
    pause(600);
    ensure!(!dump().lines().any(|l| l.starts_with("tip ")), "the same tip twice");
    drop(app);
    let _app = talkative();
    ensure!(until(|| groups().len() == 1), "the group did not come back");
    steady()?;
    photo("tip-restored")?;
    answer("Restored", "DissolveAll")?;
    ensure!(until(|| groups().is_empty()), "the group is still there");
    ensure!(a.win.visible() && b.win.visible(), "a window was lost");
    Ok(())
}
