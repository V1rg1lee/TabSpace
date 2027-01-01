//! Graphical checks of settings and the actions reached from the sidebar.
use super::commanding::{asks, write};
use super::dragging::Hold;
use super::movement::camera::Camera;
use super::reliability::snap_with;
use super::splitting::hover_menu;
use super::workspaces::{find, items, manager, press_on, step_aside, titled};
use super::*;
use tabspace::model::{
    bar::{BarSize, Caption},
    bar_theme::SavedTheme,
    settings::Settings,
    zones::Layout,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F, VK_NEXT, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP, WM_ENDSESSION, WM_QUERYENDSESSION};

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

/// The page says what Windows says, keeps up with it, and stays where it was scrolled.
pub fn resources() -> Check {
    let value = |name: &str| -> Result<String, String> {
        let detail = items().into_iter().find(|i| i.text == name).ok_or_else(|| format!("no line {name:?}"))?.detail;
        Ok(detail.rsplit("| ").next().unwrap_or_default().to_owned())
    };
    // In tenths of the unit shown.
    let tenths = |v: f64| (v * 10.0).round() as i64;
    let number = |name: &str| -> Result<i64, String> {
        let v = value(name)?;
        let figure = v.split([' ', '%']).next().unwrap_or_default();
        figure.parse().map(tenths).map_err(|_| format!("{name}: {v:?} is not a figure"))
    };
    let s = trio()?;
    let control = reliability::control().owner_ids().0;
    for theme in ["light", "dark"] {
        order(&format!("set theme {theme}"));
        open()?;
        visit("About")?;
        press_item("Resources")?;
        page("Resources")?;
        ensure!(until(|| value("Processor now").is_ok_and(|v| v.ends_with('%'))), "{:?}", value("Processor now"));
        let shown = number("Private memory")?;
        let windows = tenths(compare::usage(&[control]).1);
        // The other process is counted with this one: a little more than what Windows says of this one alone.
        let guardian = number("Crash protection")?;
        ensure!(guardian > 0, "the other process is not counted");
        ensure!(
            (shown - windows - guardian).abs() < 15,
            "{shown} tenths of MB shown, Windows says {windows} + {guardian}"
        );
        let names = [
            "Images",
            "Working data",
            "Room kept ready",
            "Programs and libraries",
            "Thread stacks",
            "Crash protection",
            "Other",
        ];
        let sum = names.iter().map(|n| number(n)).sum::<Result<i64, _>>()?;
        // Nothing is counted twice: a part of the memory of a program is never explained.
        ensure!(number("Other")? > 0, "the parts take all: one of them is too large");
        ensure!((sum - number("Private memory")?).abs() < 10, "the parts make {sum} tenths of MB, not {shown}");
        ensure!((value("Groups")?, value("Tabs")?) == ("1".into(), "3".into()), "{:?} groups", value("Groups"));
        println!(
            "    {theme}: {}, processor {} then {} since the start",
            value("Private memory")?,
            value("Processor now")?,
            value("Processor since the start")?
        );
        let photo = |name: &str| match manager().and_then(|w| w.rect()).filter(|_| env::var_os("BENCH_SHOTS").is_some())
        {
            Some(r) => demo::shot(&format!("resources-{theme}-{name}"), r),
            None => Ok(()),
        };
        photo("top")?;
        keys(&[VK_NEXT]);
        let scroll = || dump().lines().find_map(|l| l.split_once("scroll=")?.1.split(' ').next()?.parse::<i32>().ok());
        ensure!(until(|| scroll().is_some_and(|v| v > 0)), "the page does not scroll: {:?}", scroll());
        let before = scroll();
        photo("bottom")?;
        pause(2500);
        ensure!(scroll() == before, "the figures brought the page back: {before:?} then {:?}", scroll());
        keys(&[VK_ESCAPE]);
        page("About")?;
        close()?;
    }
    drop(s);
    // To look at the page in other languages.
    if env::var_os("BENCH_SHOTS").is_some() {
        for language in ["ar", "de", "ja"] {
            resources_in(language)?;
        }
    }
    Ok(())
}

