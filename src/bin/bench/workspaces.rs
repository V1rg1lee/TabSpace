//! Scenarios of the saved workspaces, with programs of the bench under several names.

use super::spaces::{Desktops, PREFIX, group_with};
use super::*;
use std::collections::HashSet;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_DELETE, VK_ESCAPE, VK_F2, VK_TAB};

/// The same test window under another name: another application, for TabSpace.
fn program(name: &str) -> PathBuf {
    let to = exe(&format!("test-{name}.exe"));
    let same = |a: &fs::Metadata, b: &fs::Metadata| a.len() == b.len() && a.modified().ok() == b.modified().ok();
    let from = exe("test-window.exe");
    let done = fs::metadata(&from).is_ok_and(|a| fs::metadata(&to).is_ok_and(|b| same(&a, &b)));
    if !done {
        fs::copy(&from, &to).expect("copy of the test window");
    }
    to
}

pub fn open(name: &str, title: &str, at: (i32, i32, i32, i32)) -> TestWindow {
    TestWindow::with(&program(name), title, at, &[])
}

/// Windows of the bench started by TabSpace: nobody else would close them.
struct Started {
    before: HashSet<Win>,
}

impl Started {
    fn watch() -> Self {
        Self { before: win::applications().into_iter().collect() }
    }
    fn all(&self) -> Vec<Win> {
        let ours = |w: &Win| w.class().starts_with(isolation::TEST_CLASS) && !self.before.contains(w);
        win::applications().into_iter().filter(ours).collect()
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        for w in self.all() {
            reliability::kill(w.owner_ids().0);
        }
    }
}

fn files() -> Vec<(String, String)> {
    let all = fs::read_dir(state_dir().join("profiles")).into_iter().flatten().flatten();
    let mut all: Vec<_> =
        all.filter_map(|e| Some((e.file_name().into_string().ok()?, fs::read_to_string(e.path()).ok()?))).collect();
    all.sort();
    all
}

/// Saves, and gives the text of the only new file.
fn saved(line: &str) -> Result<String, String> {
    let before = files();
    order(line);
    ensure!(until(|| files() != before), "nothing saved by {line}");
    pause(50);
    files().into_iter().find(|f| !before.contains(f)).map(|f| f.1).ok_or_else(|| "no new file".into())
}

/// End of a restoration: its lines, each with `ok` or `problem` first.
fn results(seconds: u64) -> Result<Vec<String>, String> {
    let t = Instant::now();
    loop {
        let d = dump();
        if d.lines().any(|l| l.starts_with("restoration over=true")) {
            return Ok(d.lines().filter_map(|l| l.strip_prefix("result ")).map(str::to_owned).collect());
        }
        ensure!(t.elapsed().as_secs() < seconds, "still restoring after {seconds} s: {d}");
        pause(60);
    }
}

fn aligned(w: Win) -> Result<GroupView, String> {
    ensure!(until(|| group_with(w).is_some_and(|g| g.aligned())), "not aligned: {:?}", group_with(w));
    group_with(w).ok_or_else(|| "group lost".into())
}

fn tabs(g: &GroupView) -> Vec<Win> {
    g.tabs.iter().map(|t| t.0).collect()
}

