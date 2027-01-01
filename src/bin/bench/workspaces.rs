//! Scenarios of the saved workspaces, with programs of the bench under several names.

use super::spaces::{Desktops, PREFIX, group_with};
use super::*;
use std::collections::HashSet;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, VK_DELETE, VK_ESCAPE, VK_F2, VK_RETURN, VK_TAB,
};

/// The same test window under another name: another application, for TabSpace.
pub fn program(name: &str) -> PathBuf {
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
pub fn saved(line: &str) -> Result<String, String> {
    let before = files();
    order(line);
    ensure!(until(|| files() != before), "nothing saved by {line}");
    pause(50);
    files().into_iter().find(|f| !before.contains(f)).map(|f| f.1).ok_or_else(|| "no new file".into())
}

/// End of a restoration: its lines, each with `ok` or `problem` first.
pub fn results(seconds: u64) -> Result<Vec<String>, String> {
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

pub fn aligned(w: Win) -> Result<GroupView, String> {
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
    let (x, y) = g.tab_point(1)?;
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

/// Applications started from the "+" button. Only a new window joins: not an announcement, not a window that was already
/// there, and an application that shows nothing is told.
pub fn open_in_group() -> Check {
    let e = open("editor", "One", (150, 220, 800, 520));
    let s = open("splash", "Two", (420, 300, 620, 420));
    let one = open("single", "Three", (300, 260, 700, 460));
    let apart = open("single", "Single", (980, 260, 500, 400));
    let q = open("silent", "Four", (980, 560, 500, 400));
    let app = Instance::start();
    // The silent one is known by a workspace only.
    order(&format!("group {} {}", e.win.0, q.win.0));
    aligned(e.win)?;
    saved("workspace save Dev")?;
    order(&format!("dissolve {}", e.win.0));
    drop(q);
    pause(400);
    order(&format!("group {} {} {}", e.win.0, s.win.0, one.win.0));
    let start = aligned(e.win)?;
    let started = Started::watch();
    let last = || dump().lines().find_map(|l| l.strip_prefix("launches ").map(str::to_owned)).unwrap_or_default();
    let count = || group_with(e.win).map_or(0, |g| g.tabs.len());

    // From the menu, as the user does: Windows then lets the new window come to the front. The first letter chooses the
    // first application.
    let plus = start.layout().plus;
    move_to((plus.l + plus.r) / 2, (plus.t + plus.b) / 2);
    button(MOUSEEVENTF_RIGHTDOWN);
    button(MOUSEEVENTF_RIGHTUP);
    pause(250);
    keys(&[u16::from(b'T')]);
    keys(&[VK_RETURN]);
    let began = Instant::now();
    ensure!(until(|| count() == 4), "no fourth tab: {}", last());
    println!("    new window grouped in {} ms", began.elapsed().as_millis());
    let v = aligned(e.win)?;
    let new = v.tabs[3].0;
    ensure!(started.all() == [new], "another window was taken");
    ensure!(until(|| win::foreground() == new), "the new tab is not in front");
    ensure!(v.id == start.id && v.frame.close_to(start.frame, 1), "the group changed: {v:?}");

    // It announces itself with a window that must be left alone.
    order(&format!("open-in {} test-splash.exe", e.win.0));
    let t = Instant::now();
    while count() < 5 && t.elapsed().as_secs() < 10 {
        pause(50);
    }
    let v = aligned(e.win)?;
    ensure!(v.tabs.len() == 5, "no fifth tab: {}", last());
    ensure!(v.tabs[4].0.class() == "TabSpaceTestWindow", "the announcement was taken: {}", v.tabs[4].0.class());

    // This one only shows the window it already had: it stays where the user put it.
    let place = apart.win.rect();
    order(&format!("open-in {} test-single.exe", e.win.0));
    let t = Instant::now();
    while !last().contains("already open") && t.elapsed().as_secs() < 12 {
        pause(100);
    }
    ensure!(last().contains("already open"), "not told: {}", last());
    ensure!(count() == 5 && group_with(apart.win).is_none(), "a window of the user was taken");
    ensure!(apart.win.rect() == place, "a window of the user was moved");

    // Not offered, not started.
    order(&format!("open-in {} notepad.exe", e.win.0));
    pause(300);
    ensure!(last().contains("waiting=0"), "started: {}", last());

    // Nothing comes. It is told once, and the group works meanwhile.
    order(&format!("open-in {} test-silent.exe", e.win.0));
    ensure!(until(|| last().contains("waiting=1")), "not offered: {}", last());
    order(&format!("open-in {} test-silent.exe", e.win.0));
    ensure!(until(|| last().contains("one thing at a time")), "started twice: {}", last());
    let (x, y) = group_with(e.win).ok_or("group lost")?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == e.win), "the tabs wait for the application: {}, {}", front(), last());
    let t = Instant::now();
    while last().contains("waiting=1") && t.elapsed().as_secs() < 40 {
        pause(200);
    }
    ensure!(last().contains("waiting=0") && last().contains("no new window"), "not told: {}", last());
    ensure!(count() == 5, "the group changed");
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
pub struct Item {
    pub focus: bool,
    pub kind: String,
    pub r: Rect,
    pub text: String,
    pub detail: String,
}

pub fn items() -> Vec<Item> {
    let one = |l: &str| {
        let mut w = l.strip_prefix("item ")?.splitn(4, ' ');
        let (focus, kind, r) = (w.next()? == "*", w.next()?.to_owned(), rect(w.next()?));
        let (text, detail) = w.next()?.split_once(" | ")?;
        // Invisible marks around a name, in a language read from right to left.
        let bare = |t: &str| t.replace(['\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}'], "");
        Some(Item { focus, kind, r, text: bare(text), detail: bare(detail) })
    };
    let text = dump();
    match shown_in(&text) {
        // Moved just now: its elements are elsewhere.
        Some(w) if step_aside(w) => dump().lines().filter_map(one).collect(),
        _ => text.lines().filter_map(one).collect(),
    }
}

fn shown_in(text: &str) -> Option<Win> {
    text.lines().find_map(|l| l.strip_prefix("manager ")?.split(' ').next()?.parse().ok()).map(Win)
}

pub fn manager() -> Option<Win> {
    let w = shown_in(&dump())?;
    step_aside(w);
    Some(w)
}

/// A notification of Windows stays in the corner of the screen, above everything, and takes the clicks meant for the
/// manager, or for a tip near the clock: it goes to the other corner, as a user would move it. True if it moved.
pub fn step_aside(w: Win) -> bool {
    let Some(r) = w.visible_rect().filter(|_| w.visible()) else { return false };
    let Monitor { work, dpi, .. } = Monitor::at_rect(r);
    let corner = POINT { x: r.r - scale(40, dpi), y: r.b - scale(40, dpi) };
    // SAFETY: the screen point is passed by value; the window found is only looked at.
    let over = Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(corner), GA_ROOT) });
    let to = Rect::new(work.l + 8, work.t + 8, work.l + 8 + r.w(), work.t + 8 + r.h());
    if over == w || over.class() != "Windows.UI.Core.CoreWindow" || r.close_to(to, 2) {
        return false;
    }
    w.place(to, ZOrder::Keep);
    until(|| w.visible_rect().is_some_and(|r| r.close_to(to, 2)))
}

