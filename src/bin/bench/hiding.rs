//! Prototype of independent Spaces: how can the windows of one screen be put away while another screen stays as it is?
//!
//! Only windows of the bench. Nothing here is used by TabSpace. What was learnt is in
//! `docs/research/independent-spaces.md`.

use super::movement::composition::Glance;
use super::spaces::Desktops;
use super::thumbnails::{COLOR, FREEZE, Host, look, tell};
use super::*;
use std::collections::HashMap;
use std::ffi::c_void;
use tabspace::model::board::{Board, Seen, SpaceId};
use tabspace::model::geom::parking_spot;
use windows_sys::Win32::System::Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SW_HIDE, SW_SHOWNA};
use windows_sys::core::GUID;

/// Ways to put a window away.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum How {
    /// Out of every screen. Documented.
    Park,
    /// Documented.
    Minimize,
    /// `ShowWindow(SW_HIDE)`. Documented.
    Hide,
    /// `IApplicationView::SetCloak` of Explorer, as other managers do. Not documented.
    Cloak,
    /// To another virtual desktop, through Explorer. Not documented.
    Desktop,
}

type Raw = *mut c_void;

/// Object of Explorer. Kept until the end of the bench: the prototype gives nothing back.
struct Views(Raw);

impl Views {
    fn open() -> Option<Self> {
        const SHELL: GUID = GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239);
        const PROVIDER: GUID = GUID::from_u128(0x6d5140c1_7436_11ce_8034_00aa006009fa);
        const VIEWS: GUID = GUID::from_u128(0x1841c6d7_4f9d_42c0_af41_8747538f10e5);
        type Query = unsafe extern "system" fn(Raw, *const GUID, *const GUID, *mut Raw) -> i32;
        let (mut shell, mut views) = (std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: valid pointers, each used only on success; QueryService is at index 3 of IServiceProvider.
        unsafe {
            if CoCreateInstance(&SHELL, std::ptr::null_mut(), CLSCTX_LOCAL_SERVER, &PROVIDER, &mut shell) < 0 {
                return None;
            }
            method::<Query>(shell, 3)(shell, &VIEWS, &VIEWS, &mut views);
        }
        (!views.is_null()).then_some(Self(views))
    }
    fn cloak(&self, w: Win, on: bool) -> bool {
        type View = unsafe extern "system" fn(Raw, isize, *mut Raw) -> i32;
        type SetCloak = unsafe extern "system" fn(Raw, u32, i32) -> i32;
        let mut view = std::ptr::null_mut();
        // SAFETY: index 6 of the collection finds the view of a window; index 12 of the view hides it.
        unsafe {
            method::<View>(self.0, 6)(self.0, w.0, &mut view) >= 0
                && !view.is_null()
                && method::<SetCloak>(view, 12)(view, 1, if on { 2 } else { 0 }) >= 0
        }
    }
}

/// # Safety
/// `F` is the signature of the method at index `i` of this object.
unsafe fn method<F: Copy>(object: Raw, i: usize) -> F {
    // SAFETY: a COM object starts with a pointer to its method table; the caller guarantees the rest.
    unsafe { (*object.cast::<*const Raw>()).add(i).cast::<F>().read() }
}

struct Away {
    how: How,
    views: Views,
    desks: Desktops,
    other: u128,
}

impl Away {
    fn put(&self, wins: &[(Win, Rect)], away: bool) {
        let all = Monitor::all();
        for &(w, home) in wins {
            match (self.how, away) {
                (How::Park, true) => w.move_to(parking_spot(home, Monitor::at_rect(home).full, &all)),
                (How::Park, false) => w.move_to((home.l, home.t)),
                (How::Minimize, true) => w.minimize(),
                (How::Minimize, false) => w.unminimize(),
                (How::Hide, on) => w.show_async(if on { SW_HIDE } else { SW_SHOWNA }),
                (How::Cloak, on) => _ = self.views.cloak(w, on),
                (How::Desktop, on) => {
                    _ = self.desks.sp.move_window(w, if on { self.other } else { self.desks.home() });
                }
            }
            // Windows may have put it behind the others.
            if !away && self.how != How::Park {
                raise(w);
            }
        }
    }
}

