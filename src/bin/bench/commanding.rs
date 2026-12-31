//! Scenarios of the commands: what they refuse and why, and the palette that finds them.

use super::compare::usage;
use super::spaces::{Desktops, PREFIX, arrived, chord, started_with};
use super::*;
use tabspace::model::bar::BarSize;
use tabspace::spaces::Layout;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{KEYEVENTF_UNICODE, VK_BACK, VK_ESCAPE, VK_F9};

/// Types a text, whatever the keyboard. Only into a window of the bench.
pub fn write(text: &str) {
    only_ours(win::foreground(), "a text");
    for unit in text.encode_utf16() {
        let key = |up: u32| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wScan: unit, dwFlags: KEYEVENTF_UNICODE | up, ..Default::default() },
            },
        };
        send(&[key(0), key(KEYEVENTF_KEYUP)]);
    }
}

/// Line of the palette in view.
#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub chosen: bool,
    pub can: bool,
    pub place: Rect,
    pub title: String,
    pub detail: String,
}

/// The palette, as TabSpace describes it.
#[derive(Debug, Clone)]
pub struct Shown {
    pub win: Win,
    pub step: String,
    pub found: usize,
    pub query: String,
    pub opened: f64,
    pub searched: f64,
    pub entries: Vec<Entry>,
}

pub fn palette() -> Option<Shown> {
    let mut out: Option<Shown> = None;
    for l in dump().lines() {
        let get = |k: &str| l.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or("").to_owned();
        if let Some(rest) = l.strip_prefix("palette ") {
            out = Some(Shown {
                win: Win(rest.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0)),
                step: get("step="),
                found: get("found=").parse().unwrap_or(0),
                query: l.split_once(" query=").map_or("", |q| q.1).to_owned(),
                opened: get("opened=").parse().unwrap_or(0.0),
                searched: get("searched=").parse().unwrap_or(0.0),
                entries: Vec::new(),
            });
        } else if let (Some(rest), Some(p)) = (l.strip_prefix("entry "), out.as_mut()) {
            let mut words = rest.splitn(4, ' ');
            let (mark, can, place) = (words.next(), words.next(), words.next().unwrap_or(""));
            let mut texts = words.next().unwrap_or("").split(" | ");
            p.entries.push(Entry {
                chosen: mark == Some("*"),
                can: can == Some("on"),
                place: rect(place),
                title: texts.next().unwrap_or("").to_owned(),
                detail: texts.nth(1).unwrap_or("").to_owned(),
            });
        }
    }
    out
}

pub fn hint() -> String {
    dump().lines().find_map(|l| l.strip_prefix("hint ").map(str::to_owned)).unwrap_or_default()
}

/// Picture of the palette, for a look at it.
fn picture(name: &str) -> Check {
    if env::var_os("BENCH_SHOTS").is_none() {
        return Ok(());
    }
    pause(150);
    demo::shot(name, palette().and_then(|p| p.win.rect()).ok_or("no palette")?)
}

/// Opens the palette with its shortcut, and types a text there.
pub fn ask(text: &str) -> Result<Shown, String> {
    chord(VK_F9);
    ensure!(until(|| win::foreground().class() == "TabSpacePalette"), "the palette is not open: {}", front());
    write(text);
    ensure!(until(|| palette().is_some_and(|p| p.query == text)), "typed {text:?}: {:?}", palette());
    palette().ok_or_else(|| "palette gone".into())
}

fn first(p: &Shown) -> Entry {
    p.entries.first().cloned().unwrap_or_default()
}

fn gone(back: Win, what: &str) -> Check {
    ensure!(until(|| palette().is_none() && win::foreground() == back), "{what}: {}, {:?}", front(), palette());
    Ok(())
}

/// A command that cannot run says why, and changes nothing.
pub fn refusals() -> Check {
    let s = trio()?;
    let said = |want: &str| {
        ensure!(until(|| hint().contains(want)), "{:?} instead of {want:?}", hint());
        Ok(())
    };
    order("tab 9");
    said("no tab number 9")?;
    ensure!(one()?.active == Some(s.a.win) && win::foreground() == s.a.win, "a refused command changed something");
    order("show-bar");
    said("do not hide")?;
    order("reform");
    said("No group was dissolved")?;
    let d = TestWindow::new("Delta", (1000, 500, 520, 360), &[]);
    let r = d.win.rect().ok_or("Delta gone")?;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    ensure!(until(|| win::foreground() == d.win), "Delta not active");
    order("next");
    said("not in a group")?;
    ensure!(one()?.active == Some(s.a.win) && win::foreground() == d.win, "a group that is not in use changed");
    // The words go away by themselves, and never take the keyboard.
    ensure!(until(|| hint().is_empty()), "the words stay: {:?}", hint());
    Ok(())
}