pub fn titled(text: &str) -> bool {
    dump().lines().any(|l| l.starts_with("manager ") && l.split_once("title=").is_some_and(|t| t.1.contains(text)))
}

pub fn find(text: &str) -> Result<Item, String> {
    let get = || items().into_iter().find(|i| i.text == text && !["text", "bad"].contains(&i.kind.as_str()));
    ensure!(
        until(|| get().is_some()),
        "no element \"{text}\": {:?}",
        items().iter().map(|i| &i.text).collect::<Vec<_>>()
    );
    get().ok_or_else(|| "element lost".into())
}

pub fn press_on(text: &str) -> Check {
    let r = find(text)?.r;
    click((r.l + r.r) / 2, (r.t + r.b) / 2);
    pause(80);
    Ok(())
}

pub fn picture(name: &str) -> Check {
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

/// Rules of a test, all active.
fn set_rules(all: &[&str]) -> Check {
    let text: String = all.iter().map(|r| format!("[rule]\non = yes\n{r}\n")).collect();
    fs::write(state_dir().join("rules.txt"), format!("tabspace-rules 1\n{text}")).map_err(|e| e.to_string())
}

/// Opens a window and brings it to the front as its user would.
fn arrive(name: &str, title: &str, at: (i32, i32, i32, i32)) -> TestWindow {
    let w = open(name, title, at);
    click(at.0 + 200, at.1 + 14);
    w
}

/// Time after which a rule would have acted.
const RULED_MS: u64 = 900;

const TERMINALS: &str = "name = Shells\nprogram = test-terminal.exe\naction = group\ngroup = Development";
const EDITORS: &str = "program = test-editor.exe\naction = group\ngroup = Development";

/// A rule acts once, on new windows only, never against the user.
pub fn rules() -> Check {
    let old = open("terminal", "Already here", (60, 640, 420, 300));
    drop(Instance::start());
    set_rules(&[TERMINALS, EDITORS, "program = test-mail.exe\naction = ignore"])?;
    fs::write(state_dir().join("settings.txt"), "").map_err(|e| e.to_string())?;
    let app = Instance::again();
    // It was there first: looking at it changes nothing.
    click(260, 654);
    pause(RULED_MS);
    ensure!(groups().is_empty(), "an old window was grouped");

    // A new one joins it, and the group has the name of the rule. The old one keeps its place.
    let was = old.win.rect();
    let began = Instant::now();
    let a = arrive("terminal", "A", (420, 260, 620, 420));
    ensure!(until(|| group_with(a.win).is_some_and(|g| g.aligned())), "not grouped: {}", dump());
    println!("    grouped {} ms after it opened", began.elapsed().as_millis());
    let g = aligned(a.win)?;
    ensure!(g.name == "Development" && tabs(&g) == [old.win, a.win], "{g:?}");
    // The tab in front: the others may wait outside the screens.
    ensure!(g.active == Some(a.win), "the new window is not in front: {g:?}");
    ensure!(was.zip(a.win.rect()).is_some_and(|(x, y)| (x.l - y.l).abs() <= 1 && x.b == y.b), "the group moved");
    ensure!(
        dump().contains(&format!("why {} Placed by the rule \u{201c}Shells\u{201d}", a.win.0)),
        "no reason: {}",
        dump()
    );
    // Another application, same group.
    let e = arrive("editor", "E", (700, 200, 620, 420));
    ensure!(until(|| group_with(e.win).is_some_and(|g| g.tabs.len() == 3 && g.aligned())), "editor: {:?}", groups());
    // No rule, or a rule that says no.
    let n = arrive("notes", "N", (900, 420, 420, 300));
    let m = arrive("mail", "M", (1000, 520, 420, 300));
    pause(RULED_MS);
    ensure!(group_with(n.win).is_none() && group_with(m.win).is_none(), "touched without a rule");

    // The user takes a window out: it stays out, whatever happens next.
    order(&format!("detach {}", a.win.0));
    ensure!(until(|| group_with(a.win).is_none()), "not detached");
    let r = a.win.rect().ok_or("no place")?;
    for _ in 0..2 {
        click(r.l + 200, r.t + 14);
        pause(RULED_MS);
        let r = n.win.rect().ok_or("no place")?;
        click(r.l + 200, r.t + 14);
        pause(200);
    }
    ensure!(group_with(a.win).is_none(), "taken back against the user");

    // Nothing happens while the mouse holds the window.
    let b = open("terminal", "B", (1100, 100, 420, 300));
    press(1300, 114);
    pause(RULED_MS + 500);
    let early = group_with(b.win).is_some();
    button(MOUSEEVENTF_LEFTUP);
    ensure!(!early, "moved while the user holds it");
    ensure!(until(|| group_with(b.win).is_some_and(|g| g.aligned())), "forgotten after the wait: {}", dump());

    // Full screen: never.
    let f = open("terminal", "F", (1100, 500, 420, 300));
    spaces::set_fullscreen(&f, true);
    f.win.activate();
    pause(RULED_MS);
    spaces::set_fullscreen(&f, false);
    pause(300);
    ensure!(group_with(f.win).is_none(), "a full screen window was grouped");
    drop(f);

    // Groups dissolved by the user do not come back, even with a new window.
    order(&format!("dissolve {}", e.win.0));
    ensure!(until(|| groups().is_empty()), "not dissolved");
    let c = arrive("terminal", "C", (500, 120, 420, 300));
    pause(RULED_MS);
    ensure!(groups().is_empty(), "a dissolved group is back: {:?}", groups());
    drop(app);

    // No active rule: no window is looked at.
    let off =
        fs::read_to_string(state_dir().join("rules.txt")).map_err(|e| e.to_string())?.replace("on = yes", "on = no");
    fs::write(state_dir().join("rules.txt"), off).map_err(|e| e.to_string())?;
    let app = Instance::start_with_workspaces();
    let d = arrive("terminal", "D", (600, 160, 420, 300));
    pause(RULED_MS);
    ensure!(groups().is_empty(), "a rule that is off acted");
    drop((app, c, d));
    Ok(())
}

/// Conditions: a title that comes after its window, one of two programs, a stack, what the user asks for the windows that
/// are open, and the user who always has the last word.
pub fn rules_with_conditions() -> Check {
    use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowTextW;
    let rename = |w: Win, title: &str| {
        // SAFETY: a window of our own test programs, and a text that lives during the call.
        unsafe { SetWindowTextW(w.hwnd(), win::wide(title).as_ptr()) };
    };
    let old = open("mail", "Invoice 1", (60, 640, 420, 300));
    drop(Instance::start());
    let text = "tabspace-rules 2\n\
        [rule]\non = yes\nwhen = title like invoice *\nwhen = not program is test-notes.exe\n\
        action = group\ngroup = Money\nstack = Invoices\n\
        [rule]\nname = Tools\non = yes\nmatch = any\nwhen = program is test-terminal.exe\nwhen = program is test-editor.exe\n\
        action = group\ngroup = Money\n";
    fs::write(state_dir().join("rules.txt"), text).map_err(|e| e.to_string())?;
    let app = Instance::again();
    let stack = |g: &GroupView| g.stacks.iter().map(|s| (s.name.clone(), s.tabs.clone())).collect::<Vec<_>>();

    // A window without its title yet is left where it is; with it, it joins the one that was there.
    let a = arrive("mail", "Loading", (420, 200, 620, 420));
    pause(RULED_MS);
    ensure!(groups().is_empty(), "grouped before its title");
    rename(a.win, "Invoice 2");
    ensure!(until(|| group_with(a.win).is_some_and(|g| g.aligned())), "its title came, and nothing: {}", dump());
    let g = aligned(a.win)?;
    ensure!(g.name == "Money" && tabs(&g) == [old.win, a.win], "{g:?}");
    ensure!(stack(&g) == [("Invoices".to_owned(), vec![old.win, a.win])], "not in the stack: {g:?}");
    // The other rule, for two programs. Its windows go in no stack.
    let t = arrive("terminal", "T", (700, 200, 620, 420));
    ensure!(until(|| group_with(t.win).is_some_and(|g| g.tabs.len() == 3 && g.aligned())), "terminal: {:?}", groups());
    let g = aligned(a.win)?;
    ensure!(stack(&g) == [("Invoices".to_owned(), vec![old.win, a.win])], "the stack changed: {g:?}");
    // An exception written in the condition.
    let n = arrive("notes", "Invoice 3", (900, 420, 420, 300));
    pause(RULED_MS);
    ensure!(group_with(n.win).is_none(), "taken in spite of its condition");

    // Out of the stack by hand, out of the group by hand: a new title changes nothing.
    order(&format!("detach {}", a.win.0));
    ensure!(until(|| group_with(a.win).is_none()), "not detached");
    rename(a.win, "Invoice 4");
    pause(3200);
    ensure!(group_with(a.win).is_none(), "taken back against the user");
    // A window moved by the user while its title was awaited is the business of the user.
    let m = arrive("mail", "Loading", (1000, 120, 420, 300));
    pause(RULED_MS);
    drag((1200, 134), (1180, 174), 8);
    rename(m.win, "Invoice 5");
    pause(3200);
    ensure!(group_with(m.win).is_none(), "taken after the user moved it");

    // Asked for: what it would do is shown first, without any title in the log.
    order("workspace rules");
    ensure!(until(|| titled("Automatic rules")), "no page of rules");
    press_on("Try on the open windows\u{2026}")?;
    ensure!(until(|| titled("What the rules say")), "no preview");
    let of = |title: &str| items().into_iter().find(|i| i.text == title).map(|i| i.detail).unwrap_or_default();
    ensure!(of("Invoice 4").contains("You took it out"), "the one taken out: {:?}", items());
    ensure!(of("Invoice 3").contains("No rule"), "the exception: {:?}", items());
    ensure!(of("Invoice 5").contains("join the group") && of("T").contains("Placed by"), "{:?}", items());
    picture("rules-try")?;
    ensure!(group_with(m.win).is_none(), "moved by looking");
    press_on("Apply to these windows")?;
    ensure!(
        until(|| group_with(m.win).is_some_and(|g| g.tabs.len() == 3 && g.aligned())),
        "not applied: {:?}",
        groups()
    );
    pause(RULED_MS);
    ensure!(group_with(a.win).is_none() && group_with(n.win).is_none(), "too many windows were taken");
    let kept = fs::read_to_string(state_dir().join("rules.txt")).map_err(|e| e.to_string())?;
    let log = fs::read_to_string(state_dir().join("log.txt")).unwrap_or_default();
    ensure!(!log.contains("Invoice") && !kept.contains("Invoice 2"), "a title was written down");

    // A condition written in the manager.
    order("workspace rules");
    ensure!(until(|| titled("Automatic rules")), "no page of rules");
    press_on("New rule\u{2026}")?;
    press_on("Any application")?;
    ensure!(items().iter().all(|i| i.text != "Save the rule"), "a rule about everything");
    press_on("Add a condition\u{2026}")?;
    press_on("Starts with this text")?;
    press_on("No text yet")?;
    write(b"INV")?;
    picture("rules-condition")?;
    press_on("Keep this condition")?;
    ensure!(until(|| items().iter().any(|i| i.text.contains("starts with \u{201c}inv\u{201d}"))), "{:?}", items());
    press_on("Never touch this application")?;
    picture("rules-conditions")?;
    press_on("Save the rule")?;
    let file = || fs::read_to_string(state_dir().join("rules.txt")).unwrap_or_default();
    ensure!(until(|| file().contains("when = title starts inv")), "not kept: {}", file());
    drop((app, t, n, m, a));
    Ok(())
}

/// Rules that name a Space: missing, left alone; found, used; and never against the user.
pub fn rules_over_spaces() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("work")?;
    let space = format!("{PREFIX} work");
    drop(Instance::start());
    set_rules(&[
        &format!("{TERMINALS}\nspace = {space}"),
        &format!("program = test-mail.exe\naction = alone\nspace = {space}"),
        &format!("program = test-notes.exe\naction = alone\nspace = {PREFIX} absent"),
        &format!("program = test-editor.exe\naction = alone\nspace = {PREFIX} made\ncreate-space = yes"),
    ])?;
    let app = Instance::again();
    let count = desks.sp.count();

    let n = arrive("notes", "N", (900, 420, 420, 300));
    pause(RULED_MS);
    ensure!(desks.sp.desktop_of(n.win) == desks.home() && desks.sp.count() == count, "missing Space: moved or created");

    let m = arrive("mail", "M", (1000, 220, 420, 300));
    ensure!(until(|| desks.sp.desktop_of(m.win) == there), "mail not on its Space");
    ensure!(until(|| !journal_path().exists()), "the move is not finished");
    ensure!(desks.sp.current() == Some(desks.home()), "the user was taken away");
    // The user brings it back here: it stays.
    ensure!(desks.sp.move_window(m.win, desks.home()), "not brought back");
    ensure!(until(|| !m.win.cloaked()), "still there");
    click(1200, 234);
    pause(RULED_MS);
    ensure!(desks.sp.desktop_of(m.win) == desks.home(), "sent back against the user");

    // The first terminal waits there, the second one forms the group with it, the third one joins.
    let a = arrive("terminal", "A", (420, 260, 620, 420));
    ensure!(until(|| desks.sp.desktop_of(a.win) == there), "first terminal not on its Space");
    let b = arrive("terminal", "B", (460, 300, 620, 420));
    let g = spaces::arrived(&desks, b.win, there)?;
    ensure!(until(|| group_with(b.win).is_some_and(|g| g.name == "Development")), "name: {g:?}");
    let c = arrive("terminal", "C", (500, 340, 620, 420));
    ensure!(until(|| group_with(c.win).is_some_and(|g| g.tabs.len() == 3)), "third terminal: {:?}", groups());
    ensure!(desks.sp.current() == Some(desks.home()), "the user was taken away");

    // This one allows its Space to be created.
    let e = arrive("editor", "E", (600, 200, 620, 420));
    ensure!(until(|| desks.sp.count() == count.map(|n| n + 1)), "Space not created");
    ensure!(until(|| desks.sp.desktop_of(e.win) != desks.home()), "editor left here");
    ensure!(until(|| !dump().contains("due=1")), "still waiting");
    drop((app, n, m, a, b, c, e));
    desks.restore()
}

