//! Reliability scenarios: failures, window identity, remembered groups, settings, Snap and Win+D.

use super::compare::usage;
use super::dragging::Hold;
use super::*;
use tabspace::model::settings::Settings;
use tabspace::platform::taskbar;
use tabspace::platform::window::process_birth;
use tabspace::recovery::dressed::MODEL;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SMTO_ABORTIFHUNG, SW_HIDE, SW_SHOW, SendMessageTimeoutW, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_QUERYENDSESSION,
};

fn session_text() -> String {
    fs::read_to_string(state_dir().join("groups.txt")).unwrap_or_default()
}

/// Diagnostic log written since `from`.
pub fn diary(from: usize) -> String {
    let all = fs::read_to_string(state_dir().join("diagnostic.log")).unwrap_or_default();
    all.get(from..).unwrap_or(&all).to_owned()
}

pub fn diary_len() -> usize {
    fs::metadata(state_dir().join("diagnostic.log")).map_or(0, |m| m.len() as usize)
}

pub fn write_settings(change: impl FnOnce(&mut Settings)) {
    let mut s = Settings::default();
    change(&mut s);
    let _ = fs::create_dir_all(state_dir());
    fs::write(state_dir().join("settings.txt"), s.to_text()).expect("settings of the bench");
}

/// Window of the bench's TabSpace that receives orders.
pub fn control() -> Win {
    // SAFETY: zero-terminated class.
    Win::from_hwnd(unsafe { FindWindowW(win::wide(&tabspace::app::control_class()).as_ptr(), std::ptr::null()) })
}

pub fn tell(message: u32, w: usize) {
    let mut out = 0;
    // SAFETY: message without pointer to the control window of the bench's TabSpace.
    unsafe { SendMessageTimeoutW(control().hwnd(), message, w, 0, SMTO_ABORTIFHUNG, 2000, &mut out) };
}

pub fn guard_of(main: u32) -> Option<u32> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "(Get-CimInstance Win32_Process -Filter \"Name='tabspace.exe' AND (CommandLine LIKE '%--guard {main}' OR \
                 ParentProcessId={main})\").ProcessId"
            ),
        ])
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).split_whitespace().next()?.parse().ok()
}

/// Refuses to kill anything but a program that stands next to the bench.
fn only_our_process(pid: u32) {
    let folder = |p: PathBuf| p.parent().map(|d| d.to_string_lossy().to_lowercase());
    let theirs = win::process_path(pid).map(PathBuf::from).and_then(folder);
    if theirs.is_none() || theirs != env::current_exe().ok().and_then(folder) {
        println!("STOP: process {pid} does not belong to the bench");
        std::process::exit(4);
    }
}

/// Kills a TabSpace started by this bench with every process it started, as the Task Manager can do.
pub fn kill_tree(pid: u32) -> bool {
    only_our_process(pid);
    Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Kills a TabSpace started by this bench.
pub fn kill(pid: u32) -> bool {
    only_our_process(pid);
    Command::new("taskkill")
        .args(["/F", "/PID", &pid.to_string()])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// The guardian is killed: another one takes its place, then really protects.
pub fn guard_relaunched() -> Check {
    let mut s = trio()?;
    let log = diary_len();
    let me = s.app.0.id();
    let first = guard_of(me).ok_or("guardian not found")?;
    ensure!(kill(first), "guardian not killed");
    ensure!(until(|| diary(log).contains("guardian gone, restarted")), "guardian not restarted: {}", diary(log));
    let second = guard_of(me).ok_or("no new guardian")?;
    ensure!(second != first, "same guardian");
    pause(200);
    s.app.0.kill().map_err(|e| e.to_string())?;
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start));
    ensure!(until(back), "the second guardian did not return the windows");
    Ok(())
}

/// A late guardian does not undo the groups of the next run.
pub fn late_guard() -> Check {
    let s = trio()?;
    let before = one()?;
    // Guardian of a program already dead: it sees the end at once, and finds the journal of another run.
    let mut dead =
        Command::new("cmd").args(["/C", "exit"]).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?;
    let pid = dead.id();
    let _ = dead.wait();
    let log = diary_len();
    let st = Command::new(exe("tabspace.exe")).args(["--guard", &pid.to_string()]).status();
    ensure!(st.is_ok(), "guardian not started");
    ensure!(diary(log).contains("journal of another run"), "refusal not logged: {}", diary(log));
    let after = steady()?;
    ensure!(after.frame == before.frame && after.tabs.len() == 3 && journal_path().exists(), "group undone: {after:?}");
    drop(s);
    Ok(())
}

/// Reused numbers, or Windows restarted: an old journal touches no window.
pub fn stale_journal() -> Check {
    let g = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let pid = g.win.owner_ids().0;
    let born = process_birth(pid).ok_or("unreadable creation date")?;
    let entry = |pid, born| Entry {
        win: g.win,
        pid,
        born,
        show: Show::Normal,
        rect: Rect::new(10, 10, 300, 200),
        normal: Rect::new(10, 10, 300, 200),
        desktop: 0,
        raised: false,
    };
    for (case, e) in [("other process", entry(pid + 4, born)), ("other date", entry(pid, born - 1))] {
        let j = Journal { entries: vec![e], owner: Some((1, 1)), ..Journal::default() };
        j.save(&journal_path()).map_err(|e| e.to_string())?;
        let p = Instance::start();
        pause(300);
        ensure!(g.win.rect() == Some(g.start), "{case}: the window was moved");
        ensure!(!journal_path().exists(), "{case}: outdated journal kept");
        drop(p);
    }
    // Counter-check: with the right identity, the same entry does move the window.
    Journal { entries: vec![entry(pid, born)], ..Journal::default() }
        .save(&journal_path())
        .map_err(|e| e.to_string())?;
    let p = Instance::start();
    ensure!(until(|| g.win.rect() == Some(Rect::new(10, 10, 300, 200))), "valid entry ignored");
    drop(p);
    // The original screen was unplugged: the window must come back into view, with its size.
    let away = Rect::new(31_000, 9_000, 31_500, 9_400);
    Journal { entries: vec![Entry { rect: away, normal: away, ..entry(pid, born) }], ..Journal::default() }
        .save(&journal_path())
        .map_err(|e| e.to_string())?;
    let p = Instance::start();
    ensure!(
        until(|| g.win.rect().is_some_and(|r| r.w() == 500 && Monitor::shows(Rect { b: r.t + 30, ..r }))),
        "window returned off the screens: {:?}",
        g.win.rect()
    );
    drop(p);
    Ok(())
}