fn resources_in(language: &str) -> Check {
    reliability::write_settings(|s| s.language = language.into());
    let texts = fs::read_to_string(format!("locales/{language}.lang")).map_err(|e| e.to_string())?;
    let text = |key: &str| {
        let line = texts.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(" = "));
        line.map(str::to_owned).ok_or_else(|| format!("{language}: no {key}"))
    };
    let app = Instance::again();
    asks(&["settings", "open"])?;
    ensure!(until(|| manager().is_some_and(Win::visible)), "{language}: no settings");
    // By the search, from the keyboard.
    shortcuts::take_keyboard()?;
    let title = text("resources.title")?;
    keys(&[VK_CONTROL, VK_F]);
    page(&text("preferences.search")?)?;
    write(&title);
    ensure!(until(|| items().iter().any(|i| i.focus && i.text == title)), "{language}: the search does not find it");
    keys(&[VK_RETURN]);
    page(&title)?;
    pause(1300);
    demo::shot(&format!("resources-{language}"), manager().and_then(|w| w.rect()).ok_or("page lost")?)?;
    drop(app);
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
pub fn photo(name: &str) -> Check {
    if env::var_os("BENCH_SHOTS").is_none() {
        return Ok(());
    }
    pause(400);
    // The group only: what is around it belongs to the user.
    let g = one()?;
    demo::shot(name, g.bar.and_then(|b| b.rect()).map_or(g.frame, |bar| g.frame.with(bar)))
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

/// Presses a button of a tip that may open something.
fn push(name: &str, answer: &str) -> Check {
    ensure!(until(|| tip(name, answer).is_some()), "{name}: no button {answer}: {:?}", said());
    let w = tip(name, answer).ok_or("tip lost")?.0;
    let r = w.rect().ok_or("tip lost")?;
    let work = Monitor::at_rect(r).work;
    ensure!(work.contains(r.l, r.t) && work.contains(r.r - 1, r.b - 1), "{name}: out of the screen: {r:?}");
    if env::var_os("BENCH_SHOTS").is_some() {
        demo::shot(name, w.rect().ok_or("tip lost")?)?;
    }
    // Drawn again since, it may be elsewhere.
    step_aside(w);
    let (w, r) = tip(name, answer).ok_or("tip lost")?;
    hit(w, r.l + r.w() / 2, r.t + r.h() / 2)
}

fn said() -> Vec<String> {
    dump().lines().filter(|l| l.starts_with("tip ")).map(str::to_owned).collect()
}

/// The tour came to this step. What changes right after a tip appears is not taken for an answer: a user reads first.
fn at_step(name: &str) -> Check {
    ensure!(until(|| said().iter().any(|l| l.contains(&format!(" Tour-{name} ")))), "not at {name}: {:?}", said());
    pause(900);
    Ok(())
}

/// The very first start says how to begin, once. The tour goes through each feature with the gestures of a user, or with its
/// own buttons, and can be stopped and asked for again.
pub fn tour() -> Check {
    drop(Instance::start());
    for f in ["diagnostic.log", "diagnostic.1.log", "groups.txt"] {
        let _ = fs::remove_file(state_dir().join(f));
    }
    // To look at the tips in another language: BENCH_TOUR=de.
    let language = env::var("BENCH_TOUR").unwrap_or_default();
    if !language.is_empty() {
        reliability::write_settings(|s| s.language = language.clone());
    }
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (900, 330, 560, 380), &[]);
    let app = talkative();
    push("Welcome", "MakeGroup")?;
    ensure!(until(|| win::foreground().class() == "TabSpacePicker"), "no list of windows: {}", front());
    keys(&[VK_ESCAPE]);
    drop(app);
    let app = talkative();
    pause(500);
    ensure!(said().is_empty(), "welcomed twice: {:?}", said());

    asks(&["application", "tour"])?;
    at_step("Group")?;
    photo_of("Tour-Group")?;
    order(&format!("group {} {}", a.win.0, b.win.0));
    at_step("Switch")?;
    photo_of("Tour-Switch")?;
    let g = steady()?;
    let other = g.tabs.iter().position(|t| Some(t.0) != g.active).ok_or("no other tab")?;
    let (x, y) = g.tab_point(other)?;
    click(x, y);
    at_step("Move")?;
    photo_of("Tour-Move")?;
    let mut h = Hold::on(steady()?.empty_point()?);
    h.by(40, 30, 8);
    h.rest();
    at_step("Windows")?;
    photo_of("Tour-Windows")?;
    order(&format!("add {} {}", a.win.0, c.win.0));
    at_step("Menu")?;
    photo_of("Tour-Menu")?;
    open_group_menu()?;
    pause(300);
    keys(&[VK_ESCAPE]);
    at_step("Split")?;
    push("Tour-Split", "Show")?;
    ensure!(until(|| one().is_ok_and(|g| g.split.is_some())), "not split");
    let listed = |what: &str| dump().lines().any(|l| l.starts_with(what));
    for (step, opens) in [("Switcher", "switcher "), ("MissionControl", "overview "), ("Palette", "palette ")] {
        at_step(step)?;
        push(&format!("Tour-{step}"), "Show")?;
        ensure!(until(|| listed(opens)), "{step}: nothing opened");
        pause(300);
        ensure!(said().is_empty(), "{step}: the tip covers what it shows: {:?}", said());
        keys(&[VK_ESCAPE]);
        ensure!(until(|| !listed(opens)), "{step}: still open");
    }
    at_step("Workspaces")?;
    push("Tour-Workspaces", "Show")?;
    ensure!(until(|| manager().is_some_and(Win::visible)), "no list of workspaces");
    keys(&[VK_ESCAPE]);
    at_step("WayOut")?;
    push("Tour-WayOut", "Next")?;
    ensure!(until(|| said().is_empty()), "the tour does not end: {:?}", said());

    // Asked for again from the settings, with a group already there, then stopped.
    asks(&["settings", "open"])?;
    ensure!(until(|| manager().is_some_and(Win::visible)), "no settings");
    if language.is_empty() {
        press_on("Take the tour")?;
        ensure!(until(|| manager().is_none_or(|m| !m.visible())), "the settings stay open");
    } else {
        asks(&["application", "tour"])?;
    }
    at_step("Switch")?;
    push("Tour-Switch", "Next")?;
    at_step("Move")?;
    push("Tour-Move", "Stop")?;
    ensure!(until(|| said().is_empty()), "the tour does not stop: {:?}", said());
    ensure!([&a, &b, &c].iter().all(|w| w.win.exists() && w.win.visible()), "a window was lost");
    drop(app);
    Ok(())
}

