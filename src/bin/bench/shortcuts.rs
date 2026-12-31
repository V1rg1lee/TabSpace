//! Scenarios of the shortcut manager, and of the shortcuts that lead to one place.

use super::commanding::write;
use super::spaces::{Desktops, PREFIX, group_with};
use super::workspaces::{Item, find, items, manager, picture, press_on, titled};
use super::*;
use tabspace::spaces::Layout;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, RegisterHotKey, UnregisterHotKey, VK_BACK, VK_ESCAPE, VK_F4, VK_F7, VK_F8, VK_F9, VK_RETURN,
    VK_TAB,
};

/// Opens the list of the shortcuts. Its title is clicked: see `workspaces::manage`.
pub fn list() -> Check {
    order("set hotkeys yes");
    commanding::asks(&["settings", "shortcuts"])?;
    ensure!(until(|| titled("Keyboard shortcuts") && manager().is_some_and(Win::visible)), "no list of shortcuts");
    take_keyboard()
}

/// Clicks the title of the manager.
pub fn take_keyboard() -> Check {
    let r = manager().and_then(Win::rect).ok_or("no manager")?;
    click((r.l + r.r) / 2, r.t + 16);
    ensure!(until(|| Some(win::foreground()) == manager()), "the manager does not have the keyboard: {}", front());
    Ok(())
}

/// Goes down to an element with the keyboard, wherever the page is scrolled, and presses it.
pub fn reach(text: &str) -> Check {
    focus_item(text)?;
    keys(&[VK_RETURN]);
    Ok(())
}

pub fn focus_item(text: &str) -> Check {
    for _ in 0..80 {
        if items().iter().any(|i| i.focus && i.text == text) {
            return Ok(());
        }
        keys(&[VK_TAB]);
        pause(15);
    }
    Err(format!("{text} cannot be reached with the keyboard"))
}

/// Looks for a command by typing, and gives its line.
pub fn seek(text: &str, title: &str) -> Result<Item, String> {
    for _ in 0..40 {
        if items().iter().any(|i| i.kind == "text" && i.text.is_empty()) {
            break;
        }
        keys(&[VK_BACK]);
    }
    write(text);
    let first = || items().into_iter().find(|i| i.focus);
    ensure!(until(|| first().is_some_and(|i| i.text == title)), "{text:?}: {:?} instead of {title}", first());
    first().ok_or_else(|| "line lost".into())
}

pub fn says(text: &str) -> Check {
    let all = || items().iter().any(|i| i.text.contains(text) || i.detail.contains(text));
    ensure!(until(all), "{text:?} is not said: {:?}", items().iter().map(|i| &i.text).collect::<Vec<_>>());
    Ok(())
}

/// From the list: opens a command and waits for its new keys.
fn listen(text: &str, title: &str) -> Check {
    seek(text, title)?;
    keys(&[VK_RETURN]);
    ensure!(until(|| titled(title)), "the page of {title} is not open");
    keys(&[VK_RETURN]);
    says("Press the new keys")
}

fn back() -> Check {
    keys(&[VK_ESCAPE]);
    ensure!(until(|| titled("Keyboard shortcuts")), "not back to the list");
    Ok(())
}

fn kept(line: &str) -> Check {
    let text = || fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default();
    ensure!(until(|| text().lines().any(|l| l == line)), "not written: {line}");
    Ok(())
}