/// Opened by its shortcut, driven by the keyboard: commands, reasons, choices, tabs, recent and pinned commands.
pub fn palette_keys() -> Check {
    let s = trio()?;
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    order("set palette ctrl+alt+f9");
    pause(150);
    let _ = s.a.heard();
    ask("")?;
    keys(&[VK_ESCAPE]);
    gone(a, "Escape")?;
    ask("")?;
    chord(VK_F9);
    gone(a, "the shortcut again")?;

    ask("")?;
    picture("palette-open")?;
    write("space");
    picture("palette-search")?;
    keys(&[VK_ESCAPE]);
    gone(a, "Escape after a search")?;

    // A command, on the group that was in use.
    let p = ask("next tab")?;
    ensure!(first(&p).title == "Next tab" && first(&p).can, "next tab: {p:?}");
    keys(&[VK_RETURN]);
    gone(b, "next tab")?;

    // A command that cannot run says why, and Enter leaves everything as it is.
    let p = ask("close the chosen")?;
    ensure!(!first(&p).can && first(&p).detail.contains("Choose several tabs"), "reason: {p:?}");
    keys(&[VK_RETURN]);
    pause(150);
    ensure!(palette().is_some() && one()?.tabs.len() == 3, "a refused line did something");
    keys(&[VK_ESCAPE]);
    gone(b, "Escape after a refusal")?;

    // A tab by its title, typed badly.
    let p = ask("gama")?;
    ensure!(first(&p).title == "Gamma", "tab not found: {p:?}");
    keys(&[VK_RETURN]);
    gone(c, "a tab by its title")?;

    // Two steps: the command, then what it is given. Escape goes back one step.
    ask("color the tab")?;
    keys(&[VK_RETURN]);
    ensure!(until(|| palette().is_some_and(|p| p.step == "tabs.color")), "no second step: {:?}", palette());
    keys(&[VK_ESCAPE]);
    ensure!(
        until(|| palette().is_some_and(|p| p.step == "none" && p.query == "color the tab")),
        "one step back: {:?}",
        palette()
    );
    keys(&[VK_RETURN]);
    ensure!(until(|| palette().is_some_and(|p| p.step == "tabs.color")), "no second step again");
    write("tea");
    ensure!(until(|| palette().is_some_and(|p| first(&p).title == "Teal")), "color not found: {:?}", palette());
    keys(&[VK_RETURN]);
    gone(c, "a color")?;
    ensure!(until(|| one().is_ok_and(|g| g.marks[2].1 == "teal")), "tab not colored: {:?}", one()?.marks);

    // The last command comes first; a pinned one stays there. Nothing else than names is kept.
    let p = ask("")?;
    ensure!(first(&p).title == "Color the tab" && p.entries[1].title == "Next tab", "recent ones: {:?}", p.entries);
    write("dissolve the group");
    ensure!(until(|| palette().is_some_and(|p| first(&p).title == "Dissolve the group")), "{:?}", palette());
    keys(&[VK_CONTROL, b'P'.into()]);
    keys(&[VK_CONTROL, VK_BACK]);
    ensure!(until(|| palette().is_some_and(|p| p.query.is_empty())), "text not erased: {:?}", palette());
    keys(&[VK_ESCAPE]);
    gone(c, "after a pin")?;
    let p = ask("")?;
    ensure!(first(&p).title == "Dissolve the group", "pinned: {:?}", p.entries);
    keys(&[VK_ESCAPE]);
    gone(c, "Escape")?;
    let kept = || fs::read_to_string(state_dir().join("commands.txt")).unwrap_or_default();
    ensure!(kept() == "pin groups.dissolve\nused tabs.color 1\nused tabs.next 1\n", "kept: {:?}", kept());

    // Forgotten when asked, and not kept at all if the user says so.
    ask("forget the recent")?;
    keys(&[VK_RETURN]);
    gone(c, "forget")?;
    ensure!(until(|| kept() == "pin groups.dissolve\n"), "not forgotten: {:?}", kept());
    order("set recent-commands no");
    ask("previous tab")?;
    keys(&[VK_RETURN]);
    gone(b, "previous tab")?;
    ensure!(kept() == "pin groups.dissolve\n", "kept against the settings: {:?}", kept());

    // Another window in use: the commands of a group say so. A click elsewhere closes the palette.
    let d = TestWindow::new("Delta", (1000, 640, 520, 300), &[]);
    let r = d.win.rect().ok_or("Delta gone")?;
    let middle = ((r.l + r.r) / 2, r.b - 20);
    click(middle.0, middle.1);
    ensure!(until(|| win::foreground() == d.win), "Delta not active");
    let p = ask("next tab")?;
    ensure!(!first(&p).can && first(&p).detail.contains("not in a group"), "reason: {p:?}");
    let at = palette().and_then(|p| p.win.rect()).ok_or("palette gone")?;
    ensure!(!at.contains(middle.0, middle.1), "the palette covers the test window");
    click(middle.0, middle.1);
    gone(d.win, "a click elsewhere")?;

    // What was typed stayed in the palette, and out of the diagnostic log.
    for w in [&s.a, &s.b, &s.c, &d] {
        let heard = w.heard();
        ensure!(!heard.iter().any(|l| l.starts_with("key")), "typed elsewhere: {heard:?}");
    }
    let log = fs::read_to_string(state_dir().join("diagnostic.log")).unwrap_or_default().to_lowercase();
    ensure!(!log.contains("gam") && !log.contains("teal"), "the log says what was searched");
    Ok(())
}