fn photo_of(name: &str) -> Check {
    match tip(name, "Next").and_then(|t| t.0.rect()).filter(|_| env::var_os("BENCH_SHOTS").is_some()) {
        Some(r) => demo::shot(name, r),
        None => Ok(()),
    }
}

/// Runs `check` with a single shadow around groups, or without.
fn with_one_shadow<T>(on: bool, check: impl FnOnce() -> T) -> T {
    let before = env::var_os("BENCH_ONE_SHADOW");
    // SAFETY: only one thread of the bench reads the environment; read by this bench only.
    unsafe { env::set_var("BENCH_ONE_SHADOW", if on { "1" } else { "0" }) };
    let r = check();
    // SAFETY: idem.
    unsafe {
        match before {
            Some(v) => env::set_var("BENCH_ONE_SHADOW", v),
            None => env::remove_var("BENCH_ONE_SHADOW"),
        }
    }
    r
}

/// The shown tab is the only one on the screens, whichever way it was chosen, and each window comes back.
pub fn one_shadow() -> Check {
    with_one_shadow(true, || {
        let s = trio()?;
        let all = [s.a.win, s.b.win, s.c.win];
        for i in [1, 2, 0, 2, 1, 0] {
            let (x, y) = one()?.tab_point(i)?;
            click(x, y);
            ensure!(until(|| win::foreground() == all[i]), "tab {i} not activated ({})", front());
            let g = steady()?;
            ensure!(g.active == Some(all[i]), "tab {i} is not the active one: {g:?}");
        }
        // As the taskbar or Alt+Tab do: TabSpace learns it afterwards.
        for w in [s.b.win, s.c.win, s.a.win] {
            keys(&[VK_MENU]);
            keys(&[VK_MENU]);
            w.activate();
            ensure!(until(|| win::foreground() == w), "window not activated ({})", front());
            let g = steady()?;
            ensure!(g.active == Some(w), "the group did not follow: {g:?}");
        }
        // Moved and resized by its border, the group takes those that wait with it.
        let before = one()?.frame;
        let side = (before.r - 1, (before.t + before.b) / 2);
        drag(side, (side.0 + 80, side.1), 16);
        let after = steady()?.frame;
        ensure!(after.w() > before.w() && after.h() == before.h(), "not resized: {before:?} {after:?}");
        // Maximized, no shadow shows: all are behind the active one.
        asks(&["command", "run", "windows.toggle-maximized"])?;
        ensure!(until(|| one().is_ok_and(|g| g.max)), "not maximized");
        steady()?;
        asks(&["command", "run", "windows.toggle-maximized"])?;
        ensure!(until(|| one().is_ok_and(|g| !g.max)), "still maximized");
        ensure!(steady()?.frame.close_to(after, 1), "another frame: {:?}", one()?.frame);
        // Minimized and restored: nobody is left outside.
        asks(&["command", "run", "windows.minimize-group"])?;
        ensure!(until(|| all.iter().all(|w| w.minimized())), "not minimized");
        pause(500);
        let places: Vec<Rect> = all.iter().filter_map(|w| w.snapshot()).map(|e| e.normal).collect();
        ensure!(places.len() == 3 && places.iter().all(|&r| Monitor::shows(r)), "minimized outside: {places:?}");
        s.a.win.show_async(SW_RESTORE);
        ensure!(until(|| one().is_ok_and(|g| !g.min)), "not restored");
        steady()?;
        // Taken out while it waits, and the option turned off.
        order(&format!("detach {}", s.c.win.0));
        ensure!(until(|| s.c.win.visible_rect().is_some_and(Monitor::shows)), "the detached window stayed outside");
        let back = || s.b.win.visible_rect() == s.a.win.visible_rect();
        ensure!(!back(), "two windows on screen before the change");
        order("set one-shadow no");
        ensure!(until(back), "the option is off, and the tab is still outside: {:?}", s.b.win.visible_rect());
        order("set one-shadow yes");
        ensure!(until(|| !s.b.win.visible_rect().is_some_and(Monitor::shows)), "the option does nothing");
        order(&format!("dissolve {}", s.a.win.0));
        ensure!(until(|| all.iter().all(|w| w.visible_rect().is_some_and(Monitor::shows))), "a window stayed outside");
        Ok(())
    })
}