fn order_of(g: &GroupView) -> Vec<Win> {
    g.tabs.iter().map(|t| t.0).collect()
}

/// Groups survive an exit, a crash, then the replacement of a window by another one.
pub fn remembered() -> Check {
    let Set { a, b, c, mut app } = trio()?;
    let (from, to) = (one()?.tab_point(2)?, one()?.tab_point(0)?);
    drag(from, (to.0 - 20, to.1), 20);
    let want = steady()?;
    ensure!(order_of(&want) == [c.win, a.win, b.win], "initial order: {want:?}");
    // A simple change of tab is written only at exit: it must be.
    let (x, y) = want.tab_point(1)?;
    click(x, y);
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(a.win))), "click without effect ({})", front());
    let want = steady()?;
    drop(app);
    ensure!(until(|| a.win.rect() == Some(a.start)), "Alpha not returned at exit");
    app = Instance::again();
    let g = steady()?;
    ensure!(order_of(&g) == order_of(&want) && g.frame == want.frame, "after exit: {g:?} instead of {want:?}");
    ensure!(g.active == want.active, "active tab lost");
    // Crash: the guardian returns the places, the next start restores the group.
    app.0.kill().map_err(|e| e.to_string())?;
    ensure!(until(|| c.win.rect() == Some(c.start) && !journal_path().exists()), "not returned after the crash");
    app = Instance::again();
    let g = steady()?;
    ensure!(order_of(&g) == order_of(&want) && g.frame == want.frame, "after the crash: {g:?}");
    // As after a restart of Windows: one of the original windows no longer exists.
    drop(app);
    drop(a);
    app = Instance::again();
    ensure!(steady()?.tabs.len() == 2 && dump().contains("awaited=1"), "one window should be awaited");
    let late = TestWindow::new("Retardataire", (300, 200, 500, 380), &[]);
    late.win.activate();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "awaited window ignored ({})", front());
    let g = steady()?;
    ensure!(order_of(&g) == [c.win, late.win, b.win], "place lost: {g:?}");
    ensure!(dump().contains("awaited=0"), "still waiting");
    // One more window is not awaited: it stays alone.
    let extra = TestWindow::new("Stranger", (1000, 200, 420, 300), &[]);
    extra.win.activate();
    pause(400);
    ensure!(one()?.tabs.len() == 3 && extra.win.rect() == Some(extra.start), "window absorbed without being awaited");
    // Dissolved by the user: forgotten.
    order(&format!("dissolve {}", b.win.0));
    ensure!(until(|| groups().is_empty()) && session_text().is_empty(), "dissolved group still remembered");
    drop(app);
    Ok(())
}

/// Windows ends the session: applications leave before us, the group stays remembered.
pub fn session_end() -> Check {
    let Set { a, b, c, app } = trio()?;
    let saved = session_text();
    ensure!(saved.matches("\nf\t").count() == 3, "group not remembered: {saved}");
    tell(WM_QUERYENDSESSION, 0);
    drop(a);
    drop(b);
    ensure!(until(|| groups().is_empty()), "the group should disappear");
    ensure!(session_text() == saved, "windows closed with the session were forgotten");
    tell(WM_ENDSESSION, 0);
    ensure!(c.win.visible(), "Gamma disappeared");
    drop(app);
    Ok(())
}

/// An application hides (notification area), then comes back.
pub fn hidden_and_back() -> Check {
    let s = trio()?;
    let log = diary_len();
    s.b.win.show_async(SW_HIDE);
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "tab of a hidden window");
    ensure!(diary(log).contains("hidden by its application"), "not logged: {}", diary(log));
    steady()?;
    keys(&[VK_MENU]);
    keys(&[VK_MENU]);
    s.b.win.show_async(SW_SHOW);
    pause(60);
    s.b.win.activate();
    ensure!(
        until(|| one().is_ok_and(|g| g.tabs.len() == 3)),
        "the returning window did not take its place back ({})",
        front()
    );
    let g = steady()?;
    ensure!(order_of(&g) == [s.a.win, s.b.win, s.c.win], "order: {g:?}");
    Ok(())
}

/// An excluded application is never touched; excluding it later frees its windows.
pub fn excluded() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    write_settings(|s| s.exclude("test-window.exe"));
    let p = Instance::again();
    order(&format!("group {} {}", a.win.0, b.win.0));
    pause(400);
    ensure!(groups().is_empty() && a.win.rect() == Some(a.start) && b.win.rect() == Some(b.start), "exclusion ignored");
    ensure!(!journal_path().exists(), "journal written for nothing");
    drop(p);
    let s = trio()?;
    order(&format!("exclude {}", s.a.win.0));
    ensure!(until(|| groups().is_empty()), "excluded windows stayed grouped");
    let text = fs::read_to_string(state_dir().join("settings.txt")).unwrap_or_default();
    ensure!(text.contains("exclude = test-window.exe"), "exclusion not saved");
    ensure!([&s.a, &s.b, &s.c].iter().all(|g| g.win.visible() && !g.win.minimized()), "window lost");
    Ok(())
}

/// The close button acts on release, and only if the press started on it.
pub fn close_cross() -> Check {
    let s = trio()?;
    let g = one()?;
    let (x, y) = g.close_point(1)?;
    // Pressed on the close button, released elsewhere: given up.
    drag((x, y), (x, y + 200), 6);
    pause(200);
    ensure!(s.b.win.exists() && one()?.tabs.len() == 3, "closed although the user gave up");
    // Pressed elsewhere, released on the close button.
    let e = g.empty_point()?;
    drag(e, (e.0 - 1, e.1), 1);
    ensure!(s.b.win.exists(), "closed without a click on the close button");
    // Middle button pressed outside the tabs, released on one of them.
    let ((ex, ey), (tx, ty)) = (g.empty_point()?, one()?.tab_point(1)?);
    move_to(ex, ey);
    pause(30);
    button(MOUSEEVENTF_MIDDLEDOWN);
    move_to(tx, ty);
    pause(30);
    button(MOUSEEVENTF_MIDDLEUP);
    pause(300);
    ensure!(s.b.win.exists(), "closed by a middle click started elsewhere");
    let log = diary_len();
    let (x, y) = one()?.close_point(1)?;
    click(x, y);
    ensure!(until(|| !s.b.win.exists()), "the close button does not close");
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "closed tab still there");
    ensure!(diary(log).contains("TabSpace asked it to close (Cross)"), "origin not logged: {}", diary(log));
    steady()?;
    // A window that leaves by itself must not be attributed to us.
    let mut s = s;
    let log = diary_len();
    let _ = s.a.child.kill();
    ensure!(until(|| diary(log).contains("follow-up:")), "departure not logged: {}", diary(log));
    let d = diary(log);
    ensure!(
        d.contains("TabSpace did not ask it to close") && d.contains("its program is ended"),
        "wrong explanation: {d}"
    );
    Ok(())
}