fn colour(i: usize) -> u32 {
    0x20_30c0 + (i as u32) * 0x16_0d00
}

fn middle(r: Rect) -> (i32, i32) {
    ((r.l + r.r) / 2, (r.t + r.b) / 2)
}

/// One look at the screens: is each window seen at its place?
fn seen(wins: &[(Win, Rect)], colours: &[u32]) -> Result<Vec<bool>, String> {
    let all = Monitor::all();
    let whole = all.iter().fold(all[0], |a, s| Rect::new(a.l.min(s.l), a.t.min(s.t), a.r.max(s.r), a.b.max(s.b)));
    // A thin row through the middle of the windows would miss the second line of them: one row for each.
    wins.iter()
        .zip(colours)
        .map(|(w, &c)| {
            let (x, y) = middle(w.1);
            ensure!(whole.contains(x, y), "window outside the screens");
            let mut at = Glance::open(Rect::new(x, y, x + 1, y + 1))?;
            // Blue and red are the other way round in a bitmap.
            let p = at.row()[0] & 0xff_ffff;
            Ok(p == (c & 0xff) << 16 | c & 0xff00 | c >> 16)
        })
        .collect()
}

/// Milliseconds until every window is on screen, or none is. Measured on the last one: reading the screen takes a frame.
fn wait(wins: &[(Win, Rect)], shown: bool) -> Option<f64> {
    let t = Instant::now();
    let colours: Vec<u32> = (0..wins.len()).map(colour).collect();
    let last = wins.len() - 1;
    let of = |i: usize| seen(&wins[i..=i], &colours[i..=i]).is_ok_and(|s| s[0] == shown);
    while !of(last) {
        if t.elapsed().as_millis() > 1500 {
            return None;
        }
    }
    let took = t.elapsed().as_secs_f64() * 1000.0;
    // The others were asked before it. Late ones make the figure wrong: said as a failure.
    (0..last).all(of).then_some(took)
}

fn shows(w: (Win, Rect), c: u32) -> bool {
    seen(&[w], &[c]).is_ok_and(|s| s[0])
}

fn middle_of(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    match v {
        [] => "never".into(),
        _ => format!("{:.0} ms (worst {:.0})", v[v.len() / 2], v[v.len() - 1]),
    }
}

pub fn park() -> Check {
    hiding(How::Park)
}
pub fn minimize() -> Check {
    hiding(How::Minimize)
}
pub fn hide() -> Check {
    hiding(How::Hide)
}
pub fn cloak() -> Check {
    hiding(How::Cloak)
}
pub fn desktop() -> Check {
    hiding(How::Desktop)
}

/// Runs the script named by `BENCH_LOOK`, if any, for what only another program can read: the taskbar.
fn aside(when: &str) {
    if let Ok(script) = std::env::var("BENCH_LOOK") {
        println!("    {when}, seen by the script:");
        let _ =
            Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &script]).status();
    }
}