type Size = (i32, i32);

fn size(r: Rect) -> Size {
    (r.w(), r.h())
}

/// The group has the size of tab `w`, `want`, with its corner at `corner`, and no other tab is on a screen.
fn shaped(w: Win, want: Size, corner: (i32, i32)) -> Result<GroupView, String> {
    let fits = |g: &GroupView| {
        let f = g.frame;
        g.active == Some(w)
            && ((f.w() - want.0).abs() <= 1 && (f.h() - want.1).abs() <= 1)
            && ((f.l - corner.0).abs() <= 1 && (f.t - corner.1).abs() <= 1)
            && g.tabs.iter().all(|t| if t.0 == w { t.1.close_to(f, 1) } else { !Monitor::shows(t.1) })
    };
    ensure!(until(|| one().is_ok_and(|g| fits(&g))), "wanted {want:?} at {corner:?} for {w:?}: {:?}", one()?);
    pause(400);
    let g = one()?;
    ensure!(fits(&g), "it does not stay so, wanted {want:?} at {corner:?} for {w:?}: {g:?}");
    bar_ok(&g)?;
    Ok(g)
}

fn pick_tab(i: usize, w: Win) -> Check {
    let (x, y) = one()?.tab_point(i)?;
    click(x, y);
    ensure!(until(|| win::foreground() == w), "tab {i} not activated ({})", front());
    Ok(())
}