/// A busy application is minimized just when TabSpace checks the group: Windows announces it only once the application has
/// handled the change. It must not be called back, nor minimized again when the user wants it.
pub fn minimize_unannounced() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &["late=200"]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let p = Instance::start();
    let all = [a.win, b.win, c.win];
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    steady()?;
    for ms in (20..=140).step_by(20) {
        let g = steady()?;
        let place = |w: Win| g.tabs.iter().position(|t| t.0 == w).ok_or("tab lost");
        for w in [b.win, a.win] {
            let (x, y) = g.tab_point(place(w)?)?;
            click(x, y);
            ensure!(until(|| win::foreground() == w), "{ms} ms: tab not in use");
        }
        pause(ms);
        a.win.show_async(SW_MINIMIZE);
        ensure!(until(|| a.win.minimized()), "{ms} ms: not minimized");
        ensure!(!dragging::until_ms(600, || !a.win.minimized()), "{ms} ms: called back");
        ensure!(all.iter().all(|w| w.minimized()), "{ms} ms: only one minimized");
        a.win.show_async(SW_RESTORE);
        ensure!(until(|| all.iter().all(|w| !w.minimized())), "{ms} ms: incomplete return");
        pause(500);
        ensure!(all.iter().all(|w| !w.minimized()), "{ms} ms: minimized again");
        // Restored by another program, it may come back behind a window of the user.
        raise(a.win);
        let v = a.win.visible_rect().unwrap_or_default();
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
    }
    drop(p);
    Ok(())
}

/// Minimizations at any moment, with a slow application: none stays on screen.
pub fn minimize_storm() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &["own-title", "slow=250"]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let p = Instance::start();
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    steady()?;
    let all = [a.win, b.win, c.win];
    let log = diary_len();
    let (mut worst, mut seed) = (0, 12_345u32);
    for i in 0..18 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let r = (seed >> 16) as usize;
        let g = one()?;
        let (x, y) = g.tab_point(r % 3)?;
        click(x, y);
        if r & 8 != 0 {
            all[r / 16 % 3].show_async(SW_MAXIMIZE);
        }
        pause(((r >> 6) % 160) as u64);
        let t = Instant::now();
        all[(r >> 4) % 3].show_async(SW_MINIMIZE);
        ensure!(until(|| all.iter().all(|w| w.minimized())), "round {i}: still shown {:?}", all.map(|w| w.minimized()));
        worst = worst.max(t.elapsed().as_millis());
        pause(((r >> 9) % 200) as u64);
        ensure!(all.iter().all(|w| w.minimized()), "round {i}: a window came back");
        let back = all[(r >> 5) % 3];
        back.show_async(SW_RESTORE);
        ensure!(until(|| all.iter().all(|w| !w.minimized())), "round {i}: incomplete return");
        pause(250);
        ensure!(until(|| one().is_ok_and(|g| g.shown && !g.min)), "round {i}: no bar");
        // Restored by another program, it may come back behind a window of the user.
        raise(back);
        let v = back.visible_rect().unwrap_or_default();
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
        steady()?;
    }
    let again = diary(log).matches("incomplete minimization").count();
    println!("    18 minimizations, the longest {worst} ms, {again} retry(ies) needed");
    drop(p);
    Ok(())
}

/// Compact bar: 28 logical pixels, and back to normal without a restart.
pub fn compact_bar() -> Check {
    let s = trio()?;
    let g = one()?;
    let bar = |g: &GroupView| g.bar.and_then(|b| b.rect()).unwrap_or_default();
    let (top, bottom) = (bar(&g).t, g.frame.b);
    order("set bar compact");
    pause(500);
    let g = one()?;
    ensure!(g.aligned() && g.frame.t - bar(&g).t == scale(28, g.dpi()), "compact: {g:?}");
    ensure!(bar(&g).t == top && g.frame.b == bottom, "the bar or the bottom moved");
    order("set bar normal");
    pause(500);
    let g = steady()?;
    ensure!(bar(&g).t == top && g.frame.b == bottom, "back to normal: {g:?}");
    for t in ["dark", "light", "system"] {
        order(&format!("set theme {t}"));
    }
    steady()?;
    drop(s);
    Ok(())
}

/// Ctrl+Alt+Shift+arrow moves the active tab; the new order is remembered.
pub fn keyboard() -> Check {
    let s = trio()?;
    keys(&[VK_CONTROL, VK_MENU, VK_RIGHT]);
    ensure!(until(|| win::foreground() == s.b.win), "Ctrl+Alt+Right");
    keys(&[VK_CONTROL, VK_MENU, VK_SHIFT, VK_RIGHT]);
    ensure!(until(|| one().is_ok_and(|g| order_of(&g) == [s.a.win, s.c.win, s.b.win])), "Shift+Right: {:?}", one());
    ensure!(one()?.active == Some(s.b.win), "the moved tab must stay active");
    // Picker entirely with the keyboard.
    let d = TestWindow::new("Delta", (300, 300, 640, 420), &[]);
    let e = TestWindow::new("Epsilon", (340, 340, 640, 420), &[]);
    order("picker");
    ensure!(until(|| win::foreground().class() == "TabSpacePicker"), "no picker ({})", front());
    for w in [e.win, d.win] {
        // Windows are listed from top to bottom, outside existing groups.
        let at = win::applications().iter().filter(|w| ![s.a.win, s.b.win, s.c.win].contains(w)).position(|x| *x == w);
        ensure!(at.is_some_and(|i| i < 2), "bench window missing from the list");
    }
    for k in [VK_DOWN, VK_SPACE, VK_DOWN, VK_SPACE, VK_RETURN] {
        keys(&[k]);
        pause(30);
    }
    ensure!(until(|| groups().len() == 2), "group not created with the keyboard");
    let g = groups()[1].clone();
    ensure!(g.tabs.iter().all(|t| [d.win, e.win].contains(&t.0)), "wrong windows: {g:?}");
    order("set hotkeys no");
    keys(&[VK_CONTROL, VK_MENU, VK_LEFT]);
    let f = win::foreground();
    pause(200);
    ensure!(win::foreground() == f, "shortcut still active");
    Ok(())
}