/// Saving changes nothing on screen, and keeps no title.
pub fn save() -> Check {
    let e = open("editor", "Secret plan.txt", (150, 220, 800, 520));
    let t = open("terminal", "Private title", (420, 300, 620, 420));
    let m = open("mail", "Someone", (980, 260, 500, 400));
    let app = Instance::start();
    order(&format!("group {} {}", e.win.0, t.win.0));
    order(&format!("rename {} Development", e.win.0));
    let g = aligned(e.win)?;
    ensure!(g.name == "Development", "{g:?}");
    let place = |w: Win| (w.rect(), w.minimized(), w.zoomed());
    let before = [e.win, t.win, m.win].map(place);
    let front = win::foreground();
    let text = saved("workspace save My work")?;
    ensure!([e.win, t.win, m.win].map(place) == before, "saving moved a window");
    ensure!(win::foreground() == front, "saving changed the window in front");
    for word in ["Secret", "Private", "Someone", &e.win.0.to_string()] {
        ensure!(!text.contains(word), "the file contains {word}: {text}");
    }
    for word in ["tabspace-profile 1", "name = My work", "name = Development", "test-editor.exe", "test-mail.exe"] {
        ensure!(text.contains(word), "the file misses {word}: {text}");
    }
    ensure!(text.matches("[group]").count() == 2 && text.matches("[app]").count() == 3, "content: {text}");
    // The group alone, then again with the same name.
    let alone = saved(&format!("workspace save-group {} My work", t.win.0))?;
    ensure!(alone.contains("name = My work 2") && !alone.contains("test-mail.exe"), "group alone: {alone}");
    saved("workspace duplicate My work")?;
    ensure!(files().len() == 3, "files: {}", files().len());
    // Updated after a change: the terminal comes first.
    order(&format!("group {} {}", t.win.0, m.win.0));
    pause(400);
    let text = saved("workspace update My work")?;
    ensure!(files().len() == 3, "updating added a file");
    ensure!(text.contains("name = My work\n") || text.contains("name = My work\r\n"), "renamed by an update: {text}");
    // A file of a later version is left alone.
    let odd = state_dir().join("profiles").join("later.txt");
    fs::write(&odd, "tabspace-profile 99\nname = Later\n").map_err(|e| e.to_string())?;
    order("workspace update Later");
    pause(200);
    ensure!(fs::read_to_string(&odd).is_ok_and(|t| t.contains("99")), "a later file was changed");
    drop(app);
    Ok(())
}

/// Windows that are open take their place again: group, order, active tab, dimensions. The others do not move.
pub fn restore() -> Check {
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let b = open("browser", "Three", (300, 260, 700, 460));
    let m = open("mail", "Four", (980, 260, 500, 400));
    let app = Instance::start();
    order(&format!("group {} {} {}", e.win.0, t.win.0, b.win.0));
    order(&format!("rename {} Development", e.win.0));
    let g = aligned(e.win)?;
    let (x, y) = g.tab_point(1);
    click(x, y);
    ensure!(until(|| win::foreground() == t.win), "Two not active");
    saved("workspace save Dev")?;
    let mail = m.win.rect();
    drop(app);
    pause(600);

    // Another run: the group is gone, the browser has another window and another title, two more windows are open.
    drop(b);
    let b = open("browser", "Another page", (60, 80, 900, 600));
    let z = open("notes", "Unrelated", (700, 120, 420, 300));
    let app = Instance::start_with_workspaces();
    for (w, x) in [(e.win, 40), (t.win, 500), (m.win, 120)] {
        // SAFETY: windows of our own test programs.
        unsafe { SetWindowPos(w.hwnd(), std::ptr::null_mut(), x, 500, 520, 330, SWP_NOACTIVATE) };
    }
    let scattered = [e.win, t.win, b.win, m.win].map(|w| w.rect());
    let still = z.win.rect();
    order("workspace preview Dev");
    ensure!(until(|| dump().contains("seat ")), "no preview: {}", dump());
    ensure!([e.win, t.win, b.win, m.win].map(|w| w.rect()) == scattered, "the preview moved a window");
    ensure!(groups().is_empty(), "the preview made a group");

    let began = Instant::now();
    order("workspace restore Dev");
    let lines = results(15)?;
    println!("    restored in {} ms: {}", began.elapsed().as_millis(), lines.join("; "));
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    let back = aligned(e.win)?;
    ensure!(tabs(&back) == [e.win, t.win, b.win], "tabs: {back:?}");
    ensure!(back.name == "Development" && back.active == Some(t.win), "name or active tab: {back:?}");
    ensure!(back.frame.close_to(g.frame, 1), "at {:?} instead of {:?}", back.frame, g.frame);
    ensure!(until(|| m.win.rect() == mail), "the window alone is at {:?} instead of {mail:?}", m.win.rect());
    ensure!(z.win.rect() == still && group_with(z.win).is_none(), "an unrelated window was touched");
    bar_ok(&back)?;

    // Again: everything is there already, nothing is made twice.
    order("workspace restore Dev");
    pause(150);
    results(15)?;
    ensure!(groups().len() == 1 && tabs(&aligned(e.win)?).len() == 3, "restored twice: {:?}", groups());

    // Undone twice in a row does nothing more than once: only the last one is remembered.
    order(&format!("dissolve {}", e.win.0));
    pause(100);
    drop(app);
    Ok(())
}