/// Option: each tab keeps its own size, whatever happens to the others. The group keeps its corner.
pub fn own_sizes() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 300), &[]);
    let all = [a.win, b.win, c.win];
    let mut sizes: Vec<Size> = all.iter().filter_map(|w| w.visible_rect()).map(size).collect();
    let _app = Instance::start();
    order("set own-sizes yes");
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    let home = |g: &GroupView| (g.frame.l, g.frame.t);
    ensure!(until(|| one().is_ok()), "no group");
    let corner = home(&one()?);
    for i in [2, 1, 0, 1, 2, 0] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], corner)?;
    }
    // As the taskbar or Alt+Tab do: TabSpace learns it afterwards.
    for i in [1, 2, 0] {
        keys(&[VK_MENU]);
        keys(&[VK_MENU]);
        all[i].activate();
        shaped(all[i], sizes[i], corner)?;
    }
    // From a large tab to a small one: how long the large one is still seen around it.
    let around = |w: Win| w.visible_rect().is_some_and(Monitor::shows);
    let (x, y) = one()?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| b.win.visible_rect().is_some_and(|r| (r.l - corner.0).abs() <= 1)), "Beta does not come");
    let since = Instant::now();
    ensure!(until(|| !around(a.win)), "the large tab stays behind the small one");
    let late = since.elapsed().as_millis();
    println!("    the larger tab leaves {late} ms after the smaller one came");
    ensure!(late < 150, "the larger tab is seen around the smaller one for {late} ms");

    // Resized, a tab changes no other.
    let f = shaped(b.win, sizes[1], corner)?.frame;
    drag((f.r - 1, (f.t + f.b) / 2), (f.r + 99, (f.t + f.b) / 2), 16);
    ensure!(until(|| one().is_ok_and(|g| g.frame.w() > f.w() + 50)), "not resized: {:?}", one()?.frame);
    pause(400);
    sizes[1] = size(one()?.frame);
    ensure!(sizes[1].1 == f.h(), "another height: {:?}", sizes[1]);
    for i in [0, 2, 1] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], corner)?;
    }

    // Moved by its bar, the group takes its corner elsewhere, and every tab with it.
    let from = one()?.empty_point()?;
    drag(from, (from.0 - 60, from.1 + 40), 16);
    let corner = (corner.0 - 60, corner.1 + 40);
    for i in [1, 0, 2, 1] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], corner)?;
    }

    // Maximized with a tab, and given back with another one.
    asks(&["command", "run", "windows.toggle-maximized"])?;
    ensure!(until(|| one().is_ok_and(|g| g.max)), "not maximized");
    pause(400);
    pick_tab(2, c.win)?;
    pause(400);
    ensure!(one()?.max, "no longer maximized with another tab");
    asks(&["command", "run", "windows.toggle-maximized"])?;
    ensure!(until(|| one().is_ok_and(|g| !g.max)), "still maximized");
    shaped(c.win, sizes[2], corner)?;
    pick_tab(1, b.win)?;
    shaped(b.win, sizes[1], corner)?;

    // On a half of the screen, all share it. Pulled away, each has its own size again.
    snap_with(&[VK_LEFT]);
    let half = one()?.frame;
    ensure!(half.h() > sizes[1].1 + 50, "not snapped: {half:?}");
    pick_tab(0, a.win)?;
    shaped(a.win, size(half), (half.l, half.t))?;
    let from = one()?.empty_point()?;
    drag(from, (from.0 + 150, from.1 + 120), 16);
    ensure!(until(|| one().is_ok_and(|g| size(g.frame) != size(half))), "it keeps the half: {:?}", one()?);
    pause(400);
    let corner = home(&one()?);
    for i in [0, 1, 2, 0] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], corner)?;
    }

    // Side by side, they share the group. Alone again, each has its own size.
    asks(&["command", "run", "layout.split-left-right"])?;
    ensure!(until(|| all.iter().filter(|w| around(**w)).count() == 2), "no two tabs side by side");
    pause(400);
    asks(&["command", "run", "layout.close-split"])?;
    shaped(a.win, sizes[0], corner)?;

    // The option is turned off: one frame for all. Turned on again, the tab in use keeps what it has.
    order("set own-sizes no");
    steady()?;
    pick_tab(1, b.win)?;
    ensure!(size(steady()?.frame) == sizes[0], "the frame changed with the tab: {:?}", one()?);
    order("set own-sizes yes");
    shaped(b.win, sizes[0], corner)?;
    order(&format!("dissolve {}", a.win.0));
    ensure!(until(|| all.iter().all(|w| around(*w))), "a window stayed outside");
    Ok(())
}