/// Looks at one way, state by state.
fn hiding(how: How) -> Check {
    let desks = Desktops::enter()?;
    let other = desks.add("parting")?;
    let away = Away { how, views: Views::open().ok_or("no view of the windows")?, desks, other };
    let screens = Monitor::all();
    if screens.len() < 2 {
        return skipped("a second screen is needed");
    }
    let (one, two) = (screens[0], screens[1]);
    let put = |s: Rect, i: i32| (s.l + 40 + (i % 4) * 230, s.t + 60 + (i / 4) * 330, 220, 300);
    let mine: Vec<TestWindow> = (0..8).map(|i| TestWindow::new(&format!("Parting {i}"), put(two, i), &[])).collect();
    let stay = TestWindow::new("Parting stays", put(one, 0), &[]);
    for (i, w) in mine.iter().enumerate() {
        tell(w, COLOR, colour(i));
    }
    pause(300);
    let wins: Vec<(Win, Rect)> = mine.iter().map(|w| (w.win, w.win.rect().unwrap_or_default())).collect();
    let still = stay.win.rect();
    ensure!(wait(&wins, true).is_some(), "the test windows are not all on screen");
    {
        let (mut out, mut back) = (Vec::new(), Vec::new());
        win::claim_front();
        stay.win.activate();
        pause(200);
        ensure!(win::foreground() == stay.win, "the window that stays is not in front");
        aside("before");
        for _ in 0..12 {
            away.put(&wins, true);
            out.extend(wait(&wins, false));
            pause(120);
            away.put(&wins, false);
            back.extend(wait(&wins, true));
            pause(120);
        }
        println!("    away in {}, back in {}", middle_of(&mut out), middle_of(&mut back));
        until(|| wins.iter().all(|w| w.0.rect() == Some(w.1)));
        let same = wins.iter().filter(|w| w.0.rect() == Some(w.1)).count();
        println!("    same place after 12 round trips: {same} of {}", wins.len());
        println!(
            "    other screen: same place {}, still in front {}",
            stay.win.rect() == still,
            win::foreground() == stay.win
        );

        away.put(&wins, true);
        pause(600);
        let alt_tab = win::applications().iter().filter(|a| wins.iter().any(|w| w.0 == **a)).count();
        println!("    while away: {alt_tab} of {} in the list of Windows", wins.len());
        aside("away");
        tell(&mine[0], COLOR, 0x90_3020);
        pause(200);
        let new = look(&Host::new(), mine[0].win, 0x90_3020).after.is_some();
        let old = look(&Host::new(), mine[0].win, colour(0)).after.is_some();
        println!("    picture of a window changed while away: as it is now {new}, as it was {old}");
        tell(&mine[0], COLOR, colour(0));
        // As a click in the taskbar, or a link opened by another application, does.
        win::claim_front();
        wins[1].0.activate();
        pause(700);
        println!(
            "    asked to the front while away: in front {}, on screen {}, other desktop {}",
            win::foreground() == wins[1].0,
            shows(wins[1], colour(1)),
            away.desks.sp.current() == Some(away.other)
        );
        if away.desks.sp.current() != Some(away.desks.home()) {
            away.desks.go(away.desks.home())?;
        }
        away.put(&wins, false);
        pause(500);

        // An application that does not answer, called so by Windows or not yet.
        for (name, before) in [("busy", 100), ("frozen", 5600)] {
            raise(wins[2].0);
            pause(200);
            ensure!(shows(wins[2], colour(2)), "the window to freeze is not on screen");
            tell(&mine[2], FREEZE, before as u32 + 2500);
            pause(before);
            away.put(&wins[2..3], true);
            pause(700);
            println!("    {name} (hung {}): away {}", wins[2].0.hung(), !shows(wins[2], colour(2)));
            pause(2400);
            away.put(&wins[2..3], false);
            pause(600);
        }

        // Maximized, there and back.
        let big = &mine[3];
        big.win.show_async(SW_MAXIMIZE);
        ensure!(until(|| big.win.zoomed()), "not maximized");
        pause(400);
        let at = big.win.rect().unwrap_or_default();
        away.put(&[(big.win, at)], true);
        pause(500);
        let kept = big.win.zoomed();
        away.put(&[(big.win, at)], false);
        pause(500);
        println!(
            "    maximized: still so away {kept}, back {}, same place {}",
            big.win.zoomed(),
            big.win.rect() == Some(at)
        );
        big.win.show_async(SW_RESTORE);
        pause(500);
        println!("    then restored where it was: {}", big.win.rect() == Some(wins[3].1));
        for w in &wins {
            w.0.show_async(SW_SHOWNA);
            w.0.move_to((w.1.l, w.1.t));
        }
        pause(500);
    }
    let Away { desks, .. } = away;
    desks.restore()
}