/// Undoing gives back the places of before.
fn undo_gives(all: &[(Win, Option<Rect>)]) -> Check {
    order("workspace undo");
    pause(150);
    let lines = results(15)?;
    let back = || all.iter().all(|(w, r)| w.visible_rect() == *r);
    ensure!(
        until(back),
        "after undoing: {:?} instead of {all:?} ({lines:?})",
        all.iter().map(|x| x.0.visible_rect()).collect::<Vec<_>>()
    );
    Ok(())
}

/// A workspace over two Spaces, whose windows were all brought to one, then without its second Space.
pub fn over_spaces() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("work")?;
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let m = open("mail", "Three", (980, 260, 500, 400));
    let n = open("notes", "Four", (700, 120, 420, 300));
    let app = Instance::start();
    order(&format!("group {} {}", e.win.0, t.win.0));
    aligned(e.win)?;
    order(&format!("space {} id {there:x}", e.win.0));
    spaces::arrived(&desks, e.win, there)?;
    ensure!(desks.sp.move_window(n.win, there), "Four not moved");
    ensure!(until(|| n.win.cloaked()), "Four still here");
    let text = saved(&format!("workspace save-spaces {:x},{there:x} Two places", desks.home()))?;
    ensure!(text.matches("[space]").count() == 2 && text.matches("[group]").count() == 3, "content: {text}");

    // All back here, and apart.
    order(&format!("space {} id {:x}", e.win.0, desks.home()));
    spaces::arrived(&desks, e.win, desks.home())?;
    order(&format!("dissolve {}", e.win.0));
    ensure!(desks.sp.move_window(n.win, desks.home()), "Four not brought back");
    ensure!(until(|| !n.win.cloaked() && groups().is_empty()), "not apart");
    pause(400);
    let all = [e.win, t.win, m.win, n.win].map(|w| (w, w.visible_rect()));
    order("workspace restore Two places");
    let lines = results(20)?;
    println!("    {}", lines.join("; "));
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    let g = spaces::arrived(&desks, e.win, there)?;
    ensure!(tabs(&g) == [e.win, t.win], "{g:?}");
    ensure!(desks.sp.desktop_of(n.win) == there, "Four is not on its Space");
    ensure!(desks.sp.desktop_of(m.win) == desks.home(), "Three left");
    ensure!(desks.sp.current() == Some(desks.home()), "the user was taken away");
    undo_gives(&all)?;
    ensure!(until(|| groups().is_empty()), "the group stays after undoing: {:?}", groups());
    ensure!([e.win, t.win, n.win].iter().all(|w| desks.sp.desktop_of(*w) == desks.home()), "a window stayed there");

    // Its Space is gone: said, and created only if asked.
    ensure!(desks.sp.remove(there, desks.home()), "Space not removed");
    ensure!(until(|| desks.sp.count() == Some(desks.before_count())), "Space still there");
    pause(300);
    order("workspace restore Two places");
    pause(150);
    let lines = results(20)?;
    ensure!(lines.iter().filter(|l| l.starts_with("problem")).count() == 2, "missing Space not told: {lines:?}");
    ensure!(desks.sp.count() == Some(desks.before_count()), "a Space was created without being asked");
    ensure!(groups().is_empty(), "windows without a Space were grouped");
    order("workspace restore create Two places");
    pause(150);
    let lines = results(20)?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    ensure!(desks.sp.count() == Some(desks.before_count() + 1), "one Space expected");
    let new = desks.sp.desktop_of(e.win);
    let named = tabspace::spaces::Layout::read()
        .is_some_and(|l| l.desktops().iter().any(|d| d.id == new && d.name == format!("{PREFIX} work")));
    ensure!(new != desks.home() && named, "the new Space has another name");
    ensure!(desks.sp.desktop_of(n.win) == new, "two Spaces for one");
    drop(app);
    desks.restore()
}

