//! The language of the interface: chosen, changed while the program runs, incomplete, damaged, gone.

use super::commanding::{ask, asks, cli, palette};
use super::shortcuts::{reach, says, take_keyboard};
use super::spaces::{chord, started_with};
use super::workspaces::{items, manager, open, picture, press_on, titled};
use super::*;
use tabspace::model::text::{self, Catalog, english};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, VK_END, VK_ESCAPE, VK_RETURN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, PostMessageW, WM_APP, WM_RBUTTONUP};

/// What the language of the tests says for this key.
fn other(c: &Catalog, key: &str) -> String {
    c.get(key).unwrap_or("no such text").to_owned()
}

fn put(name: &str, bytes: &[u8]) -> Check {
    let dir = state_dir().join("locales");
    fs::create_dir_all(&dir).and_then(|()| fs::write(dir.join(name), bytes)).map_err(|e| e.to_string())
}

fn kept(line: &str) -> Check {
    let has = || fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default().lines().any(|l| l == line);
    ensure!(until(has), "{line:?} is not in the settings");
    Ok(())
}

fn page(title: &str) -> Check {
    asks(&["settings", "language"])?;
    ensure!(until(|| titled(title) && manager().is_some_and(Win::visible)), "no page {title:?}");
    take_keyboard()
}

/// English without anything asked, then a language of a file, with what a file can have wrong. The answers for programs
/// stay the same, and English words still find the commands.
pub fn languages() -> Check {
    let (pseudo, _) = text::read(&text::pseudo(), english()).map_err(|e| format!("the language of the tests: {e}"))?;
    put("qps.lang", text::pseudo().as_bytes())?;
    put(
        "fr.lang",
        b"@format = 1\n@code = fr\n@name = Fran\xc3\xa7ais\n@plural = zero-one\nlanguage.title = Langue\nword\n",
    )?;
    put("de.lang", b"@format = 1\n\xff\xfe")?;
    put("nl.lang", b"@format = 1\n@code = ../x\n@name = X\n@plural = one\n")?;
    put("notes.txt", b"not a language")?;
    let w = open("alpha", "Alpha", (200, 200, 600, 400));
    let app = started_with("palette = Ctrl+Alt+F9", &[])?;
    let before = cli(&["command", "list", "--json"]);
    ensure!(before.0 == 0 && before.1.contains("Mission Control"), "no list: {}", before.1);

    page("Language")?;
    for text in ["English", "Same as Windows", "Français", "1 line is wrong", "Cannot be used"] {
        says(text)?;
    }
    let shown = items().iter().filter(|i| i.text.contains("Cannot be used")).count();
    ensure!(shown == 2, "{shown} files refused instead of 2");
    picture("language-english")?;
    // Chosen while the page is there: it changes at once.
    reach(&pseudo.head.name)?;
    let title = other(&pseudo, "language.title");
    ensure!(until(|| titled(&title)), "the page still speaks English");
    kept("language = qps")?;
    picture("language-other")?;

    // For a program, nothing changed. For a person, it did.
    ensure!(cli(&["command", "list", "--json"]) == before, "the answers for programs follow the language");
    let refused = |json: bool| {
        let words = ["workspace", "restore", "Nothing of that name", "--json"];
        cli(&words[..if json { 4 } else { 3 }])
    };
    let (code, said) = refused(false);
    let (code_json, said_json) = refused(true);
    ensure!(code == code_json && code != 0, "not the same result: {code} {code_json}");
    ensure!(said.contains('Ж') && !said_json.contains('Ж'), "a refusal: {said:?} {said_json:?}");

    // English words, and those of the language, lead to the same command.
    keys(&[VK_ESCAPE]);
    click_title(&w);
    let line = other(&pseudo, "command.mission-control.open.title");
    for word in ["mission", "Mïssïøn"] {
        let p = ask(word)?;
        ensure!(p.entries.iter().any(|e| e.title == line), "{word:?} does not find it: {:?}", p.entries);
        keys(&[VK_ESCAPE]);
        ensure!(until(|| palette().is_none()), "the palette stays");
    }

    // A language that says little: the rest is in English.
    page(&title)?;
    reach("Français")?;
    ensure!(until(|| titled("Langue")), "the partial language is not used");
    says("Same as Windows")?;
    // Back to English, then a start whose file is gone, then damaged.
    reach("English")?;
    ensure!(until(|| titled("Language")), "not back to English");
    kept("language = en")?;
    drop(app);
    for damage in [None, Some(&b"\x00\x01\x02"[..])] {
        let file = state_dir().join("locales").join("qps.lang");
        fs::remove_file(&file).map_err(|e| e.to_string())?;
        if let Some(bytes) = damage {
            put("qps.lang", bytes)?;
        }
        let app = started_with("language = qps", &[])?;
        page("Language")?;
        kept("language = qps")?;
        drop(app);
        put("qps.lang", b"")?;
    }
    println!("    changed at once, kept, incomplete and damaged files; answers for programs unchanged");
    Ok(())
}