/// Two screens, each with its own Spaces, as a program would hold them. The windows of the Spaces that no screen shows
/// wait outside.
struct Rooms {
    board: Board<Win>,
    /// Waiting windows and dialogs, with the place they have on screen.
    away: Vec<(Win, Rect)>,
    /// Last known places. A window asked to come back may not have read it yet: seen outside, it is not at its place.
    homes: HashMap<Win, Rect>,
    journal: Journal,
}

impl Rooms {
    fn new(screens: &[Rect]) -> Self {
        let mut board = Board::default();
        let seen = |(i, _): (usize, &Rect)| Seen { key: format!("s{i}"), name: format!("{i}"), primary: i == 0 };
        board.sync(&screens.iter().enumerate().map(seen).collect::<Vec<_>>());
        for i in 0..screens.len() {
            board.create(&format!("s{i}"), "");
        }
        Self { board, away: Vec::new(), homes: HashMap::new(), journal: Journal::default() }
    }
    fn space(&self, screen: usize, i: usize) -> SpaceId {
        self.board.display(&format!("s{screen}")).map_or(0, |d| d.spaces[i].id)
    }
    /// The window, and the dialogs that it owns.
    fn family(w: Win) -> Vec<Win> {
        let mut all = vec![w];
        let mut next = Win::from_hwnd(win::shell().hwnd());
        // SAFETY: calls without pointer; an unknown window ends the walk.
        unsafe {
            next.0 = GetTopWindow(std::ptr::null_mut()) as isize;
            while next.0 != 0 {
                if next != w && next.visible() && next.owner() == Some(w) {
                    all.push(next);
                }
                next.0 = GetWindow(next.hwnd(), GW_HWNDNEXT) as isize;
            }
        }
        all
    }
    /// Applies what the board says. The windows that come first, so that nothing shows between them.
    fn apply(&mut self) -> Check {
        let screens = Monitor::all();
        let members: Vec<Win> = self.board.members().iter().map(|m| m.0).filter(|w| w.exists()).collect();
        let (come, go): (Vec<Win>, Vec<Win>) = members.into_iter().partition(|&w| self.board.shows(w));
        let mut leaving = Vec::new();
        for w in go.into_iter().filter(|w| !w.minimized() && self.away.iter().all(|a| a.0 != *w)) {
            for w in Self::family(w) {
                let now = w.rect().unwrap_or_default();
                let home = if Monitor::shows(now) { now } else { self.homes.get(&w).copied().unwrap_or(now) };
                self.homes.insert(w, home);
                leaving.push((w, home));
            }
        }
        // Written before anything moves.
        self.journal.entries.extend(leaving.iter().filter_map(|l| Some(Entry { rect: l.1, ..l.0.snapshot()? })));
        self.journal.save(&journal_path()).map_err(|e| e.to_string())?;
        let back = |a: &(Win, Rect)| come.contains(&a.0) || a.0.owner().is_some_and(|o| come.contains(&o));
        let (back, stay): (Vec<_>, Vec<_>) = self.away.drain(..).filter(|a| a.0.exists()).partition(back);
        for (w, r) in &back {
            w.move_to((r.l, r.t));
        }
        for (w, r) in &leaving {
            let near = Monitor::at_rect(*r).full;
            w.move_to(parking_spot(*r, near, &screens));
        }
        self.away = stay;
        self.away.extend(leaving);
        self.journal.entries.retain(|e| self.away.iter().any(|a| a.0 == e.win));
        self.journal.save(&journal_path()).map_err(|e| e.to_string())
    }
    /// Shows a Space, and gives the keyboard to what was used there, only if the window in use has just left.
    fn show(&mut self, space: SpaceId) -> Check {
        self.board.use_now(win::foreground());
        self.board.show(space);
        self.apply()?;
        if self.away.iter().any(|a| a.0 == win::foreground()) {
            win::claim_front();
            let here = |w: &Win| self.board.space_of(*w) == Some(space) && w.exists() && !w.minimized();
            let next = self.board.last_used(space).filter(here).or(self.board.members_of(space).find(here));
            next.unwrap_or_else(win::shell).activate();
        }
        Ok(())
    }
}