/// What is missing starts only when asked. A program that shows nothing is not a success.
pub fn launch() -> Check {
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let s = open("splash", "Three", (300, 260, 700, 460));
    let q = open("silent", "Four", (980, 260, 500, 400));
    let app = Instance::start();
    order(&format!("group {} {} {}", e.win.0, t.win.0, s.win.0));
    order(&format!("rename {} Development", e.win.0));
    let g = aligned(e.win)?;
    saved("workspace save Dev")?;
    drop((t, s, q));
    pause(500);
    let started = Started::watch();
    order("workspace restore Dev");
    pause(150);
    let lines = results(10)?;
    ensure!(started.all().is_empty(), "started without being asked");
    ensure!(lines.iter().any(|l| l.starts_with("problem") && l.contains("not open")), "{lines:?}");

    let began = Instant::now();
    order("workspace restore launch Dev");
    ensure!(until(|| dump().contains("restoration over=false")), "not started");
    let grouped = || group_with(e.win).is_some_and(|g| g.tabs.len() == 3 && g.aligned());
    while !grouped() && began.elapsed().as_secs() < 12 {
        pause(50);
    }
    let v = group_with(e.win).ok_or("no group")?;
    println!("    two applications started and grouped in {} ms", began.elapsed().as_millis());
    ensure!(v.tabs.len() == 3 && v.name == "Development" && v.frame.close_to(g.frame, 1), "{v:?}");
    let classes: Vec<String> = v.tabs.iter().map(|t| t.0.class()).collect();
    ensure!(classes.iter().all(|c| c == "TabSpaceTestWindow"), "the announcement was taken: {classes:?}");
    let programs: Vec<String> = v.tabs.iter().filter_map(|t| win::process_path(t.0.owner_ids().0)).collect();
    ensure!(
        ["editor", "terminal", "splash"].iter().zip(&programs).all(|(n, p)| p.ends_with(&format!("test-{n}.exe"))),
        "order: {programs:?}"
    );
    let lines = results(40)?;
    ensure!(lines.iter().any(|l| l.starts_with("problem") && l.contains("no new window")), "{lines:?}");
    ensure!(started.all().len() == 2, "{} windows started", started.all().len());

    // Nothing is missing any more, but the silent one: the others do not start twice.
    order("workspace restore Dev");
    pause(150);
    results(10)?;
    ensure!(started.all().len() == 2, "started twice");
    drop(started);
    drop(app);
    Ok(())
}

/// Cancelled while an application is awaited: it stops at once, and undoing gives the places back.
pub fn cancel() -> Check {
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let q = open("silent", "Three", (980, 260, 500, 400));
    let app = Instance::start();
    order(&format!("group {} {}", e.win.0, t.win.0));
    aligned(e.win)?;
    saved("workspace save Dev")?;
    order(&format!("dissolve {}", e.win.0));
    drop(q);
    pause(500);
    let all = [e.win, t.win].map(|w| (w, w.visible_rect()));
    let started = Started::watch();
    order("workspace restore launch Dev");
    ensure!(until(|| group_with(e.win).is_some_and(|g| g.aligned())), "what is open does not wait for the rest");
    ensure!(dump().contains("restoration over=false"), "already over");
    // One of the windows closes at this moment.
    let began = Instant::now();
    order("workspace cancel");
    let lines = results(5)?;
    ensure!(began.elapsed().as_secs() < 3, "cancelled in {} ms", began.elapsed().as_millis());
    ensure!(lines.iter().any(|l| l.contains("Cancelled")), "{lines:?}");
    undo_gives(&all)?;
    ensure!(until(|| groups().is_empty()), "still grouped");
    drop(started);
    drop(app);
    Ok(())
}

