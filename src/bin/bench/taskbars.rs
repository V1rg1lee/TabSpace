//! Scenarios of the groups in the taskbar: what the windows say to it, and that they say again what they said before
//! whatever stops, in whatever order.
//!
//! They read the properties of the windows. What the taskbar draws from them was looked at apart, with the prototype.

use super::spaces::{Desktops, arrived, started_with};
use super::*;
use tabspace::platform::taskbar;
use tabspace::recovery::dressed::{Dressed, Held, ICON, MODEL, NAME, NO_PIN, Values};
use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, SuspendThread, THREAD_SUSPEND_RESUME};

pub fn says(w: Win) -> Values {
    taskbar::said(w).unwrap_or_default()
}
fn text(t: &str) -> Held {
    Held::Text(t.into())
}
/// What an application says by itself, written on a window of this bench.
fn give(w: &TestWindow, values: &Values) -> Check {
    let d = Dressed { win: w.win, pid: w.win.owner_ids().0, born: 0, before: Values::default(), wrote: values.clone() };
    ensure!(taskbar::dress(&d) && says(w.win) == *values, "the test window did not take its properties");
    Ok(())
}
/// Identifier shared by these windows, once each of them says the same as the others, with this name.
fn together(wins: &[Win], name: &str) -> Result<String, String> {
    let all = || wins.iter().map(|&w| says(w)).collect::<Vec<_>>();
    let same = || {
        let v = all();
        v[0][MODEL].is_ours()
            && v[0][NAME] == text(name)
            && v[0][NO_PIN] == Held::Flag(true)
            && v.iter().all(|x| *x == v[0])
    };
    if !until(same) {
        return Err(format!("not together as {name:?}: {:?}", all()));
    }
    match all().swap_remove(0)[MODEL].clone() {
        Held::Text(t) => Ok(t),
        _ => Err("changed meanwhile".into()),
    }
}
fn back(w: Win, want: &Values, when: &str) -> Check {
    ensure!(until(|| says(w) == *want), "{when}: {:?} instead of {want:?}", says(w));
    Ok(())
}
fn nothing() -> Values {
    Values::default()
}
/// Beta says something of its own before joining, as real applications do.
fn own() -> Values {
    [text("Beta's own"), Held::Absent, Held::Flag(false), text("TabSpaceTest.Vendor.App")]
}
fn records() -> usize {
    Journal::load(&journal_path()).map_or(0, |j| j.taskbar.len())
}

struct Stage {
    a: TestWindow,
    b: TestWindow,
    c: TestWindow,
    /// In no group.
    d: TestWindow,
    app: Instance,
}

/// Three windows in a group with one button, and one that nobody may touch.
fn stage() -> Result<Stage, String> {
    let new = |n, x| TestWindow::new(n, (x, 240, 640, 420), &[]);
    let (a, b, c) = (new("Alpha", 150), new("Beta", 300), new("Gamma", 450));
    let d = TestWindow::new("Delta", (300, 700, 640, 260), &[]);
    give(&b, &own())?;
    give(&d, &own())?;
    let app = started_with("taskbar-groups = yes\n", &[&a, &b, &c])?;
    together(&[a.win, b.win, c.win], "test-window")?;
    ensure!(records() == 3, "{} records in the journal", records());
    Ok(Stage { a, b, c, d, app })
}

impl Stage {
    fn wins(&self) -> [Win; 3] {
        [self.a.win, self.b.win, self.c.win]
    }
    /// Everything is as before TabSpace, and the windows can be used.
    fn returned(&self, when: &str) -> Check {
        back(self.a.win, &nothing(), when)?;
        back(self.b.win, &own(), when)?;
        back(self.c.win, &nothing(), when)?;
        ensure!(says(self.d.win) == own(), "{when}: a window in no group changed: {:?}", says(self.d.win));
        ensure!(until(|| records() == 0), "{when}: {} records left", records());
        ensure!([&self.a, &self.b, &self.c, &self.d].iter().all(|w| w.win.visible()), "{when}: a window is hidden");
        Ok(())
    }
    fn stop(&mut self) -> Check {
        self.app.0.kill().map_err(|e| e.to_string())?;
        let _ = self.app.0.wait();
        Ok(())
    }
}