/// Everything with the keyboard: find a command, give it other keys, a conflict, keys of Windows and of another program.
pub fn manage() -> Check {
    let s = trio()?;
    let (a, b) = (s.a.win, s.b.win);
    list()?;
    picture("shortcuts-list")?;
    let line = seek("next tab", "Next tab")?;
    ensure!(line.detail.ends_with("| Ctrl+Alt+Right"), "keys not shown: {line:?}");
    picture("shortcuts-search")?;
    listen("next tab", "Next tab")?;
    picture("shortcuts-listening")?;

    // Letters alone are refused, and a shortcut in use does nothing while the page listens.
    keys(&[b'K'.into()]);
    says("Hold Ctrl, Alt or Windows")?;
    keys(&[VK_CONTROL, VK_MENU, VK_LEFT]);
    says("\u{201c}Previous tab\u{201d} has them now")?;
    ensure!(one()?.active == Some(a), "a shortcut ran while the page listened");
    keys(&[VK_RETURN]);
    says("Press the new keys")?;
    keys(&[VK_CONTROL, VK_MENU, VK_F8]);
    says("Nothing else has them")?;
    ensure!(!fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default().contains("F8"), "kept too early");
    keys(&[VK_RETURN]);
    kept("next-tab = Ctrl+Alt+F8")?;
    ensure!(
        until(|| items().iter().any(|i| i.focus && i.detail.ends_with("| Ctrl+Alt+F8"))),
        "list: {:?}",
        find("Next tab")
    );

    // They work at once, and the former ones do nothing any more.
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a), "Alpha not active");
    keys(&[VK_CONTROL, VK_MENU, VK_RIGHT]);
    pause(200);
    ensure!(win::foreground() == a, "the former keys still work");
    keys(&[VK_CONTROL, VK_MENU, VK_F8]);
    ensure!(until(|| win::foreground() == b), "the new keys do nothing: {}", front());

    // The same keys for something else: said, and nothing is lost unless it is asked for.
    list()?;
    listen("last used", "Last used tab")?;
    keys(&[VK_CONTROL, VK_MENU, VK_F8]);
    says("\u{201c}Next tab\u{201d} has them now")?;
    picture("shortcuts-conflict")?;
    back()?;
    kept("next-tab = Ctrl+Alt+F8")?;
    kept("recent-tab = none")?;
    listen("last used", "Last used tab")?;
    keys(&[VK_CONTROL, VK_MENU, VK_F8]);
    press_on("Give them to this one")?;
    kept("next-tab = none")?;
    kept("recent-tab = Ctrl+Alt+F8")?;

    // Keys that Windows keeps: refused, and the window is still there.
    listen("last used", "Last used tab")?;
    keys(&[VK_MENU, VK_F4]);
    says("Windows keeps these keys")?;
    ensure!(!items().iter().any(|i| i.text.starts_with("Use ") || i.text.starts_with("Give ")), "offered anyway");
    // Escape leaves everything as it is.
    keys(&[VK_RETURN]);
    says("Press the new keys")?;
    keys(&[VK_ESCAPE]);
    says("Enter or click to press new keys")?;
    back()?;
    kept("recent-tab = Ctrl+Alt+F8")?;

    // Another program has the default keys of a command: said when they are asked for, then in the list.
    seek("new group", "New group")?;
    keys(&[VK_RETURN]);
    press_on("Remove")?;
    kept("new-group = none")?;
    // SAFETY: shortcut of this thread, given back below.
    let taken = unsafe { RegisterHotKey(std::ptr::null_mut(), 1, MOD_CONTROL | MOD_ALT, b'G'.into()) } != 0;
    ensure!(taken, "Ctrl+Alt+G is not free: another program has it, or TabSpace kept it");
    let told = || -> Check {
        seek("new group", "New group")?;
        keys(&[VK_RETURN]);
        press_on("Default: Ctrl+Alt+G")?;
        says("Another program has these keys now")?;
        press_on("Use them anyway")?;
        kept("new-group = Ctrl+Alt+G")?;
        press_on("Problems (1)")?;
        seek("new", "New group")?;
        says("Another program has these keys")
    }();
    // SAFETY: shortcut taken above by this thread.
    unsafe { UnregisterHotKey(std::ptr::null_mut(), 1) };
    told?;
    press_on("All")?;

    // Back to what a new installation has.
    press_on("Restore the defaults\u{2026}")?;
    says("none \u{2192} Ctrl+Alt+Right")?;
    press_on("Restore the defaults")?;
    kept("next-tab = Ctrl+Alt+Right")?;
    kept("recent-tab = none")?;
    // The window that had the keyboard before the list has it again.
    keys(&[VK_ESCAPE]);
    if manager().is_some() {
        keys(&[VK_ESCAPE]);
    }
    ensure!(until(|| manager().is_none() && one().is_ok_and(|g| g.active == Some(win::foreground()))), "{}", front());
    let from = win::foreground();
    keys(&[VK_CONTROL, VK_MENU, VK_RIGHT]);
    ensure!(until(|| win::foreground() != from && one().is_ok_and(|g| g.active == Some(win::foreground()))), "default");
    // Nothing that was typed reached the test windows.
    for w in [&s.a, &s.b, &s.c] {
        let heard = w.heard();
        ensure!(!heard.iter().any(|l| l.starts_with("key ")), "typed elsewhere: {heard:?}");
    }
    Ok(())
}