/// Nothing that can be pressed is out of the window, whatever its length.
fn inside() -> Check {
    let r = manager().and_then(Win::rect).ok_or("no manager")?;
    let out = items().into_iter().find(|i| i.r.l < r.l || i.r.r > r.r || i.r.w() < 20);
    ensure!(out.is_none(), "out of the page: {out:?}");
    // The name of a text must never be shown in place of the text.
    let keys: Vec<&str> = english().entries().map(|e| e.0).filter(|k| k.contains('.')).collect();
    let raw = items().into_iter().find(|i| keys.iter().any(|k| i.text.contains(k) || i.detail.contains(k)));
    ensure!(raw.is_none(), "the name of a text is shown: {raw:?}");
    Ok(())
}

fn click_title(w: &TestWindow) {
    let r = w.win.rect().unwrap_or_default();
    click(r.l + 200, r.t + 12);
}

/// Every page in the language of the tests, a third longer than English and with other alphabets: for a look at what is
/// cut. It needs the folder of the pictures.
pub fn long_texts() -> Check {
    ensure!(env::var_os("BENCH_SHOTS").is_some(), "BENCH_SHOTS: folder for the pictures");
    put("qps.lang", text::pseudo().as_bytes())?;
    let (pseudo, _) = text::read(&text::pseudo(), english()).map_err(|e| e.clone())?;
    let [a, b, c] = ["Alpha", "Beta", "Gamma"].map(|n| open(&n.to_lowercase(), n, (200, 200, 700, 500)));
    let app = started_with("palette = Ctrl+Alt+F9\nlanguage = qps", &[&a, &b, &c])?;
    let pages = [
        ["workspaces", "manage"],
        ["workspaces", "rules"],
        ["settings", "shortcuts"],
        ["settings", "inputs"],
        ["settings", "integration"],
        ["settings", "screen-spaces"],
        ["settings", "language"],
    ];
    for words in pages {
        asks(&words)?;
        let name = words[1];
        ensure!(until(|| manager().is_some_and(Win::visible) && !items().is_empty()), "no page {name}");
        inside()?;
        picture(&format!("long-{name}"))?;
    }
    // A page of a page, with a program that TabSpace knows.
    let guest = open("virtualboxvm", "Guest", (300, 300, 500, 400));
    asks(&["settings", "screen-spaces"])?;
    take_keyboard()?;
    press_on(&other(&pseudo, "full-screens.title"))?;
    ensure!(until(|| items().iter().any(|i| i.text == "VirtualBox")), "the machine is not in the list");
    inside()?;
    picture("long-full-screens")?;
    drop(guest);
    // The page of a saved workspace has the most buttons.
    super::workspaces::saved("workspace save Long")?;
    asks(&["workspaces", "manage"])?;
    ensure!(until(|| items().iter().any(|i| i.text == "Long")), "the workspace is not in the list");
    take_keyboard()?;
    press_on("Long")?;
    ensure!(until(|| titled("Long")), "not on its page");
    inside()?;
    picture("long-workspace")?;
    press_on(&other(&pseudo, "workspaces.restore-dots"))?;
    pause(400);
    inside()?;
    picture("long-preview")?;
    keys(&[VK_ESCAPE]);
    click_title(&a);
    ask("")?;
    pause(200);
    demo::shot("long-palette", palette().and_then(|p| p.win.rect()).ok_or("no palette")?)?;
    keys(&[VK_ESCAPE]);
    drop(app);
    ensure!(pseudo.head.complete, "the language of the tests is not whole");
    Ok(())
}

/// Menus of Windows on screen, as one rectangle.
fn menus() -> Option<Rect> {
    let (mut all, mut last) = (None::<Rect>, std::ptr::null_mut());
    loop {
        // SAFETY: zero-terminated class; a window that is gone ends the list.
        last = unsafe { FindWindowExW(std::ptr::null_mut(), last, win::wide("#32768").as_ptr(), std::ptr::null()) };
        if last.is_null() {
            return all;
        }
        let w = Win(last as isize);
        if let Some(r) = w.rect().filter(|_| w.visible()) {
            all = Some(all.map_or(r, |a| Rect::new(a.l.min(r.l), a.t.min(r.t), a.r.max(r.r), a.b.max(r.b))));
        }
    }
}

fn menu_picture(name: &str) -> Check {
    ensure!(until(|| menus().is_some()), "no menu for {name}");
    pause(350);
    demo::shot(name, menus().ok_or("the menu is gone")?)?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| menus().is_none()), "the menu stays");
    Ok(())
}