/// `tabspace.exe restore`, as a user would type it.
pub fn restore() -> Check {
    let done = Command::new(exe("tabspace.exe")).arg("restore").stdout(Stdio::null()).status();
    ensure!(done.is_ok_and(|s| s.success()), "restore failed");
    Ok(())
}

/// Starts something with a fault, which only this TabSpace has.
pub fn with_fault<T>(name: &str, f: impl FnOnce() -> T) -> T {
    // SAFETY: only one thread of the bench is active at this moment; read by the programs started meanwhile.
    unsafe { env::set_var("TABSPACE_FAULT", name) };
    let out = f();
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    out
}

/// A group from its beginning to its end, and the choice of a group against the one of the settings.
pub fn one_button() -> Check {
    // Off unless asked for.
    let s = trio()?;
    pause(200);
    ensure!([&s.a, &s.b, &s.c].iter().all(|w| says(w.win) == nothing()), "changed without being asked");
    drop(s);

    let s = stage()?;
    let [a, b, c] = s.wins();
    let first = together(&[a, b, c], "test-window")?;
    order(&format!("rename {} Work \u{e9}t\u{e9}", a.0));
    let named = together(&[a, b, c], "Work \u{e9}t\u{e9}")?;
    ensure!(named != first, "the taskbar would keep the old name");

    order(&format!("detach {}", b.0));
    back(b, &own(), "detached")?;
    together(&[a, c], "Work \u{e9}t\u{e9}")?;
    ensure!(until(|| records() == 2), "{} records", records());
    order(&format!("add {} {}", a.0, b.0));
    ensure!(together(&[a, b, c], "Work \u{e9}t\u{e9}")? == named, "another button for the same group");

    // This group alone, then all the others.
    order(&format!("look {} taskbar each", a.0));
    s.returned("one button for each window")?;
    ensure!(one()?.tabs.len() == 3, "the group is gone");
    order("set taskbar-groups no");
    order(&format!("look {} taskbar one", a.0));
    together(&[a, b, c], "Work \u{e9}t\u{e9}")?;
    order(&format!("look {} taskbar default", a.0));
    s.returned("as the settings say")?;

    // By the commands: the group, then everything at once.
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a), "Alpha not active: {}", front());
    commanding::asks(&["groups", "toggle-taskbar-grouping"])?;
    together(&[a, b, c], "Work \u{e9}t\u{e9}")?;
    commanding::asks(&["settings", "reset-integration"])?;
    s.returned("everything given back")?;
    ensure!(one()?.tabs.len() == 3, "the group is gone");
    commanding::asks(&["settings", "toggle-taskbar"])?;
    together(&[a, b, c], "Work \u{e9}t\u{e9}")?;

    // The application is still known by its own identifier.
    let app = tabspace::platform::identity::app_of(b).ok_or("Beta unknown")?;
    ensure!(!app.model.starts_with("TabSpace.Group"), "Beta is taken for a group: {}", app.model);
    order(&format!("dissolve {}", a.0));
    s.returned("dissolved")
}

/// Two groups that become one, then a normal exit and another start.
pub fn merged_and_closed() -> Check {
    let mut s = stage()?;
    let [a, b, c] = s.wins();
    let e = TestWindow::new("Epsilon", (900, 240, 500, 360), &[]);
    order(&format!("detach {}", c.0));
    back(c, &nothing(), "detached")?;
    order(&format!("group {} {}", c.0, e.win.0));
    let other = together(&[c, e.win], "test-window")?;
    ensure!(together(&[a, b], "test-window")? != other, "two groups share a button");
    order(&format!("merge {} {}", c.0, a.0));
    ensure!(together(&[a, b, c, e.win], "test-window")? != other, "the button of the group that is gone");
    ensure!(until(|| records() == 4), "{} records", records());

    // An application that closes leaves nothing behind, and nothing is written on a window that is gone.
    let win = e.win;
    drop(e);
    ensure!(until(|| !win.exists() && records() == 3), "{} records", records());
    together(&[a, b, c], "test-window")?;

    order("quit");
    ensure!(until(|| matches!(s.app.0.try_wait(), Ok(Some(_)))), "still running");
    s.returned("normal exit")?;
    ensure!(!journal_path().exists(), "a journal after a normal exit");
    // The group comes back with its button.
    s.app = Instance::again();
    together(&[a, b, c], "test-window")?;
    Ok(())
}