/// The screens change under the group: it follows its active window and stays whole.
pub fn display_change() -> Check {
    let s = trio()?;
    let g = one()?;
    // What Windows does when a screen disappears: each window is moved separately.
    s.a.win.place(g.frame.offset(-60, 90), ZOrder::Keep);
    s.b.win.place(g.frame.offset(30, 10), ZOrder::Keep);
    tell(WM_DISPLAYCHANGE, 32);
    pause(1100);
    let g2 = steady()?;
    ensure!(g2.frame == g.frame.offset(-60, 90), "frame {:?} instead of {:?}", g2.frame, g.frame.offset(-60, 90));
    // Just after a click on a tab, when TabSpace still holds the window in its place, and at any moment around the
    // announcement: Windows moves the windows a little before it, or a little after.
    for (i, (rest, before, after)) in
        [(0, 0, 0), (0, 30, 0), (0, 60, 0), (250, 30, 0), (0, 0, 60), (0, 0, 250), (250, 0, 400)]
            .into_iter()
            .enumerate()
    {
        let from = steady()?;
        for (i, w) in [(2, s.c.win), (0, s.a.win)] {
            let (x, y) = from.tab_point(i)?;
            click(x, y);
            ensure!(until(|| win::foreground() == w), "tab {i} not active ({})", front());
        }
        pause(rest);
        let to = from.frame.offset(if i % 2 == 0 { 70 } else { -70 }, if i % 2 == 0 { 50 } else { -50 });
        if after > 0 {
            tell(WM_DISPLAYCHANGE, 32);
            pause(after);
        }
        s.a.win.place(to, ZOrder::Keep);
        s.b.win.place(to.offset(40, 20), ZOrder::Keep);
        pause(before);
        if after == 0 {
            tell(WM_DISPLAYCHANGE, 32);
        }
        pause(1100);
        let now = steady()?.frame;
        ensure!(now == to, "{rest} ms after a click, {before} ms before, {after} ms after: {now:?} instead of {to:?}");
    }
    // Maximized: the group keeps filling the work area.
    s.a.win.show_async(SW_MAXIMIZE);
    pause(500);
    tell(WM_DISPLAYCHANGE, 32);
    pause(1100);
    let g3 = steady()?;
    let m = Monitor::at_rect(g3.frame);
    ensure!(g3.max && g3.frame.b == m.work.b && g3.frame.t == m.work.t + scale(36, m.dpi), "maximized: {g3:?}");
    Ok(())
}

/// Temporary virtual desktop: what happens there does not touch the windows of the user.
struct Isolated {
    sp: Spaces,
    home: u128,
    here: u128,
    theirs: Vec<(Win, Option<Rect>, bool)>,
}

impl Isolated {
    fn go(&self, to: u128) -> bool {
        for key in [VK_RIGHT, VK_LEFT] {
            for _ in 0..8 {
                if self.sp.current() == Some(to) {
                    return true;
                }
                keys(&[VK_LWIN, VK_CONTROL, key]);
                pause(450);
            }
        }
        self.sp.current() == Some(to)
    }
    fn enter() -> Result<Self, String> {
        let sp = Spaces::open();
        let home = sp.current().ok_or("virtual desktops unavailable")?;
        let theirs = win::applications().into_iter().map(|w| (w, w.rect(), w.minimized())).collect();
        let here = sp.create().ok_or("desktop not created")?;
        let it = Self { sp, home, here, theirs };
        ensure!(it.go(here), "temporary desktop out of reach");
        pause(300);
        Ok(it)
    }
    fn untouched(&self) -> Check {
        for (w, r, m) in &self.theirs {
            ensure!(
                !w.exists() || (w.rect() == *r && w.minimized() == *m),
                "window of another program changed: {}",
                w.class()
            );
        }
        Ok(())
    }
}

impl Drop for Isolated {
    fn drop(&mut self) {
        self.go(self.home);
        self.sp.remove(self.here, self.home);
    }
}

fn native(codes: &[u16]) {
    only_ours(win::foreground(), "a shortcut");
    keys(codes);
}

/// Key sequences tried with Win, each from a free window.
const SNAPS: [(&str, &[u16]); 5] = [
    ("left", &[VK_LEFT]),
    ("right", &[VK_RIGHT]),
    ("left up", &[VK_LEFT, VK_UP]),
    ("right down", &[VK_RIGHT, VK_DOWN]),
    ("left right", &[VK_LEFT, VK_RIGHT]),
];

/// Keeps Win pressed during the whole sequence, as by hand: Snap Assist shows up only afterwards.
pub fn snap_with(keys_of: &[u16]) {
    only_ours(win::foreground(), "a shortcut");
    key_part(VK_LWIN, true);
    for &k in keys_of {
        key_part(k, true);
        key_part(k, false);
        pause(500);
    }
    key_part(VK_LWIN, false);
    pause(500);
    if !win::foreground().class().starts_with("TabSpaceTestWindow") {
        keys(&[VK_LWIN, VK_ESCAPE]);
        pause(300);
    }
}

/// Win+arrows: the group, bar included, takes the same cell as a single window.
pub fn snap() -> Check {
    let iso = Isolated::enter()?;
    let mut cells = Vec::new();
    for (name, k) in SNAPS {
        let w = TestWindow::new("Witness", (300, 250, 800, 520), &[]);
        w.win.activate();
        let v = w.win.visible_rect().unwrap_or_default();
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
        snap_with(k);
        let cell = w.win.visible_rect().ok_or("witness lost")?;
        println!("    witness {name}: {cell:?}, snapped={}", w.win.arranged());
        // Once free, a window takes back the place it had, not a cell.
        cells.push(w.win.arranged().then_some(cell));
    }
    let mut wrong = Vec::new();
    for ((name, k), cell) in SNAPS.into_iter().zip(cells) {
        let s = trio()?;
        let above = |g: &GroupView| Rect { t: g.frame.t - scale(36, g.dpi()), ..g.frame };
        let home = above(&steady()?);
        snap_with(k);
        let g = steady()?;
        let whole = above(&g);
        println!("    group {name}: bar included {whole:?}");
        if !whole.close_to(cell.unwrap_or(home), 2) {
            wrong.push(name);
        }
        let (x, y) = g.tab_point(1)?;
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "{name}: tab inactive once snapped");
        ensure!(steady()?.frame == g.frame, "{name}: the frame changes with the tab");
        drop(s);
    }
    ensure!(wrong.is_empty(), "cell different from that of a single window: {wrong:?}");
    iso.untouched()
}