/// TabSpace dies in the middle of a restoration: every window comes back and stays reachable.
pub fn crash() -> Check {
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let q = open("silent", "Three", (980, 260, 500, 400));
    let mut app = Instance::start();
    order(&format!("group {} {}", e.win.0, t.win.0));
    aligned(e.win)?;
    saved("workspace save Dev")?;
    order(&format!("dissolve {}", e.win.0));
    drop(q);
    pause(500);
    let all = [e.win, t.win].map(|w| (w, w.rect()));
    order("workspace restore launch Dev");
    ensure!(until(|| group_with(e.win).is_some_and(|g| g.aligned())), "nothing restored");
    ensure!(dump().contains("restoration over=false"), "already over");
    app.0.kill().map_err(|e| e.to_string())?;
    let back = || all.iter().all(|(w, r)| w.rect() == *r && w.visible() && !w.minimized());
    ensure!(until(back), "not returned: {:?}", all.iter().map(|x| x.0.rect()).collect::<Vec<_>>());
    ensure!(until(|| !journal_path().exists()), "journal not removed");
    // The workspace is still there.
    let app = Instance::start_with_workspaces();
    order("workspace restore Dev");
    results(10)?;
    aligned(e.win)?;
    drop(app);
    Ok(())
}

/// Element of the workspace manager.
#[derive(Debug, Clone)]
struct Item {
    focus: bool,
    kind: String,
    r: Rect,
    text: String,
    detail: String,
}

fn items() -> Vec<Item> {
    let one = |l: &str| {
        let mut w = l.strip_prefix("item ")?.splitn(4, ' ');
        let (focus, kind, r) = (w.next()? == "*", w.next()?.to_owned(), rect(w.next()?));
        let (text, detail) = w.next()?.split_once(" | ")?;
        Some(Item { focus, kind, r, text: text.into(), detail: detail.into() })
    };
    dump().lines().filter_map(one).collect()
}

fn manager() -> Option<Win> {
    dump().lines().find_map(|l| l.strip_prefix("manager ")?.split(' ').next()?.parse().ok()).map(Win)
}

fn titled(text: &str) -> bool {
    dump().lines().any(|l| l.starts_with("manager ") && l.split_once("title=").is_some_and(|t| t.1.contains(text)))
}

fn find(text: &str) -> Result<Item, String> {
    let get = || items().into_iter().find(|i| i.text == text && !["text", "bad"].contains(&i.kind.as_str()));
    ensure!(
        until(|| get().is_some()),
        "no element \"{text}\": {:?}",
        items().iter().map(|i| &i.text).collect::<Vec<_>>()
    );
    get().ok_or_else(|| "element lost".into())
}

fn press_on(text: &str) -> Check {
    let r = find(text)?.r;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    pause(80);
    Ok(())
}

fn picture(name: &str) -> Check {
    if env::var_os("BENCH_SHOTS").is_none() {
        return Ok(());
    }
    pause(150);
    let r = manager().and_then(Win::rect).ok_or("no manager")?;
    demo::shot(name, r)
}

fn write(text: &[u8]) -> Check {
    ensure!(until(|| win::foreground().class() == "TabSpaceRename"), "no field: {}", front());
    for k in text {
        keys(&[(*k).into()]);
    }
    keys(&[VK_RETURN]);
    ensure!(until(|| Some(win::foreground()) == manager()), "the keyboard did not go back to the manager: {}", front());
    Ok(())
}