/// Opened many times: how long it takes, and nothing left behind.
pub fn palette_lasting() -> Check {
    let s = trio()?;
    order("set palette ctrl+alt+f9");
    pause(150);
    let pid = s.app.0.id();
    let turn = |text: &str| {
        let p = ask(text)?;
        keys(&[VK_DOWN]);
        let next = palette().ok_or("palette gone")?;
        ensure!(next.entries.iter().position(|e| e.chosen) == Some(1), "the arrow chose nothing: {next:?}");
        keys(&[VK_ESCAPE]);
        gone(s.a.win, text)?;
        Ok(p)
    };
    turn("tab")?;
    turn("a")?;
    let (before, start) = (mission::handles(pid), usage(&[pid]));
    let (mut opened, mut searched) = (Vec::new(), Vec::new());
    for i in 0..40 {
        let p = turn(["tab", "group", "a", "space", "e"][i % 5])?;
        ensure!(p.found > 1, "nothing found: {p:?}");
        opened.push(p.opened);
        searched.push(p.searched);
    }
    let (after, end) = (mission::handles(pid), usage(&[pid]));
    for (what, mut all) in [("opened", opened), ("one more letter", searched)] {
        all.sort_by(f64::total_cmp);
        println!("    {what}: median {:.1} ms, slowest {:.1} ms", all[all.len() / 2], all[all.len() - 1]);
    }
    println!("    40 times: drawing {} -> {}, windows {} -> {}", before.0, after.0, before.1, after.1);
    println!("    private memory {:.1} -> {:.1} MB", start.1, end.1);
    ensure!(after.0 <= before.0 + 4 && after.1 <= before.1 + 10, "handles left behind");
    let more = (end.1 - start.1) as i32;
    ensure!(more < 3, "memory left behind");
    let quiet = usage(&[pid]).0;
    pause(8000);
    let idle = (usage(&[pid]).0 - quiet) as u32;
    println!("    closed, for 8 s: {idle} ms of processor");
    ensure!(idle < 40, "something runs while the palette is closed");
    Ok(())
}