/// Win+← then Win+→: Windows frees the window, then moves it. Here it takes longer than the time after which TabSpace looks
/// at a group, which must not be put back on the left between the two.
pub fn snap_between() -> Check {
    let iso = Isolated::enter()?;
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &["wavers=200"]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let app = spaces::started_with("", &[&a, &b])?;
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");
    let home = steady()?.frame;
    for turn in 1..=3 {
        only_ours(win::foreground(), "a shortcut");
        key_part(VK_LWIN, true);
        let mut between = false;
        for k in [VK_LEFT, VK_RIGHT] {
            key_part(k, true);
            key_part(k, false);
            let end = Instant::now() + Duration::from_millis(900);
            while Instant::now() < end {
                let moved = a.win.visible_rect().is_none_or(|r| r.l > 20);
                between |= k == VK_RIGHT && !a.win.arranged() && !moved;
                pause(5);
            }
        }
        key_part(VK_LWIN, false);
        pause(300);
        ensure!(between, "turn {turn}: the moment between the two steps was not seen");
        let now = steady()?.frame;
        ensure!(now.close_to(home, 2), "turn {turn}: {now:?} instead of {home:?}");
        ensure!(win::foreground() == a.win, "turn {turn}: {}", front());
    }
    drop((app, a, b));
    iso.untouched()
}

/// Dragged by its title bar to an edge of the screen: the group takes the same cell as a single window.
pub fn snap_by_mouse() -> Check {
    snap_dragged(|g| Ok((g.frame.l + 300, g.frame.t + 14)), false)
}

/// Same, dragged by the empty part of the bar.
pub fn snap_by_bar() -> Check {
    snap_dragged(GroupView::empty_point, true)
}

/// `by_bar`: TabSpace moves the group, not Windows. An edge shared with another screen is then only a way through.
fn snap_dragged(grip: fn(&GroupView) -> Result<(i32, i32), String>, by_bar: bool) -> Check {
    let iso = Isolated::enter()?;
    let dropped = |w: Win, from: (i32, i32), to: (i32, i32)| {
        let mut h = Hold::on(from);
        h.to(to, 40);
        // Windows shows the cell before the release.
        pause(500);
        h.rest();
        pause(700);
        if !win::foreground().class().starts_with("TabSpaceTestWindow") {
            keys(&[VK_LWIN, VK_ESCAPE]);
            pause(300);
        }
        w.visible_rect().ok_or("window lost")
    };
    let work = Monitor::at_point(900, 500).work;
    for (name, to) in [("left", (0, 500)), ("top", (900, 0)), ("right", (work.r - 1, 500))] {
        let w = TestWindow::new("Witness", (300, 250, 800, 520), &[]);
        let v = w.win.visible_rect().unwrap_or_default();
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
        let cell = dropped(w.win, (v.l + 300, v.t + 14), to)?;
        let held = (w.win.arranged(), w.win.zoomed());
        println!("    witness {name}: {cell:?}, snapped={} maximized={}", held.0, held.1);
        if !(held.0 || held.1) {
            println!("    no snapping on this side, next to another screen");
            continue;
        }
        drop(w);
        let s = trio()?;
        let g = steady()?;
        dropped(s.a.win, grip(&g)?, to)?;
        let now = steady()?;
        let whole = Rect { t: now.frame.t - scale(36, now.dpi()), ..now.frame };
        println!("    group {name}: bar included {whole:?}");
        let beyond = match name {
            "left" => (to.0 - 1, to.1),
            "right" => (to.0 + 1, to.1),
            _ => (to.0, to.1 - 1),
        };
        if by_bar && Monitor::all().iter().any(|m| m.contains(beyond.0, beyond.1)) {
            println!("    {name}: edge shared with another screen");
            // Dropped mostly on the other screen, the windows take the size that they have at its density.
            let there = |v: i32| (f64::from(v) * f64::from(now.dpi()) / f64::from(g.dpi())).round() as i32;
            let wanted = Rect::new(0, 0, there(g.frame.w()), there(g.frame.h()));
            let same = Rect::new(0, 0, now.frame.w(), now.frame.h()).close_to(wanted, 2);
            ensure!(same && !now.max, "{name}: docked on a way through: {:?}, from {:?}", now.frame, g.frame);
            continue;
        }
        ensure!(whole.close_to(cell, 2), "{name}: cell different from that of a single window");
        // Pulled away from there, it finds its size again.
        let mut h = Hold::on(grip(&now)?);
        h.to((700, 460), 30);
        h.rest();
        let back = steady()?;
        let size = |g: &GroupView| (g.frame.w(), g.frame.h());
        ensure!(size(&back) == size(&g), "{name}: size {:?} instead of {:?}", size(&back), size(&g));
    }
    iso.untouched()
}

pub fn panel() -> bool {
    win::foreground().class() == "Windows.UI.Core.CoreWindow"
}

/// The Start menu is on screen, with or without the keyboard. Windows leaves its panels out of the list of windows: only
/// looking at points of the screen finds them.
pub fn panel_open() -> bool {
    let covered = |x, y| {
        // SAFETY: call without pointer.
        let w = Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) });
        let path = || win::process_path(w.owner_ids().0).unwrap_or_default();
        w.class() == "Windows.UI.Core.CoreWindow"
            && ["StartMenuExperienceHost.exe", "SearchHost.exe"].iter().any(|n| path().ends_with(n))
    };
    panel()
        || Monitor::all().into_iter().any(|m| {
            let (w, h) = (m.w() / 12, m.h() / 12);
            (0..144).any(|i| covered(m.l + w / 2 + w * (i % 12), m.t + h / 2 + h * (i / 12)))
        })
}

/// The test may open a panel of Windows, which never stays on screen after it.
pub struct PanelAllowed(());

impl PanelAllowed {
    pub fn new() -> Self {
        PANEL.store(true, Ordering::Relaxed);
        Self(())
    }
}

impl Drop for PanelAllowed {
    fn drop(&mut self) {
        close_panel();
        PANEL.store(false, Ordering::Relaxed);
    }
}

/// Closes the Start menu that a test opened: the Windows key does it. It may stay on screen without the keyboard, and
/// would then receive the clicks of the next scenarios.
pub fn close_panel() {
    for _ in 0..3 {
        if !panel_open() {
            return;
        }
        keys(&[VK_LWIN]);
        until(|| !panel_open());
    }
}