/// Opens the manager. Windows refuses the keyboard to a window opened by a command: a click on its title gives it, as the
/// menu of the icon would have done.
fn manage() -> Check {
    order("workspace manage");
    ensure!(until(|| manager().is_some_and(Win::visible)), "no manager");
    let r = manager().and_then(Win::rect).ok_or("no manager")?;
    click((r.l + r.r) / 2, r.t + 16);
    ensure!(until(|| Some(win::foreground()) == manager()), "the manager does not have the keyboard: {}", front());
    Ok(())
}

/// The whole life of a workspace in its window, with the mouse then with the keyboard.
pub fn managed() -> Check {
    let e = open("editor", "Notes", (150, 220, 800, 520));
    let t = open("terminal", "Shell", (420, 300, 620, 420));
    let m = open("mail", "Inbox", (980, 260, 500, 400));
    let app = Instance::start();
    order(&format!("group {} {}", e.win.0, t.win.0));
    order(&format!("rename {} Development", e.win.0));
    let g = aligned(e.win)?;
    manage()?;
    picture("workspaces-empty")?;

    press_on("Save what is open\u{2026}")?;
    ensure!(titled("Save a workspace"), "no page to save");
    // The first line that can be pressed is the name.
    let name = items().into_iter().find(|i| i.detail.starts_with("Enter or click")).ok_or("no name")?;
    click(name.r.l + 60, (name.r.t + name.r.b) / 2);
    write(b"STUDY")?;
    ensure!(until(|| items().iter().any(|i| i.text.eq_ignore_ascii_case("study"))), "name not typed: {:?}", items());
    picture("workspaces-save")?;
    press_on("Save")?;
    ensure!(until(|| files().len() == 1), "not saved");
    ensure!(until(|| find("Rename").is_ok()), "the new workspace is not shown");
    let file = || files().first().map(|f| f.1.clone()).unwrap_or_default();
    press_on("Code")?;
    ensure!(until(|| file().contains("icon = code")), "icon not kept: {}", file());
    press_on("Offer to start the applications that are missing")?;
    ensure!(until(|| file().contains("launch = yes\ncreate")), "preference not kept: {}", file());
    picture("workspaces-detail")?;

    // What will happen is shown, then done, then undone.
    order(&format!("dissolve {}", e.win.0));
    pause(400);
    let before = [e.win, t.win, m.win].map(|w| (w, w.visible_rect()));
    drop(t);
    ensure!(
        until(|| win::applications().iter().all(|w| w.class() != "TabSpaceTestWindow" || *w != before[1].0)),
        "open"
    );
    let started = Started::watch();
    press_on("Restore\u{2026}")?;
    ensure!(until(|| titled("?")), "no preview");
    ensure!(items().iter().any(|i| i.detail.starts_with("Already open: Notes")), "{:?}", items());
    ensure!(
        items().iter().any(|i| i.detail.starts_with("Will start") && i.detail.contains("test-terminal")),
        "{:?}",
        items()
    );
    ensure!(groups().is_empty(), "restored before being asked");
    picture("workspaces-preview")?;
    press_on("Restore")?;
    pause(200);
    picture("workspaces-progress")?;
    let lines = results(20)?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    let v = aligned(e.win)?;
    ensure!(v.tabs.len() == 2 && v.frame.close_to(g.frame, 1) && started.all().len() == 1, "{v:?}");
    picture("workspaces-restored")?;
    press_on("Undo")?;
    pause(200);
    results(10)?;
    ensure!(until(|| groups().is_empty() && e.win.visible_rect() == before[0].1), "not undone");
    ensure!(started.all().len() == 1, "undoing closed an application");
    press_on("Close")?;
    ensure!(until(|| manager().is_none()), "still open");
    drop(started);

    // With the keyboard alone.
    manage()?;
    let focus = || items().into_iter().find(|i| i.focus).map(|i| i.text).unwrap_or_default();
    let reach = |text: &str, key: u16| {
        (0..12).any(|_| {
            focus().eq_ignore_ascii_case(text) || {
                keys(&[key]);
                pause(30);
                false
            }
        })
    };
    ensure!(reach("study", VK_UP), "the arrows do not reach the workspace: {}", focus());
    keys(&[VK_F2]);
    write(b"PLAY")?;
    ensure!(until(|| file().to_lowercase().contains("name = play")), "not renamed: {}", file());
    ensure!(reach("play", VK_TAB), "{}", focus());
    keys(&[VK_RETURN]);
    ensure!(until(|| find("Duplicate").is_ok()), "Enter does not open it");
    press_on("Duplicate")?;
    ensure!(until(|| files().len() == 2), "not duplicated");
    keys(&[VK_DELETE]);
    ensure!(until(|| titled("Delete this workspace")), "Delete does not ask: {} {}", front(), dump());
    ensure!(files().len() == 2, "deleted without asking");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| find("Duplicate").is_ok()) && files().len() == 2, "Escape does not keep it");
    keys(&[VK_DELETE]);
    ensure!(until(|| titled("Delete this workspace")), "Delete does not ask again");
    press_on("Delete")?;
    ensure!(until(|| files().len() == 1), "not deleted");
    ensure!(until(|| titled("Workspaces")), "not back to the list");
    picture("workspaces-list")?;
    keys(&[VK_ESCAPE]);
    ensure!(until(|| manager().is_none()), "Escape does not close");
    drop(app);
    Ok(())
}

