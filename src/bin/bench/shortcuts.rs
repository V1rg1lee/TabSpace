//! Scenarios of the shortcut manager, and of the shortcuts that lead to one place.

use super::commanding::write;
use super::workspaces::{Item, find, items, manager, picture, press_on, titled};
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, RegisterHotKey, UnregisterHotKey, VK_BACK, VK_ESCAPE, VK_F4, VK_F8, VK_RETURN,
};

/// Opens the list of the shortcuts. Its title is clicked: see `workspaces::manage`.
pub fn list() -> Check {
    order("set hotkeys yes");
    commanding::asks(&["settings", "shortcuts"])?;
    ensure!(until(|| titled("Keyboard shortcuts") && manager().is_some_and(Win::visible)), "no list of shortcuts");
    let r = manager().and_then(Win::rect).ok_or("no manager")?;
    click((r.l + r.r) / 2, r.t + 16);
    ensure!(until(|| Some(win::foreground()) == manager()), "the manager does not have the keyboard: {}", front());
    Ok(())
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

fn says(text: &str) -> Check {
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
    let (x, y) = one()?.tab_point(0);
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
        ensure!(
            !heard.iter().any(|l| l.starts_with("key 78") || l.starts_with("key 118")),
            "typed elsewhere: {heard:?}"
        );
    }
    Ok(())
}