/// Each tab at its own size: a window of fixed size, an edge of the screen, and the next start of TabSpace.
pub fn own_sizes_ends() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 900, 560), &[]);
    let b = TestWindow::new("Beta", (420, 300, 500, 300), &["fixed"]);
    let c = TestWindow::new("Gamma", (90, 330, 640, 400), &[]);
    let all = [a.win, b.win, c.win];
    let mut sizes: Vec<Size> = all.iter().filter_map(|w| w.visible_rect()).map(size).collect();
    let app = Instance::start();
    order("set own-sizes yes");
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    ensure!(until(|| one().is_ok()), "no group");
    let corner = (one()?.frame.l, one()?.frame.t);
    for i in [1, 2, 0, 1] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], corner)?;
    }
    // Near the corner of the screen, a small tab has room, and a large one has not: it comes in, and the small one goes
    // back to its place.
    let work = Monitor::at_rect(one()?.frame).work;
    let (from, f) = (one()?.empty_point()?, one()?.frame);
    drag(from, (from.0 + work.r - 20 - f.r, from.1 + work.b - 20 - f.b), 24);
    pause(400);
    let f = one()?.frame;
    let low = (f.l, f.t);
    ensure!(low.0 > corner.0 + 100, "not moved: {f:?}");
    shaped(b.win, sizes[1], low)?;
    for _ in 0..2 {
        pick_tab(0, a.win)?;
        shaped(a.win, sizes[0], (work.r - sizes[0].0, low.1.min(work.b - sizes[0].1)))?;
        pick_tab(1, b.win)?;
        shaped(b.win, sizes[1], low)?;
    }
    pick_tab(2, c.win)?;
    let f = one()?.frame;
    let from = one()?.empty_point()?;
    drag(from, (from.0 - f.l + corner.0, from.1 - f.t + corner.1), 24);
    pause(400);
    // Closed and started again: every tab finds its size in the group, not the one it has alone.
    let f = shaped(c.win, sizes[2], corner)?.frame;
    drag((f.r - 1, (f.t + f.b) / 2), (f.r + 79, (f.t + f.b) / 2), 16);
    pause(600);
    sizes[2] = size(one()?.frame);
    ensure!(sizes[2].0 > f.w() + 40, "not resized: {:?}", sizes[2]);
    pick_tab(0, a.win)?;
    shaped(a.win, sizes[0], corner)?;
    pause(300);
    drop(app);
    ensure!(until(|| c.win.rect() == Some(c.start)), "Gamma not returned at exit: {:?}", c.win.rect());
    let app = Instance::again();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "the group does not come back");
    for i in [2, 1, 0] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], corner)?;
    }
    // With its bar below, the group keeps its lower corner.
    order("set bar-side bottom");
    pause(600);
    let low = one()?.frame;
    for i in [2, 1, 2] {
        pick_tab(i, all[i])?;
        shaped(all[i], sizes[i], (low.l, low.b - sizes[i].1))?;
    }
    drop(app);
    ensure!(until(|| a.win.rect() == Some(a.start)), "Alpha not returned at exit: {:?}", a.win.rect());
    Ok(())
}

/// A tab closed by TabSpace, and the end of the session: the applications find their windows on the screen.
pub fn one_shadow_ends() -> Check {
    with_one_shadow(true, || {
        let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
        let b = TestWindow::new("Beta", (420, 300, 620, 420), &["says-where"]);
        let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
        let _app = Instance::start();
        order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
        let (x, y) = steady()?.tab_point(0)?;
        click(x, y);
        ensure!(until(|| win::foreground() == a.win), "Alpha not activated ({})", front());
        let g = steady()?;
        ensure!(!b.win.visible_rect().is_some_and(Monitor::shows), "Beta does not wait outside");
        let (x, y) = g.tab_point(1)?;
        move_to(x, y);
        only_ours(g.bar.ok_or("no bar")?, "a click of the wheel");
        button(MOUSEEVENTF_MIDDLEDOWN);
        button(MOUSEEVENTF_MIDDLEUP);
        ensure!(until(|| !b.win.exists()), "Beta did not close");
        let said = b.heard();
        let place =
            said.iter().find_map(|l| l.strip_prefix("closed at ")).ok_or_else(|| format!("nothing: {said:?}"))?;
        let v: Vec<i32> = place.split(' ').filter_map(|v| v.parse().ok()).collect();
        ensure!(Monitor::shows(Rect::new(v[0], v[1], v[2], v[3])), "closed outside the screens, at {place}");
        steady()?;
        reliability::tell(WM_QUERYENDSESSION, 0);
        ensure!(
            until(|| c.win.visible_rect() == a.win.visible_rect()),
            "Gamma waits outside: {:?}",
            c.win.visible_rect()
        );
        reliability::tell(WM_ENDSESSION, 0);
        ensure!(until(|| !c.win.visible_rect().is_some_and(Monitor::shows)), "the end was cancelled, nothing changed");
        steady()?;
        // Frozen while it waits: its group goes on, and it comes back once it answers.
        // SAFETY: message without pointer to one of our test windows.
        unsafe { PostMessageW(c.win.hwnd(), WM_APP + 7, 2500, 0) };
        pause(200);
        order(&format!("dissolve {}", a.win.0));
        ensure!(until(|| groups().is_empty()), "the group is still there");
        pause(2600);
        ensure!(until(|| c.win.visible_rect().is_some_and(Monitor::shows)), "the frozen window stayed outside");
        Ok(())
    })
}