/// TabSpace is killed: the guardian gives the buttons back. Then both are killed: the next start does it, or `restore`.
pub fn crash() -> Check {
    let mut s = stage()?;
    s.stop()?;
    s.returned("guardian")?;

    // The group remembered from before comes back.
    let again = |s: &mut Stage| -> Check {
        s.app = with_fault("no-guardian", Instance::again);
        together(&s.wins(), "test-window")?;
        ensure!(until(|| records() == 3), "{} records", records());
        s.stop()?;
        pause(400);
        ensure!(records() == 3, "the journal is gone");
        together(&s.wins(), "test-window")?;
        Ok(())
    };
    again(&mut s)?;
    restore()?;
    s.returned("restore")?;
    restore()?;
    s.returned("restore, a second time")?;

    again(&mut s)?;
    let _ = fs::remove_file(state_dir().join("groups.txt"));
    s.app = Instance::again();
    s.returned("next start")?;
    ensure!(groups().is_empty(), "no group was remembered");
    Ok(())
}

/// Windows refuses a part of the changes, when they are made or when they are undone.
pub fn refused() -> Check {
    let new = |n, x| TestWindow::new(n, (x, 240, 640, 420), &[]);
    let (a, b) = (new("Alpha", 150), new("Beta", 300));
    give(&b, &own())?;
    let on = "taskbar-groups = yes\n";
    let app = with_fault("taskbar-dress", || started_with(on, &[&a, &b]))?;
    // The group works, each window keeps its button, and nobody insists.
    pause(300);
    back(a.win, &nothing(), "a refusal in the middle")?;
    back(b.win, &own(), "a refusal in the middle")?;
    ensure!(records() == 0 && one()?.tabs.len() == 2, "{} records", records());
    drop(app);

    let mut app = with_fault("taskbar-undress", || started_with(on, &[&a, &b]))?;
    together(&[a.win, b.win], "test-window")?;
    order("quit");
    ensure!(until(|| matches!(app.0.try_wait(), Ok(Some(_)))), "still running");
    ensure!(records() == 2, "a record was forgotten before the return: {}", records());
    drop(app);
    restore()?;
    back(a.win, &nothing(), "restore after a refusal")?;
    back(b.win, &own(), "restore after a refusal")?;
    ensure!(!journal_path().exists(), "journal kept without reason");
    Ok(())
}