/// A rule made, changed and deleted in the manager.
pub fn rules_managed() -> Check {
    let t = open("terminal", "Shell", (60, 640, 420, 300));
    let m = open("mail", "Inbox", (980, 260, 420, 300));
    let app = Instance::start();
    let file = || fs::read_to_string(state_dir().join("rules.txt")).unwrap_or_default();
    manage()?;
    press_on("Automatic rules")?;
    ensure!(until(|| titled("Automatic rules")), "no page of rules");
    ensure!(items().iter().any(|i| i.text.contains("never groups a window by itself")), "{:?}", items());
    press_on("New rule\u{2026}")?;
    press_on("Test-terminal")?;
    ensure!(until(|| titled("New rule")), "no rule");
    let name = items().into_iter().find(|i| i.detail.contains("second window")).ok_or("no name of group")?;
    click(name.r.l + 60, (name.r.t + name.r.b) / 2);
    write(b"SHELLS")?;
    picture("rules-edit")?;
    ensure!(!file().contains("[rule]"), "kept before being asked");
    press_on("Save the rule")?;
    ensure!(until(|| file().to_lowercase().contains("group = shells")), "not kept: {}", file());
    ensure!(file().contains("on = yes") && !file().contains("Shell\n"), "{}", file());
    ensure!(groups().is_empty(), "the windows already open were grouped");

    // A second one, which leaves the same application alone: the list says which one wins.
    press_on("New rule\u{2026}")?;
    press_on("Test-terminal")?;
    press_on("Never touch this application")?;
    press_on("Save the rule")?;
    ensure!(until(|| file().matches("[rule]").count() == 2), "{}", file());
    ensure!(items().iter().any(|i| i.text == "The rule below wins for the same windows."), "conflict: {:?}", items());
    ensure!(items().iter().any(|i| i.text == "Wins over the rule above, about the same windows."), "{:?}", items());
    picture("rules-list")?;
    // Off, then deleted.
    let on = items().into_iter().rfind(|i| i.text == "On").ok_or("no switch")?;
    click((on.r.l + on.r.r) / 2, (on.r.t + on.r.b) / 2);
    ensure!(until(|| file().contains("on = no")), "still on: {}", file());
    ensure!(until(|| !items().iter().any(|i| i.text.contains("same windows"))), "conflict still told");
    let last = items().into_iter().rfind(|i| i.detail.contains("left alone")).ok_or("no second rule")?;
    click(last.r.l + 80, (last.r.t + last.r.b) / 2);
    ensure!(until(|| titled("Edit a rule")), "not opened");
    press_on("Delete")?;
    ensure!(until(|| file().matches("[rule]").count() == 1), "not deleted: {}", file());

    // It works at once, and its pause too.
    press_on("Pause all the rules until TabSpace restarts")?;
    order("workspace close");
    let a = arrive("terminal", "A", (420, 200, 620, 420));
    pause(RULED_MS);
    ensure!(groups().is_empty(), "paused, and yet");
    order("workspace rules");
    ensure!(until(|| manager().is_some_and(Win::visible)), "no manager");
    press_on("Pause all the rules until TabSpace restarts")?;
    order("workspace close");
    let b = arrive("terminal", "B", (520, 260, 620, 420));
    ensure!(until(|| group_with(b.win).is_some_and(|g| g.aligned())), "the rule does nothing: {}", dump());
    ensure!(group_with(b.win).is_some_and(|g| g.name.eq_ignore_ascii_case("shells")), "{:?}", groups());
    ensure!(group_with(m.win).is_none(), "another application was taken");
    // Saved with the workspace that has this group, and off when read again elsewhere.
    ensure!(saved("workspace save With rules")?.contains("[rule]"), "the rule of the group is not in the workspace");
    drop((app, a, t));
    Ok(())
}