/// Waits until nothing covers this point of the bar. The Start menu covers the whole screen for a moment while it opens and
/// closes: free once is not enough.
pub fn uncovered(bar: Option<Win>, (x, y): (i32, i32)) -> Check {
    // SAFETY: call without pointer.
    let under = || Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) });
    let free = until(|| (0..15).all(|_| (Some(under()) == bar, pause(10)).0));
    ensure!(free, "the panel covers the tab: {} {:?} ({})", under().class(), under().rect(), front());
    Ok(())
}

/// A Windows panel (Start menu, notification) has the keyboard: a click on a tab activates it anyway.
pub fn shell_panel() -> Check {
    let _closed = PanelAllowed::new();
    let _s = trio()?;
    for i in 0..3 {
        keys(&[VK_LWIN]);
        let open = until(panel);
        pause(400);
        let front_before = front();
        let g = one()?;
        // The first tab: the others may be hidden by the menu.
        let (x, y) = g.tab_point(0)?;
        uncovered(g.bar, (x, y))?;
        click(x, y);
        let done = until(|| win::foreground() == g.tabs[0].0);
        println!("    panel in front: {open} ({front_before}), attempt {i}, tab activated: {done}");
        ensure!(open, "the Start menu did not open ({front_before})");
        ensure!(done, "attempt {i}: tab not activated (in front: {})", front());
        steady()?;
        println!("    after tab 0: {}; tabs at {:?} and {:?}", front(), g.tab_point(0)?, g.tab_point(2)?);
        let (x, y) = g.tab_point(2)?;
        uncovered(g.bar, (x, y))?;
        click(x, y);
        ensure!(until(|| win::foreground() == g.tabs[2].0), "attempt {i}: next click without effect");
        println!("    after tab 2: {}", front());
        ensure!(one()?.bar.is_some_and(Win::refuses_activation), "the bar can still be activated");
    }
    Ok(())
}

/// Same, but the pointer already rests on the tab when the menu opens: no movement warns the bar before the click.
pub fn shell_panel_still() -> Check {
    struct Closed;
    impl Drop for Closed {
        fn drop(&mut self) {
            close_panel();
            PANEL.store(false, Ordering::Relaxed);
        }
    }
    let _s = trio()?;
    let _closed = Closed;
    PANEL.store(true, Ordering::Relaxed);
    // Sooner, the opening menu may take the click for itself: the bar then hears nothing of it.
    for wait in [100, 200, 400, 700] {
        let g = one()?;
        let (x, y) = g.tab_point(2)?;
        uncovered(g.bar, (x, y))?;
        click(x, y);
        ensure!(until(|| win::foreground() == g.tabs[2].0), "Gamma not active ({})", front());
        let (x, y) = one()?.tab_point(0)?;
        move_to(x, y);
        pause(400);
        keys(&[VK_LWIN]);
        ensure!(until(panel), "the Start menu did not open ({})", front());
        pause(wait);
        let before = front();
        // Nothing between the check and the click: the menu is still moving.
        uncovered(g.bar, (x, y))?;
        press(x, y);
        button(MOUSEEVENTF_LEFTUP);
        println!("    clicked {wait} ms after the menu opened, in front: {before}");
        let done = until(|| win::foreground() == g.tabs[0].0);
        ensure!(done, "clicked {wait} ms after the menu opened: tab not activated (in front: {})", front());
        steady()?;
        ensure!(until(|| one().is_ok_and(|g| g.bar.is_some_and(Win::refuses_activation))), "the bar stays activable");
    }
    Ok(())
}

/// Win+D: the group disappears, then comes back whole.
pub fn show_desktop() -> Check {
    let press = |how: fn(&[u16])| {
        how(&[VK_LWIN, b'D'.into()]);
        Ok(())
    };
    desktop_shown(&|| press(native), &|| press(keys))
}

/// The same by the command of TabSpace, which asks the shell of Windows.
pub fn show_desktop_by_command() -> Check {
    let run = || commanding::asks(&["command", "run", "windows.show-desktop"]);
    desktop_shown(&run, &run)
}

fn desktop_shown(away: &dyn Fn() -> Check, back: &dyn Fn() -> Check) -> Check {
    let iso = Isolated::enter()?;
    let s = trio()?;
    let f = one()?.frame;
    for turn in 0..3 {
        away()?;
        pause(900);
        let seen = |g: &TestWindow| !g.win.minimized() && on_top(g.win);
        println!(
            "    desktop shown {turn}: minimized {:?}, bar visible {}",
            [&s.a, &s.b, &s.c].map(|g| g.win.minimized()),
            one()?.shown
        );
        ensure!(![&s.a, &s.b, &s.c].iter().any(|g| seen(g)), "a window is still shown");
        ensure!(!one()?.bar.is_some_and(|b| b.visible() && on_top(b)), "the bar is still shown");
        back()?;
        pause(1200);
        let g = steady()?;
        ensure!(g.frame.close_to(f, 1) && g.tabs.iter().all(|t| !t.0.minimized()), "return {turn}: {g:?}");
        let (x, y) = g.tab_point(turn % 3)?;
        click(x, y);
        ensure!(until(|| win::foreground() == g.tabs[turn % 3].0), "tabs inactive afterwards");
        steady()?;
    }
    drop(s);
    iso.untouched()
}

/// True if the top middle of the window is really what is seen at that place.
fn on_top(w: Win) -> bool {
    let Some(r) = w.visible_rect() else { return false };
    // SAFETY: call without pointer.
    let under = unsafe { GetAncestor(WindowFromPoint(POINT { x: (r.l + r.r) / 2, y: r.t + 12 }), GA_ROOT) };
    Win::from_hwnd(under) == w
}