/// The name of the group and the one of a tab, typed in their place: the field stays in the bar, and the tabs move with it.
fn names_in_place(a: &TestWindow, shot: &impl Fn(&str) -> String) -> Check {
    let bar = |name: &str| -> Check {
        pause(200);
        let f = one()?.frame;
        demo::shot(&shot(name), Rect::new(f.l, f.t - 60, f.r, f.t + 70))
    };
    let field = || Some(win::foreground()).filter(|w| w.class() == "TabSpaceRename");
    let typed = |text: &str| -> Result<Rect, String> {
        ensure!(until(|| field().is_some()), "no field: {}", front());
        super::commanding::write(text);
        pause(200);
        field().and_then(Win::rect).ok_or_else(|| "the field is gone".into())
    };
    click_title(a);
    let (x, y) = one()?.tab_point(0)?;
    order(&format!("rename {} Work", a.win.0));
    bar("bar")?;
    asks(&["command", "run", "groups.rename"])?;
    let short = typed("AB")?;
    bar("rename-short")?;
    let long = typed(" مشروع 2026 مهم")?;
    bar("rename-long")?;
    let f = one()?.frame;
    ensure!(long.w() > short.w(), "the field does not grow: {short:?} {long:?}");
    ensure!(long.l >= f.l && long.r <= f.r, "the field leaves the bar: {long:?} {f:?}");
    keys(&[VK_RETURN]);
    ensure!(until(|| one().is_ok_and(|g| g.name == "AB مشروع 2026 مهم")), "name not kept: {:?}", one()?.name);
    bar("renamed")?;
    asks(&["command", "run", "tabs.rename"])?;
    typed("تقرير Q4")?;
    bar("rename-tab")?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| field().is_none()), "the field stays");
    move_to(x, y + 200);
    Ok(())
}

/// Every page, menu and panel in the languages that are delivered, for the eyes: `BENCH_LOCALES` is the folder of their
/// files, `BENCH_LANGUAGE` their codes, `BENCH_SHOTS` the folder of the pictures. It also checks what a program can: the
/// commands are found by their translated name, the answers for programs do not change, and nothing leaves the pages.
pub fn real() -> Check {
    let from = |name: &str| env::var(name).map_err(|_| format!("{name} is needed"));
    let (folder, codes) = (PathBuf::from(from("BENCH_LOCALES")?), from("BENCH_LANGUAGE")?);
    let plain = cli(&["command", "list", "--json"]);
    ensure!(plain.0 == 0 && plain.1.contains("Mission Control"), "no list: {}", plain.1);
    for code in codes.split(',') {
        one_language(&folder, code, &plain).map_err(|e| format!("{code}: {e}"))?;
        println!("    {code}: seen");
    }
    Ok(())
}