/// Gives Ctrl+Alt and a key to a command for one target only, through the window.
fn lead(command: &str, what: &str, target: &str, key: u16) -> Check {
    list()?;
    seek(command, command)?;
    keys(&[VK_RETURN]);
    press_on(&format!("Choose a {what}\u{2026}"))?;
    press_on(target)?;
    ensure!(until(|| titled(target)), "not the page of {target}");
    keys(&[VK_RETURN]);
    says("Press the new keys")?;
    keys(&[VK_CONTROL, VK_MENU, key]);
    says("Nothing else has them")?;
    keys(&[VK_RETURN]);
    ensure!(until(|| titled("Keyboard shortcuts")), "not kept: {target}");
    order("workspace close");
    ensure!(until(|| manager().is_none()), "the list is still open");
    Ok(())
}

/// Shortcuts to one group, one tab, one Space and one workspace: they follow a new name and a restart, and do nothing when
/// their target is gone.
pub fn targets() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("52")?;
    let room = format!("{PREFIX} 52");
    let [a, b, c, d] = [("Alpha", 40), ("Beta", 60), ("Gamma", 1220), ("Delta", 1240)]
        .map(|(n, x)| TestWindow::new(n, (x, 240, 640, 420), &[]));
    let app = Instance::start();
    order(&format!("group {} {}", a.win.0, b.win.0));
    order(&format!("group {} {}", c.win.0, d.win.0));
    tabs::settled(2)?;
    order(&format!("rename {} Research", a.win.0));
    order(&format!("name-tab {} Notes", b.win.0));
    pause(200);
    lead("Go to a group", "group", "Research", VK_F8)?;
    lead("Go to a tab", "tab", "Notes", VK_F9)?;
    lead("Go to a Space", "Space", &room, VK_F7)?;
    let text = fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default();
    ensure!(!text.contains(&a.win.0.to_string()) && !text.contains("Beta"), "a window is written down: {text}");
    let press = |key: u16| keys(&[VK_CONTROL, VK_MENU, key]);
    let front_is = |w: Win| until(|| win::foreground() == w);
    let on_gamma = || -> Check {
        let g = group_with(c.win).ok_or("group lost")?;
        let (x, y) = g.tab_point(0)?;
        click(x, y);
        ensure!(front_is(c.win), "Gamma not active: {}", front());
        Ok(())
    };
    on_gamma()?;
    press(VK_F8);
    ensure!(front_is(a.win), "the group: {}", front());
    on_gamma()?;
    press(VK_F9);
    ensure!(front_is(b.win), "the tab: {}", front());

    // Another name, then another run: the same group.
    order(&format!("rename {} Study", a.win.0));
    pause(600);
    drop(app);
    pause(500);
    let app = Instance::again();
    tabs::settled(2)?;
    on_gamma()?;
    press(VK_F8);
    ensure!(until(|| [a.win, b.win].contains(&win::foreground())), "after a restart: {}", front());

    // From another Space, and back.
    press(VK_F7);
    let at = |id: u128| until(|| Layout::read().is_some_and(|l| l.current() == id));
    ensure!(at(there), "not on the Space");
    press(VK_F9);
    ensure!(at(desks.home()) && front_is(b.win), "a tab of another Space: {}", front());

    // Dissolved, the group is not there, and no other one takes its place. Restored, it is found again.
    let said = |want: &str| {
        ensure!(until(|| commanding::hint().contains(want)), "{:?} instead of {want:?}", commanding::hint());
        Ok(())
    };
    order(&format!("dissolve {}", a.win.0));
    ensure!(until(|| groups().len() == 1), "not dissolved");
    on_gamma()?;
    press(VK_F8);
    said("is not open")?;
    ensure!(win::foreground() == c.win, "something else came to the front: {}", front());
    order("reform");
    tabs::settled(2)?;
    on_gamma()?;
    press(VK_F8);
    ensure!(until(|| [a.win, b.win].contains(&win::foreground())), "the restored group: {}", front());

    // A Space that is gone.
    ensure!(desks.sp.remove(there, desks.home()), "Space not removed");
    pause(400);
    press(VK_F7);
    said("does not exist any more")?;
    ensure!(at(desks.home()), "went to another Space");
    drop((app, a, b, c, d));
    desks.restore()
}