/// Places on each screen, then on screens that are no longer there: always back, and always within reach.
pub fn on_screens() -> Check {
    let screens: Vec<Monitor> = Monitor::all().into_iter().map(Monitor::at_rect).collect();
    let e = open("editor", "One", (150, 220, 800, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let m = open("mail", "Three", (980, 260, 500, 400));
    let app = Instance::start();
    let put = |w: Win, r: (i32, i32, i32, i32)| {
        // SAFETY: windows of our own test programs.
        unsafe { SetWindowPos(w.hwnd(), std::ptr::null_mut(), r.0, r.1, r.2, r.3, SWP_NOACTIVATE) };
    };
    let scatter = || {
        order(&format!("dissolve {}", e.win.0));
        pause(300);
        put(e.win, (60, 80, 500, 300));
        put(t.win, (300, 200, 500, 300));
        put(m.win, (500, 300, 500, 300));
        pause(200);
    };
    let stem = |name: &str| {
        let all = fs::read_dir(state_dir().join("profiles")).into_iter().flatten().flatten();
        all.map(|f| f.path()).find(|p| fs::read_to_string(p).is_ok_and(|t| t.contains(&format!("name = {name}\n"))))
    };
    for (i, s) in screens.iter().enumerate() {
        let at = |x: i32, y: i32| (s.work.l + x, s.work.t + y);
        // Entirely on this screen: a window over two of them is brought back into one.
        let far = 900.min(s.work.w() - 660);
        for (w, (x, y)) in [(e.win, at(200, 160)), (t.win, at(300, 200)), (m.win, at(far, 300))] {
            // Twice: the first move may change the density of the window.
            put(w, (x, y, 640, 420));
            put(w, (x, y, 640, 420));
        }
        pause(300);
        order(&format!("group {} {}", e.win.0, t.win.0));
        let g = aligned(e.win)?;
        let mail = m.win.visible_rect();
        saved(&format!("workspace save Screen {i}"))?;
        scatter();
        let was = m.win.rect();
        order(&format!("workspace restore Screen {i}"));
        pause(150);
        let lines = results(10)?;
        ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
        let back = aligned(e.win)?;
        ensure!(back.frame.close_to(g.frame, 1), "screen {i}: at {:?} instead of {:?}", back.frame, g.frame);
        let close = |a: Option<Rect>| a.zip(mail).is_some_and(|(a, b)| a.close_to(b, 1));
        ensure!(until(|| close(m.win.visible_rect())), "alone: {:?} instead of {mail:?}", m.win.visible_rect());
        println!("    screen {i} ({}x{} at {} dpi): same places", s.full.w(), s.full.h(), s.dpi);

        // Undone: the window alone finds the place and the size it had on the other screen.
        order("workspace undo");
        ensure!(until(|| m.win.rect() == was), "undone, alone: {:?} instead of {was:?}", m.win.rect());
        pause(800);
        ensure!(m.win.rect() == was, "undone, then moved: {:?} instead of {was:?}", m.win.rect());

        // The same file, saved on another computer: a screen that is not here, or numbers that make no sense.
        let file = stem(&format!("Screen {i}")).ok_or("no file")?;
        let text = fs::read_to_string(&file).map_err(|e| e.to_string())?;
        for (what, screen, dpi, frame) in [
            ("larger, on the right", "20000 0 23840 2160", 192, "21000 400 23700 2000"),
            ("small, above", "0 -5000 1280 -4280", 96, "900 -4600 1280 -4280"),
            ("impossible", "0 0 1280 720", 96, "-30000 -30000 30000 30000"),
        ] {
            let line = |l: &str| match l.split_once(" = ").map_or("", |x| x.0) {
                "screen" | "work" => format!("{} = {screen}", if l.starts_with("work") { "work" } else { "screen" }),
                "dpi" => format!("dpi = {dpi}"),
                "model" if !l.contains('.') && !l.contains('!') => "model = ZZZ0000".into(),
                "frame" => format!("frame = {frame}"),
                "primary" => "primary = no".into(),
                _ => l.to_owned(),
            };
            let other: Vec<String> = text.lines().map(line).collect();
            fs::write(&file, other.join("\n") + "\n").map_err(|e| e.to_string())?;
            scatter();
            order(&format!("workspace restore Screen {i}"));
            pause(150);
            results(10)?;
            let g = aligned(e.win)?;
            let seen = |r: Rect| {
                let w = Monitor::at_rect(r).work;
                r.l >= w.l - 1 && r.t >= w.t - 1 && r.r <= w.r + 1 && r.b <= w.b + 1 && r.w() >= 200 && r.h() >= 150
            };
            ensure!(seen(g.frame), "{what}: group at {:?}", g.frame);
            ensure!(until(|| m.win.visible_rect().is_some_and(seen)), "{what}: alone at {:?}", m.win.visible_rect());
            bar_ok(&g)?;
        }
        scatter();
    }
    drop(app);
    Ok(())
}

/// Cost of what this version adds: rules and workspaces at rest, windows that open, twenty windows put back.
pub fn measure() -> Check {
    drop(Instance::start());
    let spot = |i: usize| (60 + (i as i32 % 10) * 70, 100 + (i as i32 % 6) * 50, 560, 380);
    let mut rows: Vec<String> = Vec::new();
    for rules in [0, 20] {
        let many: Vec<String> = (0..rules)
            .map(|i| if i == 0 { TERMINALS.to_owned() } else { format!("program = other-{i}.exe\naction = ignore") })
            .collect();
        set_rules(&many.iter().map(String::as_str).collect::<Vec<_>>())?;
        let app = Instance::again();
        let pid = app.0.id();
        pause(1500);
        let start = compare::usage(&[pid]);
        pause(6000);
        let rest = compare::usage(&[pid]);
        // No rule is about these windows: only the cost of looking at them.
        let wins: Vec<TestWindow> = (0..12).map(|i| arrive("notes", &format!("N{i}"), spot(i))).collect();
        pause(RULED_MS);
        let end = compare::usage(&[pid]);
        rows.push(format!(
            "{rules} rules: {:.1} MB, {:.0} ms of processor in 6 s at rest, {:.1} ms for each new window",
            rest.1,
            rest.0 - start.0,
            (end.0 - rest.0) / wins.len() as f64
        ));
        ensure!(groups().is_empty(), "a rule acted on another application");
        drop((app, wins));
    }

    // Twenty windows in five groups, scattered, then put back.
    let app = Instance::start();
    let pid = app.0.id();
    let names = ["editor", "terminal", "browser", "mail", "notes"];
    let wins: Vec<TestWindow> = (0..20).map(|i| open(names[i / 4], &format!("W{i}"), spot(i))).collect();
    for four in wins.chunks(4) {
        let ids: Vec<String> = four.iter().map(|w| w.win.0.to_string()).collect();
        order(&format!("group {}", ids.join(" ")));
        order(&format!("rename {} {}", ids[0], four[0].win.0));
        aligned(four[0].win)?;
    }
    let t = Instant::now();
    saved("workspace save Large")?;
    rows.push(format!("saving 20 windows: {} ms, seen from another program", t.elapsed().as_millis()));
    let mut times = Vec::new();
    let quiet = compare::usage(&[pid]);
    for _ in 0..3 {
        for four in wins.chunks(4) {
            order(&format!("dissolve {}", four[0].win.0));
        }
        pause(500);
        let t = Instant::now();
        order("workspace restore Large");
        let whole = || wins.chunks(4).all(|f| group_with(f[0].win).is_some_and(|g| g.tabs.len() == 4 && g.aligned()));
        while !whole() && t.elapsed().as_secs() < 15 {
            pause(20);
        }
        ensure!(whole(), "not all put back: {:?}", groups());
        times.push(t.elapsed().as_millis());
        results(10)?;
    }
    let after = compare::usage(&[pid]);
    rows.push(format!(
        "20 windows in 5 groups put back in {times:?} ms; {:.0} ms of processor each time; memory {:.1} -> {:.1} MB",
        (after.0 - quiet.0) / 3.0,
        quiet.1,
        after.1
    ));
    drop(wins);

    // The manager, opened and closed again and again.
    order("workspace manage");
    ensure!(until(|| manager().is_some_and(Win::visible)), "no manager");
    order("workspace close");
    let before = compare::usage(&[pid]);
    for _ in 0..20 {
        order("workspace manage");
        ensure!(until(|| manager().is_some()), "no manager");
        order("workspace close");
        ensure!(until(|| manager().is_none()), "still open");
    }
    let after = compare::usage(&[pid]);
    pause(6000);
    let idle = compare::usage(&[pid]).0 - after.0;
    rows.push(format!(
        "manager opened 20 times: {:.0} ms of processor each time; memory {:.1} -> {:.1} MB; then {idle:.0} ms in 6 s",
        (after.0 - before.0) / 20.0,
        before.1,
        after.1
    ));
    for r in rows {
        println!("    {r}");
    }
    ensure!((idle as i32) < 40, "something runs while the manager is closed");
    ensure!(((after.1 - before.1) as i32) < 3, "memory left behind");
    drop(app);
    Ok(())
}

/// Real applications opened on purpose (`BENCH_WINDOWS`, their numbers): recognized again, grouped, put back in place.
pub fn real() -> Check {
    let listed = env::var("BENCH_WINDOWS").unwrap_or_default();
    // Some applications first show a window that does not stay.
    let lasting = |w: &Win| w.is_application();
    let wins: Vec<Win> = listed.split_whitespace().filter_map(|w| w.parse().ok().map(Win)).filter(lasting).collect();
    ensure!(wins.len() > 1, "BENCH_WINDOWS: numbers of windows opened for this test");
    println!("    {} windows", wins.len());
    let app = Instance::start();
    order(&format!("group {}", wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")));
    let first = wins[0];
    let whole = || group_with(first).is_some_and(|g| g.tabs.len() == wins.len() && g.aligned());
    ensure!(until(whole), "not all grouped: {:?}", groups());
    order(&format!("rename {} Real", first.0));
    let g = group_with(first).ok_or("group lost")?;
    let text = saved(&format!("workspace save-group {} Real", first.0))?;
    for key in ["program = ", "model = ", "class = "] {
        let found: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix(key)).collect();
        println!("    {key}{}", found.join(", "));
    }
    order(&format!("dissolve {}", first.0));
    ensure!(until(|| groups().is_empty()), "not dissolved");
    pause(800);
    let t = Instant::now();
    order("workspace restore Real");
    let lines = results(20)?;
    println!("    {} ms: {}", t.elapsed().as_millis(), lines.join("; "));
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    ensure!(until(whole), "not all put back: {:?}", groups());
    let back = group_with(first).ok_or("group lost")?;
    ensure!(tabs(&back) == tabs(&g) && back.name == "Real", "order or name: {back:?}");
    ensure!(back.frame.close_to(g.frame, 2), "at {:?} instead of {:?}", back.frame, g.frame);
    order(&format!("dissolve {}", first.0));
    ensure!(until(|| groups().is_empty()), "not dissolved at the end");
    drop(app);
    Ok(())
}