/// What is no longer the same window, or no longer said by TabSpace, is left alone. A stuck application blocks nobody.
pub fn others() -> Check {
    let mut s = stage()?;
    let [a, b, c] = s.wins();
    // Gamma gives itself another identifier while it is in the group.
    let mine = text("TabSpaceTest.Vendor.Document");
    let mut now = says(c);
    now[MODEL] = mine.clone();
    give(&s.c, &now)?;
    order(&format!("detach {}", c.0));
    let want = [Held::Absent, Held::Absent, Held::Absent, mine];
    back(c, &want, "its own identifier")?;
    order(&format!("add {} {}", a.0, c.0));
    together(&[a, b, c], "test-window")?;

    // Alpha does not answer any more: the others do not wait for it.
    // SAFETY: thread of a window of this bench, resumed below.
    let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, a.owner_ids().1) };
    ensure!(!thread.is_null(), "thread not opened");
    // SAFETY: valid handle.
    unsafe { SuspendThread(thread) };
    let t = Instant::now();
    order("set taskbar-groups no");
    let ok = until(|| says(b) == own() && says(c) == want);
    let time = t.elapsed().as_millis();
    // SAFETY: same handle, stopped once.
    unsafe { ResumeThread(thread) };
    ensure!(ok, "a stuck application keeps the buttons of the others");
    println!("    returned in {time} ms with an application that does not answer");
    back(a, &nothing(), "once it answers")?;
    order("set taskbar-groups yes");
    together(&[a, b, c], "test-window")?;

    // The journal speaks of processes that are gone: these windows only have the same numbers.
    s.app = {
        ensure!(order("quit"), "quit rejected");
        // An empty journal can precede process exit. Do not let the old
        // Instance's destructor send quit to its replacement.
        ensure!(until(|| matches!(s.app.0.try_wait(), Ok(Some(_)))), "old instance did not exit");
        ensure!(until(|| records() == 0), "not given back");
        with_fault("no-guardian", Instance::again)
    };
    together(&[a, b, c], "test-window")?;
    s.stop()?;
    let mut j = Journal::load(&journal_path()).ok_or("no journal")?;
    j.entries.clear();
    for d in &mut j.taskbar {
        d.born += 1;
    }
    j.save(&journal_path()).map_err(|e| e.to_string())?;
    let before = s.wins().map(says);
    restore()?;
    ensure!(s.wins().map(says) == before, "a record of another process was used");
    ensure!(records() == 0, "a record that can never be used is kept");
    // Left so by a lost journal: the next group starts from nothing, and gives nothing of TabSpace back.
    s.app = Instance::again();
    together(&[a, b, c], "test-window")?;
    order("set taskbar-groups no");
    for w in [a, b, c] {
        back(w, &nothing(), "after a lost journal")?;
    }
    Ok(())
}

/// A group on another virtual desktop, then a stop in the middle of a transfer.
pub fn over_spaces() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("62")?;
    let mut s = stage()?;
    let id = together(&s.wins(), "test-window")?;
    order(&format!("space {} id {there:x}", s.a.win.0));
    arrived(&desks, s.a.win, there)?;
    ensure!(together(&s.wins(), "test-window")? == id, "another button on another Space");
    ensure!(records() == 3, "{} records", records());
    order(&format!("space {} id {:x}", s.a.win.0, desks.home()));
    pause(30);
    s.stop()?;
    s.returned("stopped during a transfer")?;
    drop(s);
    desks.restore()
}