/// Killed at rest, with windows outside the screens: the guardian brings them back, or the next start does.
pub fn one_shadow_crash() -> Check {
    with_one_shadow(true, || {
        for guardian in [true, false] {
            if !guardian {
                // SAFETY: as in `double_crash_recovers`.
                unsafe { env::set_var("TABSPACE_FAULT", "no-guardian") };
            }
            let s = trio();
            // SAFETY: idem.
            unsafe { env::remove_var("TABSPACE_FAULT") };
            let mut s = s?;
            let out = [&s.b, &s.c].iter().filter(|w| !w.win.visible_rect().is_some_and(Monitor::shows)).count();
            ensure!(out == 2, "{out} windows outside instead of 2");
            s.app.0.kill().map_err(|e| e.to_string())?;
            let t = Instant::now();
            if !guardian {
                pause(500);
                s.app = Instance::start();
            }
            let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start));
            ensure!(until(back), "guardian {guardian}: Beta at {:?} instead of {:?}", s.b.win.rect(), s.b.start);
            if guardian {
                println!("    guardian: windows returned in {} ms", t.elapsed().as_millis());
                ensure!(until(|| !journal_path().exists()), "journal not removed");
            }
        }
        Ok(())
    })
}

/// Shadow and time to show a tab, without the option then with it.
pub fn one_shadow_measure() -> Check {
    /// Shade of the group, and of its active window before the others were open.
    fn run() -> Result<(i32, i32), String> {
        let back = TestWindow::new("Backdrop", (60, 60, 1100, 800), &[]);
        let sheet = |i: i32| TestWindow::new(&format!("Sheet {i}"), (260, 240, 640, 360), &[]);
        let first = sheet(0);
        let front = || until(|| win::foreground() == first.win);
        let inside = first.win.visible_rect().ok_or("no window")?;
        only_ours(first.win, "a click");
        click((inside.l + inside.r) / 2, (inside.t + inside.b) / 2);
        ensure!(front(), "the lone window is not active");
        pause(500);
        let alone: i32 = shade(inside, back.win)?.iter().sum();
        let others: Vec<TestWindow> = (1..10).map(sheet).collect();
        let _app = Instance::start();
        let list: Vec<String> = [&first].into_iter().chain(&others).map(|w| w.win.0.to_string()).collect();
        order(&format!("group {}", list.join(" ")));
        let (x, y) = steady()?.tab_point(0)?;
        click(x, y);
        ensure!(front(), "the first tab is not active");
        steady()?;
        pause(500);
        let sum: i32 = shade(steady()?.frame, back.win)?.iter().sum();
        let mut ms = Vec::new();
        for i in 0..24 {
            let g = steady()?;
            let at = [1, 2, 0][i % 3];
            let want = g.tabs[at].0;
            let (x, y) = g.tab_point(at)?;
            move_to(x, y);
            pause(60);
            only_ours(g.bar.ok_or("no bar")?, "a click");
            let t = Instant::now();
            press(x, y);
            let there = || win::foreground() == want && want.visible_rect().is_some_and(|r| r.close_to(g.frame, 1));
            while !there() && t.elapsed().as_millis() < 1000 {
                std::hint::spin_loop();
            }
            ms.push(t.elapsed().as_secs_f64() * 1000.0);
            button(MOUSEEVENTF_LEFTUP);
        }
        ms.sort_by(f64::total_cmp);
        let how = if single_shadow() { "one shadow" } else { "usual" };
        println!(
            "    {how}: shade {sum}, {alone} for one window; click to window in place: median {:.1} ms, max {:.1} ms",
            ms[12], ms[23]
        );
        Ok((sum, alone))
    }
    with_one_shadow(false, run)?;
    with_one_shadow(true, || {
        let (sum, alone) = run()?;
        ensure!(sum * 10 <= alone * 11, "the shadows still add up: {sum} against {alone}");
        Ok(())
    })
}
