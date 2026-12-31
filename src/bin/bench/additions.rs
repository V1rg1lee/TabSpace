//! Graphical checks of settings and the actions reached from the sidebar.
use super::commanding::{asks, write};
use super::workspaces::{find, items, manager, titled};
use super::*;
use tabspace::model::{
    bar::{BarSize, Caption},
    bar_theme::SavedTheme,
    settings::Settings,
    zones::Layout,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F};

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