/// Two screens change their Spaces apart from each other.
pub fn rooms() -> Check {
    let screens = Monitor::all();
    if screens.len() < 2 {
        return skipped("a second screen is needed");
    }
    let mut r = Rooms::new(&screens);
    let mut wins: Vec<TestWindow> = Vec::new();
    // Two windows for each Space of each screen, one behind the other from one Space to the next.
    for i in 0..8 {
        let s = screens[i / 4];
        let at = (s.l + 60 + (i as i32 % 2) * 420, s.t + 120, 400, 360);
        wins.push(TestWindow::new(&format!("Room {i}"), at, &[]));
        tell(&wins[i], COLOR, colour(i));
        r.board.assign(wins[i].win, r.space(i / 4, i % 4 / 2));
    }
    pause(300);
    let home: Vec<Rect> = wins.iter().map(|w| w.win.rect().unwrap_or_default()).collect();
    let sees = |i: usize| shows((wins[i].win, home[i]), colour(i));
    let on = |list: &[usize]| until(|| (0..8).all(|i| sees(i) == list.contains(&i)));
    r.apply()?;
    ensure!(on(&[0, 1, 4, 5]), "each screen does not show its first Space");
    win::claim_front();
    wins[4].win.activate();
    ensure!(until(|| win::foreground() == wins[4].win), "no keyboard");

    // The first screen changes, the other one keeps its windows and the keyboard.
    r.show(r.space(0, 1))?;
    ensure!(on(&[2, 3, 4, 5]), "the first screen did not change alone");
    ensure!(win::foreground() == wins[4].win, "the other screen lost the keyboard");
    r.show(r.space(1, 1))?;
    ensure!(on(&[2, 3, 6, 7]), "the second screen did not change alone");
    ensure!(until(|| [6, 7].iter().any(|&i| win::foreground() == wins[i].win)), "nothing has the keyboard");
    r.show(r.space(1, 0))?;
    ensure!(until(|| win::foreground() == wins[4].win), "the last used window does not get the keyboard back");
    r.show(r.space(0, 0))?;
    ensure!(on(&[0, 1, 4, 5]), "not back");
    println!("    apart from each other, keyboard kept and given back");

    // How long until the screen shows it.
    let mut took = Vec::new();
    for n in 1..=30 {
        let t = Instant::now();
        r.show(r.space(0, n % 2))?;
        let (first, second) = if n % 2 == 1 { ([2, 3], [0, 1]) } else { ([0, 1], [2, 3]) };
        while !(first.iter().all(|&i| sees(i)) && !second.iter().any(|&i| sees(i))) {
            ensure!(t.elapsed().as_millis() < 1500, "a switch never ended");
        }
        took.push(t.elapsed().as_secs_f64() * 1000.0);
        pause(40);
    }
    println!("    30 switches: {}", middle_of(&mut took));
    ensure!((0..8).filter(|i| sees(*i)).all(|i| wins[i].win.rect() == Some(home[i])), "a window drifted");

    // To the other screen, in a Space that it does not show, then there and back.
    let to = home[6].offset(0, 380);
    r.board.assign(wins[1].win, r.space(1, 1));
    wins[1].win.place(to, ZOrder::Keep);
    pause(300);
    r.apply()?;
    ensure!(
        until(|| !Monitor::shows(wins[1].win.rect().unwrap_or_default())),
        "sent to a hidden Space, still on screen"
    );
    r.show(r.space(1, 1))?;
    pause(300);
    let there = wins[1].win.rect();
    for i in [0, 1, 0, 1, 0, 1] {
        r.show(r.space(1, i))?;
        pause(150);
    }
    ensure!(wins[1].win.rect() == there, "the size changed: {there:?} then {:?}", wins[1].win.rect());
    println!("    moved to a hidden Space of the other screen, same size after 3 round trips");
    r.show(r.space(1, 0))?;

    // Minimized: it stays so.
    wins[0].win.minimize();
    ensure!(until(|| wins[0].win.minimized()), "not minimized");
    r.show(r.space(0, 1))?;
    r.show(r.space(0, 0))?;
    ensure!(wins[0].win.minimized(), "a minimized window was opened");
    wins[0].win.unminimize();
    ensure!(until(|| wins[0].win.rect() == Some(home[0])), "minimized, then elsewhere");
    println!("    minimized window left as it was");

    // A dialog leaves with its window, and comes back.
    // SAFETY: message understood by our own test window.
    unsafe { PostMessageW(wins[0].win.hwnd(), WM_CHAR, usize::from(b'!'), 0) };
    let title = win::wide("Dialog");
    let dialog = || {
        // SAFETY: zero-terminated name.
        let d = Win::from_hwnd(unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) });
        (d.exists() && d.owner() == Some(wins[0].win)).then_some(d)
    };
    ensure!(until(|| dialog().is_some_and(Win::visible)), "no dialog");
    let d = dialog().ok_or("no dialog")?;
    let at = d.rect();
    r.show(r.space(0, 1))?;
    ensure!(until(|| !Monitor::shows(d.rect().unwrap_or_default())), "the dialog stayed without its window");
    r.show(r.space(0, 0))?;
    ensure!(until(|| d.rect() == at), "the dialog did not come back");
    d.request_close();
    ensure!(until(|| !d.exists()), "the dialog does not close");
    println!("    a dialog leaves and comes back with its window");

    // Busy at the time of the switch: it follows once it answers.
    tell(&wins[0], FREEZE, 1500);
    pause(100);
    r.show(r.space(0, 1))?;
    pause(300);
    println!("    busy application still on screen: {}", wins[0].win.rect() == Some(home[0]));
    ensure!(until(|| wins[0].win.rect() != Some(home[0])), "it never left");
    r.show(r.space(0, 0))?;
    ensure!(until(|| wins[0].win.rect() == Some(home[0])), "it did not come back");

    // Several switches before the applications have read the first one.
    for n in 0..9 {
        r.show(r.space(0, n % 2))?;
    }
    ensure!(until(|| [0, 1].iter().all(|&i| i == 1 || wins[i].win.rect() == Some(home[i]))), "lost in a burst");
    println!("    9 switches in a burst, every window at its place");

    // Closed while away: nothing else changes.
    wins[2].child.kill().map_err(|e| e.to_string())?;
    pause(200);
    r.show(r.space(0, 1))?;
    ensure!(until(|| wins[3].win.rect() == Some(home[3])), "the other window of its Space did not come");

    // Everything is killed: only the journal is left.
    let lost: Vec<(Win, Rect)> = r.away.clone();
    drop(r);
    let out = || lost.iter().all(|w| !Monitor::shows(w.0.rect().unwrap_or_default()));
    ensure!(lost.len() == 4 && until(out), "{} windows away", lost.len());
    let ok = Command::new(exe("tabspace.exe")).arg("restore").status().is_ok_and(|s| s.success());
    ensure!(ok, "the recovery command failed");
    ensure!(until(|| lost.iter().all(|w| w.0.rect() == Some(w.1))), "a window was not returned");
    println!("    {} hidden windows found again by `tabspace.exe restore` alone", lost.len());
    Ok(())
}
