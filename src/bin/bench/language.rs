//! The language of the interface: chosen, changed while the program runs, incomplete, damaged, gone.

use super::commanding::{ask, asks, cli, palette};
use super::shortcuts::{reach, says, take_keyboard};
use super::spaces::started_with;
use super::workspaces::{items, manager, open, picture, press_on, titled};
use super::*;
use tabspace::model::text::{self, Catalog, english};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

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