/// A file from someone else: checked, shown, and nothing starts by itself.
pub fn import() -> Check {
    let e = open("editor", "One", (150, 220, 800, 520));
    let app = Instance::start();
    saved("workspace save Mine")?;
    let out = state_dir().join("shared.tabspace");
    order(&format!("workspace export {} Mine", out.display()));
    ensure!(until(|| out.exists()), "not exported");
    let text = fs::read_to_string(&out).map_err(|e| e.to_string())?;
    let me = env::var("USERNAME").unwrap_or_else(|_| "?".into());
    ensure!(!text.contains("id = ") && !text.contains("model = ") && !text.contains(&me), "it says too much: {text}");
    // The same, with everything a hostile author could add.
    let nasty = text
        .replace("launch = no", "launch = yes")
        .replace("program = test-editor.exe", "program = ..\\..\\evil.exe")
        .replace("name = Mine", "name = Gift\u{202e}\u{7}")
        + "\n[space]\nname = More\n[group]\nframe = 0 0 900 700\n[app]\nprogram = test-terminal.exe\nplace = \\\\server\\share\\test-terminal.exe\nlaunch = yes\narguments = /c calc\n[rule]\nname = Take all\non = yes\nprogram = test-editor.exe\naction = group\ngroup = Evil\n";
    fs::write(&out, nasty).map_err(|e| e.to_string())?;
    let got = saved(&format!("workspace import {}", out.display()))?;
    for word in ["launch = yes", "evil", "server", "calc", "on = yes", "\u{202e}"] {
        ensure!(!got.contains(word), "kept {word}: {got}");
    }
    ensure!(got.contains("test-terminal.exe"), "{got}");
    let name = got.lines().find_map(|l| l.strip_prefix("name = ")).unwrap_or("?").to_owned();
    let started = Started::watch();
    order(&format!("workspace restore launch {name}"));
    pause(200);
    results(10)?;
    pause(500);
    ensure!(started.all().is_empty(), "an imported workspace started something");
    // Files that are not workspaces.
    let count = files().len();
    for bad in ["", "MZ\u{0}\u{1}", "tabspace-profile 7\nname = X\n", "tabspace-profile 1\nname = Empty\n"] {
        fs::write(&out, bad).map_err(|e| e.to_string())?;
        order(&format!("workspace import {}", out.display()));
    }
    fs::write(&out, vec![b'a'; 3_000_000]).map_err(|e| e.to_string())?;
    order(&format!("workspace import {}", out.display()));
    pause(300);
    ensure!(files().len() == count, "a file that is no workspace was imported");
    drop((app, e));
    Ok(())
}