/// Real applications handled roughly for 50 s: no window may disappear.
///
/// `BENCH_WINDOWS` gives their numbers. With `BENCH_WITNESS=1`, the same minimizations and maximizations are
/// done without TabSpace, to know whether a disappearance is due to it.
pub fn endurance() -> Check {
    let wins: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|v| v.parse().ok())
        .map(Win)
        .filter(|w| w.exists())
        .collect();
    ensure!(wins.len() > 1, "at least two real windows, started for the test, are needed");
    let alone = env::var_os("BENCH_WITNESS").is_some();
    let name = |w: Win| {
        let p = win::process_path(w.owner_ids().0).unwrap_or_default();
        format!("{} {}", w.0, p.rsplit('\\').next().unwrap_or("?"))
    };
    let names: Vec<String> = wins.iter().map(|&w| name(w)).collect();
    let start: Vec<Option<Rect>> = wins.iter().map(|w| w.rect()).collect();
    let group = || order(&format!("group {}", wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")));
    let mut app = (!alone).then(Instance::start);
    // What each application says to the taskbar by itself. Real ones have an identifier of their own.
    let buttons: Vec<_> = wins.iter().map(|&w| taskbar::said(w)).collect();
    let given_back = |when: &str| -> Check {
        for ((&w, n), b) in wins.iter().zip(&names).zip(&buttons) {
            ensure!(taskbar::said(w) == *b, "{when}: {n} says {:?} to the taskbar instead of {b:?}", taskbar::said(w));
        }
        Ok(())
    };
    if app.is_some() {
        order("set taskbar-groups yes");
        group();
        pause(900);
        let ours = |&w: &Win| taskbar::said(w).is_some_and(|v| v[MODEL].is_ours());
        ensure!(until(|| wins.iter().all(ours)), "not one button for the group");
    }
    let log = diary_len();
    let (began, mut seed, mut turns, mut kills) = (Instant::now(), 2026u32, 0, 0);
    let mut last = "start";
    while began.elapsed().as_secs() < 50 {
        for (w, n) in wins.iter().zip(&names) {
            ensure!(w.exists(), "round {turns}, after \"{last}\": {n} disappeared.\n{}", diary(log));
        }
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let r = (seed >> 16) as usize;
        let w = wins[(r >> 3) % wins.len()];
        turns += 1;
        match r % 8 {
            0..=2 if !alone => {
                last = "click on a tab";
                if let Some(g) = one().ok().filter(|g| g.shown) {
                    // A window of the user may have come to the front during a
                    // minimization.
                    g.bar.into_iter().chain(g.active).for_each(raise);
                    let (x, y) = g.tab_point(r % g.tabs.len())?;
                    click(x, y);
                }
            }
            3 | 4 => {
                last = "maximize then restore";
                w.show_async(SW_MAXIMIZE);
                pause(500);
                w.show_async(SW_RESTORE);
            }
            5 | 6 => {
                last = "minimize then restore";
                w.show_async(SW_MINIMIZE);
                if alone {
                    wins.iter().for_each(|w| w.show_async(SW_MINIMIZE));
                }
                ensure!(
                    until(|| wins.iter().all(|w| w.minimized())),
                    "round {turns}: {} minimized, left {:?}; {:?}\n{}",
                    name(w),
                    wins.iter().filter(|w| !w.minimized()).map(|&w| name(w)).collect::<Vec<_>>(),
                    one(),
                    diary(log)
                );
                wins.iter().take(if alone { wins.len() } else { 1 }).for_each(|w| w.show_async(SW_RESTORE));
                // Nobody can minimize a window that is not back yet: Windows would ignore the request.
                ensure!(
                    until(|| wins.iter().all(|w| !w.minimized())),
                    "round {turns}: still minimized {:?}\n{}",
                    wins.iter().filter(|w| w.minimized()).map(|&w| name(w)).collect::<Vec<_>>(),
                    diary(log)
                );
            }
            _ if !alone && kills < 3 => {
                last = "TabSpace killed, repaired, restarted";
                kills += 1;
                if let Some(p) = app.as_mut() {
                    p.0.kill().map_err(|e| e.to_string())?;
                }
                ensure!(until(|| !journal_path().exists()), "the guardian did nothing");
                given_back("after a forced stop")?;
                app = Some(Instance::again());
            }
            _ => last = "pause",
        }
        pause(350);
    }
    let retries = diary(log).matches("incomplete minimization").count();
    drop(app);
    pause(900);
    for ((w, n), r) in wins.iter().zip(&names).zip(&start) {
        ensure!(w.exists() && w.visible(), "{n} disappeared at the end\n{}", diary(log));
        if !alone && w.rect() != *r {
            println!("    {n} returned at {:?} instead of {r:?}", w.rect());
        }
    }
    given_back("at the end")?;
    println!("    {turns} actions on {} windows, {kills} forced stops, {retries} minimization retry(ies)", wins.len());
    Ok(())
}

/// The program itself refuses to test on a real state folder, and to touch a window that is not a test window.
pub fn isolation_holds() -> Check {
    let real = env::temp_dir().join(format!("tabspace-like-real-{}", std::process::id()));
    fs::create_dir_all(&real).map_err(|e| e.to_string())?;
    let kept = "tabspace-groups 1\n";
    fs::write(real.join("groups.txt"), kept).map_err(|e| e.to_string())?;
    let run = |c: &mut Command| c.stderr(Stdio::null()).status().ok().and_then(|s| s.code());
    let unmarked = run(Command::new(exe("tabspace.exe")).env("TABSPACE_DIR", &real));
    let missing = run(Command::new(exe("tabspace.exe")).env_remove("TABSPACE_DIR"));
    let same = fs::read_to_string(real.join("groups.txt")).is_ok_and(|t| t == kept);
    let only = fs::read_dir(&real).map_or(0, Iterator::count) == 1;
    let _ = fs::remove_dir_all(&real);
    let refused = Some(isolation::REFUSED);
    ensure!(unmarked == refused && missing == refused, "started on a real folder: {unmarked:?}, {missing:?}");
    ensure!(same && only, "the real folder was touched");

    let a = TestWindow::new("Alpha", (300, 220, 700, 480), &[]);
    // A window of the bench whose class is not that of a test window stands for a window of the user.
    let stranger = TestWindow::new("Stranger", (420, 300, 620, 420), &["class=SomeoneElse"]);
    let _p = Instance::start();
    order(&format!("group {} {}", a.win.0, stranger.win.0));
    pause(500);
    ensure!(groups().is_empty(), "a window of the user was grouped by a test");
    ensure!(stranger.win.rect() == Some(stranger.start), "a window of the user was moved by a test");
    Ok(())
}

/// Version 0.1.0 is killed with a group open, then replaced by this one in the same folder: the windows come
/// back, the settings and the groups are adopted. `BENCH_OLD` names the executable of version 0.1.0.
pub fn upgrade() -> Check {
    let old = PathBuf::from(env::var("BENCH_OLD").map_err(|_| "BENCH_OLD is not set")?);
    let dir = env::temp_dir().join("tabspace-upgrade");
    let _ = fs::remove_dir_all(&dir);
    let program = dir.join("tabspace.exe");
    let io = |e: std::io::Error| e.to_string();
    fs::create_dir_all(dir.join("etat")).map_err(io)?;
    fs::copy(old, &program).map_err(io)?;
    // This run uses the folder next to the program, as an ordinary installation does.
    isolation::prepare(&dir.join("state")).map_err(io)?;
    fs::write(dir.join("etat/reglages.txt"), "theme = sombre\nexclure = jeu.exe\n").map_err(io)?;
    let launch = || Command::new(&program).env_remove("TABSPACE_DIR").env("TABSPACE_PANNE", "sans-gardien").spawn();

    let a = TestWindow::new("Alpha", (300, 220, 700, 480), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let mut first = Instance(launch().map_err(io)?);
    // The new program gives orders to the old one.
    ensure!(until(|| order(&format!("group {} {}", a.win.0, b.win.0))), "version 0.1.0 does not answer");
    ensure!(until(|| a.win.rect() == b.win.rect()), "not grouped by version 0.1.0");
    ensure!(until(|| dir.join("etat/groupes.txt").exists()), "groups not saved by version 0.1.0");
    first.0.kill().map_err(io)?;
    let _ = first.0.wait();
    ensure!(dir.join("etat/journal.txt").exists(), "no journal left by version 0.1.0");

    fs::copy(exe("tabspace.exe"), &program).map_err(io)?;
    // Only the identical windows come back into a group: enough to see that the groups were adopted.
    let second = Instance(launch().map_err(io)?);
    ensure!(until(|| groups().len() == 1), "the group of version 0.1.0 was not formed again");
    ensure!(!dir.join("etat/journal.txt").exists(), "the old journal would be replayed again");
    drop(second);
    ensure!(until(|| a.win.rect() == Some(a.start) && b.win.rect() == Some(b.start)), "windows not returned");
    let text = fs::read_to_string(dir.join("state/settings.txt")).map_err(io)?;
    ensure!(text.contains("theme = dark") && text.contains("exclude = jeu.exe"), "settings lost: {text}");
    ensure!(dir.join("etat/reglages.txt").exists(), "the old settings were removed");
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

/// A hidden tab that is maximized again and again is not a window of fixed size: once it is left alone, it takes the frame
/// of the group back. Up to 0.5.3, it stayed maximized under the others for ever.
pub fn maximized_under() -> Check {
    let s = trio()?;
    let g = steady()?;
    let t = Instant::now();
    let mut i = 0;
    while t.elapsed() < Duration::from_secs(4) {
        // Something must happen in the group for TabSpace to look at its windows.
        if i % 12 == 0 {
            let (x, y) = g.tab_point(if i % 24 == 0 { 2 } else { 0 })?;
            click(x, y);
        }
        i += 1;
        s.b.win.show_async(SW_MAXIMIZE);
        pause(40);
    }
    s.b.win.show_async(SW_MAXIMIZE);
    pause(200);
    let (x, y) = g.tab_point(0)?;
    click(x, y);
    ensure!(until_aligned(6), "Beta stayed at {:?}: {:?}", s.b.win.rect(), one());
    let frame = one()?.frame;
    ensure!(Monitor::at_rect(frame).full.covers(frame), "the group grew out of the screen: {frame:?}");
    let rigid = dump().lines().any(|l| l.starts_with(&format!("tab {} ", s.b.win.0)) && l.contains("rigid=true"));
    ensure!(!rigid, "Beta is taken for a window of fixed size");
    Ok(())
}

fn until_aligned(seconds: u64) -> bool {
    let t = Instant::now();
    while t.elapsed().as_secs() < seconds {
        if one().is_ok_and(|g| g.aligned()) {
            return true;
        }
        pause(50);
    }
    false
}

/// What a process holds: objects of drawing, of windows, handles, threads.
fn held(pid: u32) -> [u32; 4] {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        GetProcessHandleCount, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    let (gdi, user) = mission::handles(pid);
    let (mut handles, mut threads) = (0, 0);
    // SAFETY: read rights on a process of the test and a list of processes, both closed by `Handle`; structures of the
    // announced size.
    unsafe {
        let h = win::Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid));
        GetProcessHandleCount(h.0, &mut handles);
        let all = win::Handle(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0));
        let mut p = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(all.0, &mut p) != 0;
        while more {
            if p.th32ProcessID == pid {
                threads = p.cntThreads;
            }
            more = Process32NextW(all.0, &mut p) != 0;
        }
    }
    [gdi, user, handles, threads]
}