/// With the mouse, then a group sent to another Space, a Space and a tab found from another one.
pub fn palette_spaces() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("51")?;
    let [a, b] = [("Alpha", 150), ("Beta", 420)].map(|(n, x)| TestWindow::new(n, (x, 240, 640, 420), &[]));
    let app = started_with("palette = Ctrl+Alt+F9\n", &[&a, &b])?;
    let [d, e] = [("Delta", 300), ("Epsilon", 340)].map(|(n, x)| TestWindow::new(n, (x, 300, 640, 420), &[]));
    order(&format!("group {} {}", d.win.0, e.win.0));
    tabs::settled(2)?;
    let (x, y) = groups().iter().find(|g| g.tabs[0].0 == a.win).ok_or("group lost")?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");

    // By the mouse: the line, then the Space.
    let p = ask("move the group to a space")?;
    let r = first(&p).place;
    ensure!(first(&p).title == "Move the group to a Space", "{p:?}");
    click(r.l + 80, (r.t + r.b) / 2);
    ensure!(until(|| palette().is_some_and(|p| p.step == "groups.move-to-space")), "no second step: {:?}", palette());
    write("test 51");
    ensure!(until(|| palette().is_some_and(|p| first(&p).title == format!("{PREFIX} 51"))), "{:?}", palette());
    let r = palette().map(|p| first(&p).place).unwrap_or_default();
    click(r.l + 80, (r.t + r.b) / 2);
    arrived(&desks, a.win, there)?;
    ensure!(desks.sp.current() == Some(desks.home()), "the user went along");

    // A tab that is on another Space.
    let (x, y) = groups().iter().find(|g| g.tabs[0].0 == d.win).ok_or("group lost")?.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == e.win), "Epsilon not active");
    let on = |id: u128, w: Win| until(|| Layout::read().is_some_and(|l| l.current() == id) && win::foreground() == w);
    let p = ask("beta")?;
    ensure!(first(&p).title == "Beta", "{p:?}");
    keys(&[VK_RETURN]);
    ensure!(on(there, b.win), "the tab of another Space is not in front: {}", front());
    // Back by the name of a group.
    let p = ask("delta")?;
    ensure!(first(&p).title == "Delta", "{p:?}");
    keys(&[VK_RETURN]);
    ensure!(on(desks.home(), d.win), "back: {}", front());
    let p = ask("test 51")?;
    ensure!(first(&p).title == format!("{PREFIX} 51"), "Space not found: {p:?}");
    keys(&[VK_RETURN]);
    ensure!(on(there, b.win), "the Space found is not on screen: {}", front());
    drop((app, a, b, d, e));
    desks.restore()
}

/// Runs `tabspace-cli`: its result, and what it printed on both outputs.
pub fn cli(words: &[&str]) -> (i32, String) {
    let out = Command::new(exe("tabspace-cli.exe")).args(words).creation_flags(0x0800_0000).output();
    let out = out.expect("tabspace-cli.exe next to bench.exe");
    let text = [out.stdout, out.stderr].map(|b| String::from_utf8_lossy(&b).trim().to_owned()).concat();
    (out.status.code().unwrap_or(-1), text)
}

/// Runs a command by the command line, which must accept it.
pub fn asks(words: &[&str]) -> Check {
    let (code, text) = cli(words);
    ensure!(code == 0, "{words:?}: {code} {text}");
    Ok(())
}