/// Shortcut to a workspace: it moves only windows that are open, follows a new name, and goes away with the workspace.
pub fn workspace() -> Check {
    let e = workspaces::open("editor", "One", (150, 220, 800, 520));
    let t = workspaces::open("terminal", "Two", (420, 300, 620, 420));
    let m = workspaces::open("mail", "Three", (980, 260, 500, 400));
    let app = Instance::start();
    order(&format!("group {} {}", e.win.0, t.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "not grouped");
    order("workspace save Dev");
    let saved = || fs::read_dir(state_dir().join("profiles")).ok()?.flatten().next().map(|e| e.path());
    ensure!(until(|| saved().is_some()), "not saved");
    let file = saved().ok_or("not saved")?;
    let stem = file.file_stem().and_then(|s| s.to_str()).ok_or("name of the file")?;
    lead("Restore a workspace", "workspace", "Dev", VK_F8)?;
    kept(&format!("bind = Ctrl+Alt+F8 workspaces.restore {stem}"))?;
    let place = m.win.rect();
    drop(t);
    order(&format!("dissolve {}", e.win.0));
    ensure!(until(|| groups().is_empty()), "not dissolved");
    m.win.place(place.ok_or("no place")?.offset(-200, 60), ZOrder::Keep);
    pause(200);
    // Another name: the shortcut is about the workspace, not about its name.
    let text = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    fs::write(&file, text.replace("name = Dev", "name = Coding")).map_err(|e| e.to_string())?;
    let started = || win::applications().into_iter().filter(|w| w.class().starts_with("TabSpaceTest")).count();
    let before = started();
    let r = e.win.rect().ok_or("window lost")?;
    click(r.l + 60, r.b - 60);
    ensure!(until(|| win::foreground() == e.win), "One not active: {}", front());
    keys(&[VK_CONTROL, VK_MENU, VK_F8]);
    ensure!(until(|| m.win.rect() == place), "not restored: {:?} instead of {place:?}", m.win.rect());
    ensure!(until(|| dump().lines().any(|l| l.starts_with("restoration over=true"))), "not over");
    pause(800);
    ensure!(started() == before, "a shortcut started an application");
    // Deleted, its shortcut goes with it.
    order("workspace manage");
    ensure!(until(|| manager().is_some_and(Win::visible)), "no manager");
    press_on("Coding")?;
    picture("workspaces-shortcuts")?;
    press_on("Delete\u{2026}")?;
    press_on("Delete")?;
    let settings = || fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default();
    ensure!(until(|| !file.exists() && !settings().contains("\nbind = ")), "the shortcut stays: {}", settings());
    drop((app, e, m));
    Ok(())
}