/// Groups formed, used and dissolved again and again: nothing is left behind, and the last ones cost what the first did.
pub fn groups_lasting() -> Check {
    const TURNS: u32 = 120;
    let _app = Instance::start();
    let pid = control().owner_ids().0;
    let wins: Vec<TestWindow> =
        (0..5).map(|i| TestWindow::new(&format!("Window {i}"), (300 + 20 * i, 260, 800, 500), &[])).collect();
    let all = wins.iter().map(|w| w.win.0.to_string()).collect::<Vec<_>>().join(" ");
    let first = wins[0].win;
    let turn = |i: u32| -> Check {
        order(&format!("group {all}"));
        ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 5 && g.aligned())), "turn {i}: not grouped");
        order(&format!("pin {}", first.0));
        order(&format!("look {} side {}", first.0, if i.is_multiple_of(2) { "left" } else { "bottom" }));
        ensure!(until(|| one().is_ok_and(|g| g.pinned == 1 && g.aligned())), "turn {i}: not changed: {:?}", one());
        order(&format!("dissolve {}", first.0));
        ensure!(until(|| groups().is_empty()), "turn {i}: not dissolved");
        Ok(())
    };
    // The caches and the heap reach their usual size.
    (0..20).try_for_each(turn)?;
    pause(1500);
    let (mut half, mut seen) = (Vec::new(), Vec::new());
    for part in 0..3 {
        seen.push((held(pid), usage(&[pid])));
        if part < 2 {
            let began = usage(&[pid]).0;
            (0..TURNS / 2).try_for_each(turn)?;
            half.push((usage(&[pid]).0 - began) / f64::from(TURNS / 2));
            pause(1500);
        }
    }
    let ([gdi, user, handles, threads], before) = seen[0];
    let ([gdi2, user2, handles2, threads2], after) = seen[2];
    println!(
        "    {TURNS} groups: drawing {gdi} -> {gdi2}, windows {user} -> {user2}, handles {handles} -> {handles2}, threads \
         {threads} -> {threads2}"
    );
    println!(
        "    private memory {:.2} -> {:.2} -> {:.2} MB, processor {:.1} then {:.1} ms a time",
        before.1, seen[1].1.1, after.1, half[0], half[1]
    );
    // One left at each turn would make 120.
    ensure!(gdi2 <= gdi + 4 && user2 <= user + 10 && handles2 <= handles + 15, "handles left behind");
    ensure!(threads2 <= threads + 3, "threads left behind");
    let more = after.1 - before.1;
    ensure!(more as i32 <= 1, "{more:.1} MB left behind");
    Ok(())
}