fn one_language(folder: &std::path::Path, code: &str, plain: &(i32, String)) -> Check {
    let file = format!("{code}.lang");
    let bytes = fs::read(folder.join(&file)).map_err(|e| e.to_string())?;
    put(&file, &bytes)?;
    let (c, wrong) = text::read(&String::from_utf8_lossy(&bytes), english()).map_err(|e| e.clone())?;
    ensure!(c.head.complete && wrong.missing.is_empty() && wrong.wrong.is_empty(), "not complete: {wrong:?}");
    let say = |key: &str| other(&c, key);
    let shot = |name: &str| format!("{code}-{name}");
    let look = |name: &str| -> Check {
        inside()?;
        picture(&shot(name))
    };
    let _back = TestWindow::new("Background", (-20, -60, 1960, 1200), &["plain"]);
    let names = [("editor", "Report"), ("terminal", "Shell"), ("mail", "Inbox"), ("notes", "Ideas")];
    let [a, b, d, e] = names.map(|(n, title)| open(n, title, (200, 200, 900, 560)));
    let shortcuts = "palette = Ctrl+Alt+F9\nswitcher = Ctrl+Alt+F8\nmission-control = Ctrl+Alt+F10";
    let app = started_with(&format!("{shortcuts}\nlanguage = {code}"), &[&a, &b, &d])?;
    ensure!(cli(&["command", "list", "--json"]) == *plain, "the answers for programs follow the language");

    click_title(&a);
    for id in ["tabs.pin", "mission-control.open", "workspaces.save", "settings.language"] {
        let title = say(&format!("command.{id}.title"));
        let p = ask(&title)?;
        ensure!(p.entries.iter().any(|e| e.title == title), "{title:?} does not find {id}: {:?}", p.entries);
        keys(&[VK_ESCAPE]);
        ensure!(until(|| palette().is_none()), "the palette stays");
    }
    ask("")?;
    pause(200);
    demo::shot(&shot("palette"), palette().and_then(|p| p.win.rect()).ok_or("no palette")?)?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| palette().is_none()), "the palette stays");

    // The menu of a tab, then the one of the icon, asked for as the notification area does.
    let (x, y) = one()?.tab_point(0)?;
    move_to(x, y);
    button(MOUSEEVENTF_RIGHTDOWN);
    button(MOUSEEVENTF_RIGHTUP);
    menu_picture(&shot("menu-tab"))?;
    move_to(1300, 300);
    // SAFETY: zero-terminated class; the message goes to the TabSpace of this test, and holds no pointer.
    unsafe {
        let control = FindWindowW(win::wide(&tabspace::app::control_class()).as_ptr(), std::ptr::null());
        PostMessageW(control, WM_APP + 1, 0, WM_RBUTTONUP as isize);
    }
    menu_picture(&shot("menu-icon"))?;

    names_in_place(&a, &shot)?;
    click_title(&a);
    chord(0x77);
    ensure!(until(|| win::foreground().class() == "TabSpaceSwitcher"), "no switcher: {}", front());
    pause(300);
    demo::shot(&shot("switcher"), win::foreground().rect().ok_or("no switcher")?)?;
    keys(&[VK_ESCAPE]);
    let s = super::mission::opened()?;
    pause(400);
    demo::shot(&shot("mission"), Win(s.win).rect().ok_or("closed")?)?;
    super::commanding::write("تقرير Shell");
    pause(300);
    demo::shot(&shot("mission-search"), Win(s.win).rect().ok_or("closed")?)?;
    keys(&[VK_ESCAPE]);
    keys(&[VK_ESCAPE]);
    ensure!(until(|| super::mission::seen().is_none()), "Mission Control stays");

    let open_page = |group: &str, page: &str| -> Check {
        asks(&[group, page])?;
        ensure!(until(|| manager().is_some_and(Win::visible) && !items().is_empty()), "no page {page}");
        take_keyboard()
    };
    let pages = [
        ("workspaces", "manage"),
        ("workspaces", "rules"),
        ("settings", "shortcuts"),
        ("settings", "inputs"),
        ("settings", "integration"),
        ("settings", "screen-spaces"),
        ("settings", "language"),
    ];
    for (group, page) in pages {
        open_page(group, page)?;
        look(page)?;
        if !["manage", "rules", "language"].contains(&page) {
            keys(&[VK_END]);
            look(&format!("{page}-end"))?;
        }
    }
    // What is behind these pages.
    open_page("workspaces", "rules")?;
    press_on(&say("rules.new-dots"))?;
    press_on("Test-terminal")?;
    ensure!(until(|| titled(&say("rules.new"))), "no rule");
    look("rule")?;
    open_page("settings", "shortcuts")?;
    reach(&say("command.tabs.next.title"))?;
    ensure!(until(|| titled(&say("command.tabs.next.title"))), "no page of a shortcut");
    look("shortcut")?;
    open_page("settings", "inputs")?;
    reach(&say("quiet.open"))?;
    ensure!(until(|| titled(&say("quiet.title"))), "no page of the applications left alone");
    look("quiet")?;
    open_page("settings", "screen-spaces")?;
    reach(&say("full-screens.title"))?;
    look("full-screens")?;
    open_page("workspaces", "manage")?;
    press_on(&say("workspaces.save-dots"))?;
    ensure!(until(|| titled(&say("workspaces.save.title"))), "no page to save");
    look("save")?;
    super::workspaces::saved("workspace save Atlas")?;
    open_page("workspaces", "manage")?;
    press_on("Atlas")?;
    ensure!(until(|| titled("Atlas")), "not on its page");
    look("workspace")?;
    press_on(&say("workspaces.restore-dots"))?;
    pause(400);
    look("preview")?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| items().iter().any(|i| i.text == say("workspaces.save-dots"))), "not back on the list");
    press_on("Atlas")?;
    press_on(&say("workspaces.delete-dots"))?;
    ensure!(until(|| titled(&say("workspaces.delete.title"))), "does not ask before deleting");
    look("delete")?;
    drop(app);

    // Kept after a restart, with the Spaces of the screens on: their page says more.
    let app = started_with(&format!("{shortcuts}\nlanguage = {code}\nscreen-spaces = yes"), &[&a, &b])?;
    open_page("settings", "screen-spaces")?;
    ensure!(titled(&say("screen-spaces.title")), "another language after a restart");
    look("screen-spaces-on")?;
    keys(&[VK_END]);
    look("screen-spaces-on-end")?;
    drop((app, e));
    let _ = fs::remove_dir_all(state_dir().join("profiles"));
    Ok(())
}