/// The picture of a group: in its bar, in the taskbar, after a restart, and what is refused.
pub fn pictures() -> Check {
    let mut s = stage()?;
    let [a, ..] = s.wins();
    let icon = || match &says(a)[ICON] {
        Held::Text(t) => t.clone(),
        _ => String::new(),
    };
    let wins = s.wins();
    let look = |word: &str| order(&format!("look {} icon {word}", a.0));
    let shot = |name: &str| -> Check {
        let r = one()?.bar.and_then(Win::rect).ok_or("no bar")?;
        if env::var_os("BENCH_SHOTS").is_some() { demo::shot(name, r) } else { Ok(()) }
    };
    order(&format!("rename {} Work", a.0));
    let plain = together(&wins, "Work")?;
    let width = one()?.name_width;
    ensure!(icon().is_empty(), "an icon that nobody chose: {}", icon());

    look("star");
    ensure!(until(|| icon().ends_with(r"icons\star-plain.ico,0")), "a sign of TabSpace: {:?}", says(a));
    ensure!(together(&wins, "Work")? != plain, "the taskbar would keep the old icon");
    ensure!(until(|| one().is_ok_and(|g| g.name_width > width)), "no place for the icon in the bar");
    let tile = fs::read(icon().trim_end_matches(",0")).map_err(|e| e.to_string())?;
    ensure!(tabspace::model::ico::is_sound(&tile), "the file of the taskbar is not an icon");
    shot("icon-star")?;
    order(&format!("look {} color purple", a.0));
    ensure!(until(|| icon().ends_with(r"icons\star-purple.ico,0")), "another color: {:?}", says(a));

    look("tabspace");
    ensure!(until(|| icon().ends_with("tabspace.exe,0")), "the logo: {:?}", says(a));
    shot("icon-tabspace")?;
    look("app:test-window.exe");
    ensure!(until(|| icon().ends_with("test-window.exe,0")), "an application: {:?}", says(a));
    look("app:absent.exe");
    ensure!(until(|| icon().is_empty()), "an application that is not there: {:?}", says(a));
    look("active");
    shot("icon-active")?;
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a), "Alpha not active: {}", front());
    commanding::asks(&["groups", "set-icon", "application"])?;
    ensure!(until(|| icon().ends_with("test-window.exe,0")), "by the command: {:?}", says(a));

    // A file of the user: refused if it is something else, copied otherwise, and its place is not written.
    let own = state_dir().join("My own icon.ico");
    let before = icon();
    fs::write(&own, b"MZ, not an icon").map_err(|e| e.to_string())?;
    order(&format!("icon-file {} {}", a.0, own.display()));
    pause(300);
    ensure!(icon() == before, "a file that is not an icon was taken: {:?}", says(a));
    fs::write(&own, &tile).map_err(|e| e.to_string())?;
    order(&format!("icon-file {} {}", a.0, own.display()));
    let name = format!("{:016x}.ico,0", tabspace::model::ico::number(&tile));
    ensure!(until(|| icon().ends_with(&name)), "the file of the user: {:?}", says(a));
    let _ = fs::remove_file(&own);
    // Written a moment after the change, not at once.
    let kept = || fs::read_to_string(state_dir().join("groups.txt")).unwrap_or_default();
    ensure!(until(|| kept().contains("file:")), "the icon is not written:\n{}", kept());
    ensure!(!kept().contains("My own icon"), "where the file was is written");
    order("quit");
    ensure!(until(|| matches!(s.app.0.try_wait(), Ok(Some(_)))), "still running");
    s.returned("normal exit")?;
    s.app = Instance::again();
    ensure!(until(|| icon().ends_with(&name)), "not the same after a restart: {:?}", says(a));
    shot("icon-file")?;

    // The copy is damaged or gone: the group goes on without it.
    let copy = icon();
    fs::write(copy.trim_end_matches(",0"), b"damaged").map_err(|e| e.to_string())?;
    order("quit");
    ensure!(until(|| matches!(s.app.0.try_wait(), Ok(Some(_)))), "still running");
    s.app = Instance::again();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3 && g.aligned())), "no group: {:?}", groups());
    let _ = fs::remove_dir_all(state_dir().join("icons"));
    order(&format!("rename {} Home", a.0));
    ensure!(until(|| says(a)[NAME] == text("Home") && icon().is_empty()), "without its file: {:?}", says(a));
    Ok(())
}

/// Not a test: holds each state for some seconds, so that the taskbar itself can be looked at.
pub fn show() -> Check {
    let s = stage()?;
    let hold = |what: &str| {
        println!("    {what}");
        pause(7000);
    };
    let a = s.a.win.0;
    order(&format!("rename {a} TestWork"));
    hold("one button");
    order(&format!("look {a} color purple"));
    order(&format!("look {a} icon star"));
    hold("with an icon");
    order(&format!("detach {}", s.b.win.0));
    hold("without Beta");
    order(&format!("dissolve {a}"));
    hold("dissolved");
    Ok(())
}

/// What it costs: nothing while nothing changes.
pub fn cost() -> Check {
    let s = stage()?;
    let pid = reliability::control().owner_ids().0;
    let rest = compare::usage(&[pid]);
    pause(5000);
    let idle = (compare::usage(&[pid]).0 - rest.0) as u32;
    println!("    at rest, for 5 s: {idle} ms of processor, {:.1} MB", rest.1);
    ensure!(idle < 30, "works at rest: {idle} ms");
    let a = s.a.win;
    let mut times = Vec::new();
    let before = compare::usage(&[pid]).1;
    for i in 0..30 {
        let t = Instant::now();
        order(&format!("rename {} Group{i}", a.0));
        together(&s.wins(), &format!("Group{i}"))?;
        times.push(t.elapsed().as_millis());
    }
    times.sort_unstable();
    println!("    a new name on three windows, start of the program included: median {} ms", times[15]);
    let more = (compare::usage(&[pid]).1 - before) as i32;
    ensure!(more < 2, "memory left behind: {more} MB");
    Ok(())
}