/// The command line: lists that change nothing, commands, refusals, results, and no start of TabSpace by itself.
pub fn command_line() -> Check {
    let says = |words: &[&str], code: i32, want: &str| {
        let (got, text) = cli(words);
        ensure!(got == code && text.contains(want), "{words:?}: {got} {text:?} instead of {code} {want:?}");
        Ok(text)
    };
    // Without TabSpace: what the commands are, and nothing is started.
    says(&["command", "list"], 0, "tabs.next")?;
    says(&["command", "help", "tabs.color"], 0, "teal")?;
    says(&["groups", "list"], 3, "not running")?;
    says(&["tabs", "next"], 3, "not running")?;
    ensure!(!until_short(|| order("dump nul")), "TabSpace was started by a command line");

    let s = trio()?;
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    let files = || {
        let of = |f: &str| fs::read_to_string(state_dir().join(f)).unwrap_or_default();
        (of("groups.txt"), of("settings.txt"), of("commands.txt"))
    };
    pause(400);
    let before = files();
    let text = says(&["tabs", "list"], 0, "APPLICATION")?;
    ensure!(text.lines().count() == 4 && !text.contains("Alpha"), "a title is shown without being asked: {text}");
    says(&["tabs", "list", "--titles"], 0, "Alpha")?;
    let text = says(&["groups", "list", "--json"], 0, "\"tabs\": 3")?;
    ensure!(text.contains("\"in use\": true"), "group in use: {text}");
    says(&["spaces", "list"], 0, "CURRENT")?;
    says(&["workspaces", "list", "--json"], 0, "[]")?;
    says(&["command", "check", "tabs.next"], 0, "can run")?;
    says(&["command", "check", "tabs.new-group"], 1, "Choose several tabs")?;
    ensure!(files() == before && win::foreground() == a, "a list changed something");

    let reach = |w: Win, what: &str| {
        ensure!(until(|| win::foreground() == w), "{what}: {}", front());
        Ok(())
    };
    says(&["tabs", "next"], 0, "Done")?;
    reach(b, "tabs next")?;
    says(&["tabs", "last-used"], 0, "Done")?;
    reach(a, "tabs last-used")?;
    says(&["tabs", "go-to", "3", "--json"], 0, "\"result\": \"done\"")?;
    reach(c, "tabs go-to")?;
    says(&["tabs", "color", "green"], 0, "Done")?;
    ensure!(until(|| one().is_ok_and(|g| g.marks[2].1 == "green")), "not colored: {:?}", one()?.marks);
    // 0.5.2 answered "Done" and changed nothing.
    let size = |want| until(|| one().is_ok_and(|g| g.stance.size == want));
    says(&["appearance", "bar-size", "icons"], 0, "Done")?;
    ensure!(size(BarSize::Icons), "size of the tabs: {:?}", one()?.stance);
    says(&["appearance", "bar-size", "default"], 0, "Done")?;
    ensure!(size(BarSize::Normal), "usual size of the tabs: {:?}", one()?.stance);
    says(&["tabs", "go-to", "8"], 1, "no tab number 8")?;
    says(&["tabs", "nxt"], 2, "Did you mean tabs.next?")?;
    says(&["groups", "activate", "Nowhere"], 1, "Nothing is named")?;
    says(&["workspace", "restore", "Nothing"], 1, "Nothing is named")?;
    says(&["tabs", "next", "a\u{1f}b"], 2, "cannot be typed")?;

    // What closes something waits for a word more.
    says(&["tabs", "close"], 5, "--yes")?;
    pause(200);
    ensure!(c.exists() && one()?.tabs.len() == 3, "closed without --yes");

    // Another window in use: nothing is done to a group that nobody named.
    order(&format!("rename {} Work", a.0));
    let d = TestWindow::new("Delta", (1000, 500, 520, 360), &[]);
    let r = d.win.rect().ok_or("Delta gone")?;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    reach(d.win, "Delta")?;
    says(&["tabs", "next"], 1, "not in a group")?;
    ensure!(one()?.active == Some(c), "a group that is not in use changed");
    says(&["tabs", "sort", "name-down", "--group", "work"], 0, "Done")?;
    ensure!(until(|| one().is_ok_and(|g| tabs::order_of(&g) == [c, b, a])), "not sorted: {:?}", one());
    // As from a shell in use, which may bring a window to the front. The bench has no window: Alt gives it this right.
    keys(&[VK_MENU]);
    keys(&[VK_MENU]);
    says(&["groups", "activate", "Work"], 0, "Done.")?;
    reach(c, "groups activate")?;
    says(&["palette"], 0, "Done")?;
    ensure!(until(|| palette().is_some()), "no palette");
    says(&["palette"], 0, "Done")?;
    gone(c, "palette again")?;

    // Damaged or foreign messages do nothing.
    ensure!(foreign_question() && until(|| order("dump nul")), "TabSpace does not answer any more");
    ensure!(tabs::order_of(&one()?) == [c, b, a], "a foreign message did something");

    let mut times: Vec<f64> = Vec::new();
    for _ in 0..30 {
        let start = Instant::now();
        let (code, _) = cli(&["spaces", "list"]);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        ensure!(code == 0, "no answer among many");
    }
    times.sort_by(f64::total_cmp);
    println!(
        "    question and answer, with the start of the program: median {:.1} ms, slowest {:.1} ms",
        times[15], times[29]
    );
    says(&["application", "quit", "--yes"], 0, "Done")?;
    let mut app = s.app;
    ensure!(until(|| matches!(app.0.try_wait(), Ok(Some(_)))), "still running");
    Ok(())
}

/// Something that should not happen, looked for during a moment only.
fn until_short(f: impl Fn() -> bool) -> bool {
    (0..5).any(|_| {
        pause(100);
        f()
    })
}

/// Sends questions that no `tabspace-cli` would send. True if none of them was accepted as text.
fn foreign_question() -> bool {
    use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COPYDATA};
    let to = reliability::control();
    let send = |mark: usize, bytes: &[u8]| {
        let d = COPYDATASTRUCT { dwData: mark, cbData: bytes.len() as u32, lpData: bytes.as_ptr().cast_mut().cast() };
        let mut out = 0;
        // SAFETY: `d` and `bytes` live during the synchronous send, to the TabSpace of the bench.
        unsafe {
            SendMessageTimeoutW(to.hwnd(), WM_COPYDATA, 0, (&raw const d) as isize, SMTO_ABORTIFHUNG, 1000, &mut out)
        };
        out != 0
    };
    // Without a window that waits: accepted as text, then refused.
    send(1, b"tabs\x1fsort\x1fname");
    let bad = send(1, &[0xff, 0xfe, 0x80]);
    let long = send(1, &vec![b'a'; 100_000]);
    pause(200);
    !bad && !long
}
