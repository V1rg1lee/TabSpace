//! Test bench: drives real test windows with real clicks and checks the result.
//!
//! `bench <scenario>…`. Stops if someone moves the mouse.

use std::io::{BufRead, BufReader};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, fs, mem};
use tabspace::model::bar::{BarLayout, Contents, Side, Stance};
use tabspace::model::geom::{Rect, scale};
use tabspace::model::look::{HIDINGS, SIDES, SIZES, named};
use tabspace::model::tabs::Piece;
use tabspace::platform::window::{self as win, Monitor, Win, ZOrder};
use tabspace::recovery::isolation;
use tabspace::recovery::journal::{Entry, Journal, Show, journal_path, state_dir};
use tabspace::spaces::Spaces;
use windows_sys::Win32::Foundation::{HANDLE, POINT};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    LASTINPUTINFO, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT, SendInput, VK_CONTROL, VK_DOWN,
    VK_LEFT, VK_LWIN, VK_MENU, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, FindWindowW, GA_ROOT, GW_HWNDNEXT, GetAncestor, GetMessageW, GetSystemMetrics, GetTopWindow,
    GetWindow, HWND_NOTOPMOST, HWND_TOPMOST, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT,
    PostMessageW, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_MAXIMIZE,
    SW_MINIMIZE, SW_RESTORE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetCursorPos, SetWindowPos, SetWindowsHookExW,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_CHAR, WindowFromPoint,
};

type Check = Result<(), String>;

/// Starts the answer of a scenario that this computer cannot run: counted apart, neither passed nor failed.
const SKIPPED: &str = "skipped: ";

/// For what the computer lacks, and nothing else: asked first, before anything is checked.
fn skipped<T>(why: &str) -> Result<T, String> {
    Err(format!("{SKIPPED}{why}"))
}

/// A screen that is not `first`. The scenario is skipped if there is none.
fn another_screen(first: &Monitor) -> Result<Monitor, String> {
    let all = Monitor::all().into_iter().map(Monitor::at_rect);
    all.into_iter().find(|m| m.full != first.full).map_or_else(|| skipped("a second screen is needed"), Ok)
}
type Scenario = (&'static str, fn() -> Check);

macro_rules! ensure {
    ($cond:expr, $($why:tt)+) => { if !$cond { return Err(format!($($why)+)); } };
}

mod additions;
mod commanding;
mod compare;
mod demo;
mod dragging;
mod experience;
mod filing;
mod film;
mod hiding;
mod language;
mod mission;
mod movement;
mod pointing;
mod reliability;
mod screens;
mod shortcuts;
mod spaces;
mod splitting;
mod stacking;
mod switching;
mod tabs;
mod taskbars;
mod thumbnails;
mod workspaces;

/// Process of the product measured by `compare`, whose windows may be clicked too.
/// The Start menu may be open because of the test.
pub static PANEL: AtomicBool = AtomicBool::new(false);
static PRODUCT: AtomicU32 = AtomicU32::new(u32::MAX);

/// Input coming from the user, not from the bench.
static HUMAN: AtomicU32 = AtomicU32::new(0);

/// Counts the input of the user during the tests: a disturbed test proves nothing.
fn watch_user() {
    /// # Safety
    /// Called by Windows only, with the parameters of this hook.
    unsafe extern "system" fn mouse(code: i32, w: usize, l: isize) -> isize {
        // SAFETY: for WH_MOUSE_LL, `l` points to an MSLLHOOKSTRUCT during the call.
        unsafe {
            if code >= 0 && (*(l as *const MSLLHOOKSTRUCT)).flags & LLMHF_INJECTED == 0 {
                HUMAN.fetch_add(1, Ordering::Relaxed);
            }
            CallNextHookEx(std::ptr::null_mut(), code, w, l)
        }
    }
    /// # Safety
    /// Called by Windows only, with the parameters of this hook.
    unsafe extern "system" fn keyboard(code: i32, w: usize, l: isize) -> isize {
        // SAFETY: for WH_KEYBOARD_LL, `l` points to a KBDLLHOOKSTRUCT during the call. Only the
        // counter changes: keys are neither read nor kept.
        unsafe {
            if code >= 0 && (*(l as *const KBDLLHOOKSTRUCT)).flags & LLKHF_INJECTED == 0 {
                HUMAN.fetch_add(1, Ordering::Relaxed);
            }
            CallNextHookEx(std::ptr::null_mut(), code, w, l)
        }
    }
    spawn(|| {
        // SAFETY: hooks of this thread, served by its message loop and removed with the process.
        unsafe {
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), std::ptr::null_mut(), 0);
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), std::ptr::null_mut(), 0);
            let mut m = MSG::default();
            while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {}
        }
    });
}

/// Waits for an unused computer: 6 s without input, within 40 s. `BENCH_CALM` and `BENCH_PATIENCE` change
/// these two durations, in seconds.
fn wait_idle() {
    let of = |name: &str, default: u32| env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default);
    let (calm, patience) = (of("BENCH_CALM", 6), of("BENCH_PATIENCE", 40));
    let t = Instant::now();
    while idle_ms() < calm * 1000 {
        if t.elapsed().as_secs() > u64::from(patience) {
            println!("NOT STARTED: the computer is in use");
            std::process::exit(3);
        }
        pause(300);
    }
}

fn exe(name: &str) -> PathBuf {
    env::current_exe().expect("path of the bench").with_file_name(name)
}

fn pause(ms: u64) {
    sleep(Duration::from_millis(ms));
}

/// Waits for a condition to become true, 2.5 s at most.
fn until(mut f: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(2500) {
        if f() {
            return true;
        }
        pause(10);
    }
    f()
}

fn send(inputs: &[INPUT]) {
    // SAFETY: valid array, element size given.
    unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), mem::size_of::<INPUT>() as i32) };
}

fn button(flags: u32) {
    send(&[INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } },
    }]);
}

fn keys(codes: &[u16]) {
    if !codes.contains(&VK_LWIN) {
        only_ours(win::foreground(), "a key");
    }
    let key = |vk: u16, up: u32| {
        let ext = if [VK_RIGHT, VK_LEFT, VK_DOWN, VK_UP, VK_LWIN].contains(&vk) { KEYEVENTF_EXTENDEDKEY } else { 0 };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: ext | up, ..Default::default() } },
        }
    };
    let down = codes.iter().map(|&k| key(k, 0));
    let up = codes.iter().rev().map(|&k| key(k, KEYEVENTF_KEYUP));
    send(&down.chain(up).collect::<Vec<_>>());
}

/// Presses or releases a single key.
fn key_part(vk: u16, down: bool) {
    let ext = if [VK_RIGHT, VK_LEFT, VK_DOWN, VK_UP, VK_LWIN].contains(&vk) { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let up = if down { 0 } else { KEYEVENTF_KEYUP };
    send(&[INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: ext | up, ..Default::default() } },
    }]);
}

/// Refuses to act anywhere but on the windows of the bench: yours receive no click and no key.
fn only_ours(w: Win, what: &str) {
    let (class, pid) = (w.class(), w.owner_ids().0);
    // The TabSpace of daily use has the same classes as the one of the bench: only the process differs.
    let test = class.starts_with("TabSpaceTest") || class.starts_with("TabSpaceBench");
    let product = class.starts_with("TabSpace") && pid == reliability::control().owner_ids().0;
    // Opened by `tests/real-apps.ps1` and checked at the start: they belong to the bench too.
    let guest = env::var(isolation::GUESTS).is_ok_and(|g| g.split([' ', ',']).any(|n| n.parse() == Ok(w.0)));
    if !test && !product && !guest && pid != PRODUCT.load(Ordering::Relaxed) {
        let human = HUMAN.load(Ordering::Relaxed);
        println!(
            "STOP: {what} at {:?} would have reached a \"{class}\" window ({}) foreign to the bench, after {human} \
             input(s) of the user",
            win::cursor(),
            w.0
        );
        println!("      {}; windows from the top: {}", front(), stack().join(", "));
        button(MOUSEEVENTF_LEFTUP);
        if PANEL.swap(false, Ordering::Relaxed) {
            // Left open, it would stop the next scenarios too.
            reliability::close_panel();
        }
        order("quit");
        spaces::remove_leftovers();
        std::process::exit(4);
    }
}

/// Classes and places of the first visible windows, from the top.
fn stack() -> Vec<String> {
    let mut w = Win(0);
    let mut out = Vec::new();
    while out.len() < 9 && {
        // SAFETY: calls without pointer; a null window gives the topmost one.
        w = Win::from_hwnd(unsafe {
            if w.0 == 0 { GetTopWindow(std::ptr::null_mut()) } else { GetWindow(w.hwnd(), GW_HWNDNEXT) }
        });
        w.0 != 0
    } {
        // Windows always on top cannot explain who is over whom below them.
        if w.visible() && !w.cloaked() && !w.topmost() {
            let r = w.rect().unwrap_or_default();
            out.push(format!("{} {},{},{},{}", w.class(), r.l, r.t, r.r, r.b));
        }
    }
    out
}

fn press(x: i32, y: i32) {
    // SAFETY: call without pointer.
    let under = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
    only_ours(Win::from_hwnd(under), "a click");
    button(MOUSEEVENTF_LEFTDOWN);
}

fn move_to(x: i32, y: i32) {
    // SAFETY: call without pointer.
    unsafe { SetCursorPos(x, y) };
    // A real move message, even if the position did not change.
    button(0x0001);
}

fn click(x: i32, y: i32) {
    move_to(x, y);
    pause(15);
    press(x, y);
    button(MOUSEEVENTF_LEFTUP);
}

fn drag(from: (i32, i32), to: (i32, i32), steps: i32) {
    move_to(from.0, from.1);
    pause(20);
    press(from.0, from.1);
    pause(40);
    for i in 1..=steps {
        move_to(from.0 + (to.0 - from.0) * i / steps, from.1 + (to.1 - from.1) * i / steps);
        pause(8);
    }
    pause(60);
    button(MOUSEEVENTF_LEFTUP);
}

fn idle_ms() -> u32 {
    let mut i = LASTINPUTINFO { cbSize: mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY: complete structure.
    unsafe {
        GetLastInputInfo(&mut i);
        GetTickCount().wrapping_sub(i.dwTime)
    }
}

/// Test window, closed with its value.
struct TestWindow {
    child: Child,
    win: Win,
    start: Rect,
    said: Receiver<String>,
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Ties a test program to the bench: Windows ends it with the bench, however that happens. TabSpace itself stays out,
/// since its guardian must outlive it.
fn close_with_bench(child: &Child) {
    static JOB: OnceLock<isize> = OnceLock::new();
    let job = *JOB.get_or_init(|| {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = mem::size_of_val(&limits) as u32;
        // SAFETY: complete structure of the size given. The handle stays open until the bench ends, on purpose.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size);
            job as isize
        }
    });
    // SAFETY: both handles are valid during the call.
    let tied = unsafe { AssignProcessToJobObject(job as HANDLE, child.as_raw_handle()) } != 0;
    assert!(tied, "test program not tied to the bench: it could be left behind");
}

impl TestWindow {
    fn new(title: &str, r: (i32, i32, i32, i32), flags: &[&str]) -> Self {
        Self::with(&exe("test-window.exe"), title, r, flags)
    }
    fn with(path: &std::path::Path, title: &str, r: (i32, i32, i32, i32), flags: &[&str]) -> Self {
        let pos = [r.0, r.1, r.2, r.3].map(|v| v.to_string());
        let mut child = Command::new(path)
            .arg(title)
            .args(pos)
            .args(flags)
            .stdout(Stdio::piped())
            .creation_flags(0x0800_0000)
            .spawn()
            .expect("test-window.exe next to bench.exe");
        close_with_bench(&child);
        let mut out = BufReader::new(child.stdout.take().expect("redirected output"));
        let mut line = String::new();
        out.read_line(&mut line).expect("window number");
        let win = Win(line.trim().parse().expect("integer identifier"));
        until(|| win.visible());
        raise(win);
        pause(60);
        Self { child, win, start: win.rect().unwrap_or_default(), said: listen(out) }
    }
    fn heard(&self) -> Vec<String> {
        self.said.try_iter().collect()
    }
}

/// Puts a window of the bench in front of the others. Started while someone uses another application, it
/// would open behind, and clicks would be refused.
fn raise(w: Win) {
    for z in [HWND_TOPMOST, HWND_NOTOPMOST] {
        // SAFETY: window of our own test program; neither place nor size changes.
        unsafe { SetWindowPos(w.hwnd(), z, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    }
}

fn listen(out: BufReader<ChildStdout>) -> Receiver<String> {
    let (tx, rx) = channel();
    spawn(move || out.lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
    rx
}

/// Running TabSpace, quit cleanly with its value.
struct Instance(Child);

impl Drop for Instance {
    fn drop(&mut self) {
        // Already dead: the order would go to the next instance.
        if matches!(self.0.try_wait(), Ok(Some(_))) {
            return;
        }
        order("quit");
        if !until(|| matches!(self.0.try_wait(), Ok(Some(_)))) {
            let _ = self.0.kill();
        }
    }
}

impl Instance {
    /// Fresh start: no remembered group and no setting from a previous test.
    fn start() -> Self {
        // Two of them are names of version 0.1.0, which would be adopted.
        for f in ["groups.txt", "settings.txt", "groupes.txt", "reglages.txt", "commands.txt"] {
            let _ = fs::remove_file(state_dir().join(f));
        }
        // The state of a test, as `isolate` checked: the workspaces of the previous one.
        let _ = fs::remove_file(state_dir().join("rules.txt"));
        let _ = fs::remove_dir_all(state_dir().join("profiles"));
        Self::again()
    }
    /// Without the remembered groups, but with the saved workspaces of the current test.
    fn start_with_workspaces() -> Self {
        let _ = fs::remove_file(state_dir().join("groups.txt"));
        Self::again()
    }
    /// Starts again with the state left by the current test.
    fn again() -> Self {
        let settings = state_dir().join("settings.txt");
        if !single_shadow() && !settings.exists() {
            fs::write(&settings, "one-shadow = no\n").expect("settings of the test instance");
        }
        let p = Self(Command::new(exe("tabspace.exe")).spawn().expect("tabspace.exe next to bench.exe"));
        until(|| order("dump nul"));
        p
    }
}

fn order(line: &str) -> bool {
    Command::new(exe("tabspace.exe")).args(line.split(' ')).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

#[derive(Debug, Default, Clone)]
struct GroupView {
    id: u32,
    bar: Option<Win>,
    shown: bool,
    max: bool,
    min: bool,
    space: u128,
    moving: bool,
    frame: Rect,
    active: Option<Win>,
    tabs: Vec<(Win, Rect)>,
    /// First tab shown in the bar.
    first: usize,
    name: String,
    name_width: i32,
    /// Absent in dumps from the alpha.2 baseline, before group caption buttons.
    group_close: Option<bool>,
    rtl: bool,
    stance: Stance,
    /// A bar that hides is on screen.
    out: bool,
    pinned: usize,
    /// Always on top.
    top: bool,
    /// Tabs chosen together.
    chosen: Vec<Win>,
    /// Names given to the tabs, and their colors.
    marks: Vec<(String, String)>,
    stacks: Vec<stacking::StackView>,
    /// What the bar shows, if it has stacks.
    pieces: Vec<Piece>,
    split: Option<splitting::SplitView>,
}

fn rect(s: &str) -> Rect {
    let n: Vec<i32> = s.split(',').filter_map(|v| v.parse().ok()).collect();
    if let [l, t, r, b] = n[..] { Rect::new(l, t, r, b) } else { Rect::default() }
}

fn dump() -> String {
    let p = state_dir().join("dump.txt");
    let _ = fs::create_dir_all(state_dir());
    // An earlier dump must not be taken for the requested one.
    let _ = fs::remove_file(&p);
    order(&format!("dump {}", p.display()));
    until(|| p.exists());
    fs::read_to_string(p).unwrap_or_default()
}

fn groups() -> Vec<GroupView> {
    let mut out: Vec<GroupView> = Vec::new();
    for l in dump().lines() {
        let get = |k: &str| l.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or("").to_owned();
        if l.starts_with("group") {
            out.push(GroupView {
                id: l.split(' ').nth(1).and_then(|n| n.parse().ok()).unwrap_or(0),
                bar: get("bar=").parse().ok().map(Win),
                shown: get("shown=") == "true",
                max: get("max=") == "true",
                min: get("min=") == "true",
                space: u128::from_str_radix(&get("space="), 16).unwrap_or(0),
                moving: get("moving=") == "true",
                frame: rect(&get("frame=")),
                active: get("active=").parse().ok().map(Win),
                tabs: Vec::new(),
                first: get("first=").parse().unwrap_or(0),
                name: l.split_once(" name=").map_or("", |(_, n)| n).to_owned(),
                name_width: get("name_w=").parse().unwrap_or(0),
                rtl: get("rtl=") == "true",
                group_close: get("group_close=").parse().ok(),
                stance: Stance {
                    side: named(&SIDES, &get("side=")).unwrap_or_default(),
                    size: named(&SIZES, &get("size=")).unwrap_or_default(),
                    hiding: named(&HIDINGS, &get("hide=")).unwrap_or_default(),
                    column: get("column=").parse().unwrap_or(200),
                },
                out: get("out=") == "true",
                pinned: get("pinned=").parse().unwrap_or(0),
                top: get("top=") == "true",
                chosen: Vec::new(),
                marks: Vec::new(),
                stacks: Vec::new(),
                pieces: Vec::new(),
                split: None,
            });
        } else if let (Some(rest), Some(g)) = (l.strip_prefix("pieces "), out.last_mut()) {
            g.pieces = rest.split(',').filter_map(stacking::piece).collect();
        } else if let (Some(rest), Some(g)) = (l.strip_prefix("stack "), out.last_mut()) {
            g.stacks.push(stacking::StackView {
                id: rest.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0),
                folded: get("folded=") == "true",
                color: get("color="),
                width: get("width=").parse().unwrap_or(0),
                name: l.split_once(" name=").map_or("", |(_, n)| n).to_owned(),
                tabs: Vec::new(),
            });
        } else if let (true, Some(g)) = (l.starts_with("split "), out.last_mut()) {
            g.split = splitting::SplitView::read(l);
        } else if let (Some(rest), Some(g)) = (l.strip_prefix("tab "), out.last_mut()) {
            let mut w = rest.split(' ');
            if let (Some(h), Some(r)) = (w.next().and_then(|h| h.parse().ok()), w.next()) {
                g.tabs.push((Win(h), rect(r)));
                if get("chosen=") == "true" {
                    g.chosen.push(Win(h));
                }
                let name = l.split_once(" name=").map_or("", |(_, n)| n).to_owned();
                g.marks.push((name, get("color=")));
                let id = get("stack=").parse().unwrap_or(0);
                if let Some(s) = g.stacks.iter_mut().find(|s| s.id == id) {
                    s.tabs.push(Win(h));
                }
            }
        }
    }
    out
}

/// Use the widest free interval across the middle of the strip, in physical pixels.
fn grip_point(strip: Rect, layout: &BarLayout) -> Option<(i32, i32)> {
    let v = layout.vertical;
    let project = |r: Rect| if v { (r.t, r.b) } else { (r.l, r.r) };
    let (mut start, end) = project(strip);
    let mut occupied: Vec<_> = layout
        .tabs
        .iter()
        .chain(&layout.heads)
        .map(|t| t.1)
        .chain(layout.caption.iter().map(|c| c.1))
        .chain(layout.name)
        .chain(layout.more)
        .chain([layout.plus])
        .map(project)
        .collect();
    occupied.sort_unstable();
    let mut best = None;
    let mut widest = 0;
    for (lo, hi) in occupied.into_iter().chain([(end, end)]) {
        let width = lo.min(end) - start;
        if width > widest {
            widest = width;
            let mid = start + width / 2;
            best = Some(if v { (strip.l + strip.w() / 2, mid) } else { (mid, strip.t + strip.h() / 2) });
        }
        start = start.max(hi);
    }
    best.filter(|&(x, y)| strip.contains(x, y))
}

impl GroupView {
    fn dpi(&self) -> u32 {
        Monitor::at_rect(self.frame).dpi
    }
    /// Part of the bar that shows beside the windows, or the whole bar if it is out over them.
    fn strip(&self) -> Rect {
        if self.out {
            return self.bar.and_then(|b| b.rect()).unwrap_or_default();
        }
        self.stance.edge(self.dpi()).beside(self.frame, 0)
    }
    /// Places in the bar, on screen.
    fn layout(&self) -> BarLayout {
        let heads: Vec<i32> = self.stacks.iter().map(|s| s.width).collect();
        let contents = Contents {
            count: self.tabs.len(),
            pinned: self.pinned,
            active: self.tabs.iter().position(|t| Some(t.0) == self.active).unwrap_or(0),
            first: self.first,
            name: (self.name_width > 0).then_some(self.name_width),
            vertical: self.stance.side.vertical(),
            size: self.stance.shown(self.out),
            pieces: &self.pieces,
            heads: &heads,
        };
        use tabspace::model::text::Direction;
        let dir = if self.rtl { Direction::Rtl } else { Direction::Ltr };
        match self.group_close {
            Some(close) => contents.group_layout_for(self.strip(), self.dpi(), close, dir),
            None => contents.layout(self.strip(), self.dpi()),
        }
    }
    fn tab_point(&self, i: usize) -> Result<(i32, i32), String> {
        let r = self.reveal_tab(i)?;
        let inset = scale(50, self.dpi()).min(r.w() / 2);
        let x = if self.rtl { r.r - 1 - inset } else { r.l + inset };
        Ok((x, r.t + r.h() / 2))
    }

    fn close_point(&self, i: usize) -> Result<(i32, i32), String> {
        let r = self.reveal_tab(i)?;
        ensure!(i >= self.pinned && r.w() > scale(80, self.dpi()), "no close button on tab {i}");
        let offset = scale(16, self.dpi());
        Ok((if self.rtl { r.l + offset } else { r.r - offset }, r.t + r.h() / 2))
    }

    fn reveal_tab(&self, i: usize) -> Result<Rect, String> {
        let target = self.tabs.get(i).ok_or_else(|| format!("no tab {i} in group {}", self.id))?.0;
        let mut layout = self.layout();
        if layout.more.is_none() {
            return layout.tab(i).ok_or_else(|| format!("tab {i} absent without overflow: {layout:?}"));
        }
        // A previous call may already have scrolled this snapshot. Never click a different tab.
        let current = || groups().into_iter().find(|g| g.id == self.id && g.bar == self.bar);
        let mut view = current().ok_or("group disappeared before scrolling")?;
        for _ in 0..=self.tabs.len() {
            ensure!(view.tabs.get(i).map(|t| t.0) == Some(target), "tab {i} changed during scroll");
            layout = view.layout();
            if let Some(at) = layout.tab(i) {
                return Ok(at);
            }
            ensure!(!win::mouse_held(), "cannot reveal tab {i} during a drag: {layout:?}");
            let more = layout.more.ok_or_else(|| format!("tab {i} missing without overflow: {layout:?}"))?;
            let (x, y) = (more.l + more.w() / 2, more.t + more.h() / 2);
            move_to(x, y);
            // SAFETY: no pointer, only the recipient of the wheel event is queried.
            let under = Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) });
            ensure!(Some(under) == self.bar, "overflow button covered for group {}", self.id);
            only_ours(under, "a wheel event");
            let up = i < layout.fixed + layout.first;
            tabs::wheel(if up { 120 } else { -120 });
            let changed = until(|| {
                if let Some(next) = current()
                    && next.first != view.first
                {
                    view = next;
                    true
                } else {
                    false
                }
            });
            ensure!(changed, "wheel did not reveal tab {i} in group {}: {layout:?}", self.id);
        }
        Err(format!("tab {i} still hidden after scrolling group {}", self.id))
    }
    fn empty_point(&self) -> Result<(i32, i32), String> {
        let layout = self.layout();
        grip_point(self.strip(), &layout).ok_or_else(|| format!("no draggable space on group {}: {layout:?}", self.id))
    }
    fn aligned(&self) -> bool {
        let out = single_shadow() && !self.max;
        self.tabs
            .iter()
            .all(|t| if out && Some(t.0) != self.active { self.waits(t.1) } else { t.1.close_to(self.frame, 1) })
    }
    /// True if `w` is where a tab belongs: on a screen, or outside them if it is not shown and only one shadow is wanted.
    fn rests(&self, w: Win) -> bool {
        let out = single_shadow() && !self.max && self.active != Some(w);
        w.visible() && w.visible_rect().is_some_and(|r| if out { self.waits(r) } else { Monitor::shows(r) })
    }
    /// True for a tab that waits outside the screens, at the size of the group.
    fn waits(&self, r: Rect) -> bool {
        let same = (r.w() - self.frame.w()).abs() <= 1 && (r.h() - self.frame.h()).abs() <= 1;
        same && !Monitor::shows(r)
    }
}

/// True if a group has a single shadow, as it has unless asked otherwise: `BENCH_ONE_SHADOW=0` runs the scenarios without.
fn single_shadow() -> bool {
    env::var_os("BENCH_ONE_SHADOW").is_none_or(|v| v != "0")
}

/// The bar touches its side of the frame, over its whole length, and does not leave the screen on that side.
fn bar_ok(g: &GroupView) -> Check {
    let r = g.bar.and_then(|b| b.rect()).ok_or("no bar")?;
    let strip = g.strip();
    ensure!(g.shown && g.bar.is_some_and(|b| b.visible()), "bar hidden");
    // A few pixels more go under the windows.
    ensure!(r.covers(strip) && r.w() * r.h() < strip.w() * strip.h() * 3, "bar {r:?} for a frame {:?}", g.frame);
    // Along its length, the bar goes as far as the windows, which the user may leave partly off the screen.
    let work = Monitor::at_rect(g.frame).work;
    let inside = match g.stance.side {
        Side::Top => r.t >= work.t,
        Side::Bottom => r.b <= work.b,
        Side::Left => r.l >= work.l,
        Side::Right => r.r <= work.r,
    };
    ensure!(inside, "bar off the screen: {r:?}");
    let lead = g.active.ok_or("no active tab")?;
    let seen = || g.tabs.iter().all(|t| t.0 == lead || t.0.minimized() || in_front(lead, t.0));
    ensure!(
        until(seen),
        "another tab covers the active one: {g:?}, foreground {:?}, covering tabs {:?}, latest group {:?}",
        win::foreground(),
        g.tabs.iter().filter(|t| t.0 != lead && !t.0.minimized() && !in_front(lead, t.0)).collect::<Vec<_>>(),
        groups().iter().find(|now| now.id == g.id)
    );
    Ok(())
}

fn one() -> Result<GroupView, String> {
    groups().into_iter().next().ok_or_else(|| "no group".into())
}

/// Waits for the group to be stable and aligned.
fn steady() -> Result<GroupView, String> {
    pause(280);
    until(|| one().is_ok_and(|g| g.aligned()));
    let g = one()?;
    ensure!(g.aligned(), "windows not aligned: {g:?}");
    bar_ok(&g)?;
    Ok(g)
}

struct Set {
    a: TestWindow,
    b: TestWindow,
    c: TestWindow,
    // Quit after the test windows would be too late to return their places: see `trio`.
    app: Instance,
}

fn trio() -> Result<Set, String> {
    trio_in((150, 220, 800, 520))
}

/// The same with this frame.
fn trio_in(frame: (i32, i32, i32, i32)) -> Result<Set, String> {
    let a = TestWindow::new("Alpha", frame, &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &["own-title"]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let app = Instance::start();
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    steady()?;
    // Windows often refuses the foreground to a group created by command. A click on every tab restores
    // the real situation, where the user has just clicked in the picker.
    for (i, w) in [(2, c.win), (1, b.win), (0, a.win)] {
        let (x, y) = one()?.tab_point(i)?;
        click(x, y);
        ensure!(until(|| win::foreground() == w), "tab {i} not activated at the start ({})", front());
    }
    steady()?;
    Ok(Set { a, b, c, app })
}

fn group_and_click() -> Check {
    let s = trio()?;
    for i in [1, 2, 0, 2, 1] {
        let g = one()?;
        let (x, y) = g.tab_point(i)?;
        click(x, y);
        let want = g.tabs[i].0;
        ensure!(until(|| win::foreground() == want), "click on tab {i}: wrong active window");
        let g = steady()?;
        ensure!(g.active == Some(want), "tab {i} is not marked active");
    }
    // The user types and clicks in the application, not in the bar.
    s.b.heard();
    let f = one()?.frame;
    click((f.l + f.r) / 2, (f.t + f.b) / 2);
    keys(&[b'A'.into()]);
    keys(&[b'Z'.into()]);
    pause(150);
    let heard = s.b.heard();
    ensure!(heard.iter().filter(|l| l.starts_with("key")).count() == 2, "keys received: {heard:?}");
    ensure!(heard.iter().any(|l| l.starts_with("click")), "click not received: {heard:?}");
    ensure!(s.a.heard().is_empty() && s.c.heard().is_empty(), "another window received the input");
    Ok(())
}

fn move_and_resize() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    // Title bar of the active application.
    drag((f.l + 300, f.t + 14), (f.l + 420, f.t + 74), 20);
    let g = steady()?;
    ensure!((g.frame.l, g.frame.t) == (f.l + 120, f.t + 60), "move: {f:?} to {:?}", g.frame);
    // Empty part of the bar.
    let e = g.empty_point()?;
    drag(e, (e.0 - 100, e.1 - 40), 20);
    let g2 = steady()?;
    ensure!(g2.frame == g.frame.offset(-100, -40), "by the bar: {:?} to {:?}", g.frame, g2.frame);
    // Bottom right corner.
    let c = movement::resizing::corner(s.a.win, g2.frame).ok_or("no bottom-right resize handle")?;
    drag(c, (c.0 + 130, c.1 + 90), 20);
    let g3 = steady()?;
    ensure!((g3.frame.w() - g2.frame.w() - 130).abs() <= 2, "width {} then {}", g2.frame.w(), g3.frame.w());
    ensure!((g3.frame.h() - g2.frame.h() - 90).abs() <= 2, "height {} then {}", g2.frame.h(), g3.frame.h());
    drop(s);
    Ok(())
}

fn background_resize() -> Check {
    let s = trio()?;
    let before = one()?.frame;
    let c = movement::resizing::corner(s.a.win, before).ok_or("no bottom-right resize handle")?;
    drag(c, (c.0 - 120, c.1 - 90), 20);
    let smaller = steady()?.frame;
    ensure!(
        smaller.w() < before.w() && smaller.h() < before.h(),
        "resize did not shrink both axes: {before:?} to {smaller:?}"
    );
    pause(900);
    // Simulate an inactive application restoring its stale bounds after verification.
    s.b.win.place(before, ZOrder::Below(s.a.win));
    let after = steady()?;
    ensure!(after.frame.close_to(smaller, 1), "inactive tab enlarged the group: {after:?}");
    ensure!(win::foreground() == s.a.win, "inactive tab took focus");
    Ok(())
}

fn activation_geometry() -> Check {
    let s = trio()?;
    let initial = one()?.frame;
    let m = Monitor::at_rect(initial);
    let stretched = Rect::new(m.work.l, m.work.t + scale(36, m.dpi), m.work.r, m.work.b);
    // Let the last activation in trio finish. Resize without issuing a maximize command.
    pause(900);
    s.a.win.place(stretched, ZOrder::Keep);
    let g = steady()?;
    ensure!(!g.max && g.frame.close_to(stretched, 2), "manual resize lost: {g:?}");
    let (x, y) = g.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "could not activate Beta");
    // Simulate an application applying an old placement after the first verification.
    pause(220);
    s.b.win.place(initial, ZOrder::Keep);
    pause(900);
    let after = steady()?;
    ensure!(!after.max && after.frame.close_to(stretched, 2), "stale placement adopted: {after:?}");
    ensure!(win::foreground() == s.b.win, "lost foreground after placement");
    Ok(())
}

fn group_caption() -> Check {
    use tabspace::model::bar::Caption;
    let s = trio()?;
    let before = steady()?;
    let (x, y) = before.tab_point(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.b.win), "could not select Beta");
    for (button, maximized) in [(Caption::Maximize, true), (Caption::Maximize, false), (Caption::Minimize, false)] {
        let g = steady()?;
        let (_, r) = g
            .layout()
            .caption
            .into_iter()
            .find(|(k, _)| *k == button)
            .ok_or_else(|| format!("missing {button:?}: {g:?}"))?;
        click(r.l + r.w() / 2, r.t + r.h() / 2);
        if button == Caption::Minimize {
            ensure!(
                until(|| [s.a.win, s.b.win, s.c.win].iter().all(|w| w.minimized())),
                "caption did not minimize all tabs"
            );
        } else {
            ensure!(until(|| one().is_ok_and(|g| g.max == maximized)), "caption did not toggle maximize");
            let g = steady()?;
            ensure!(g.active == Some(s.b.win) && win::foreground() == s.b.win, "caption changed the active tab: {g:?}");
            ensure!(maximized || g.frame.close_to(before.frame, 1), "wrong restored bounds: {g:?}");
        }
    }
    Ok(())
}

fn maximize_restore() -> Check {
    let s = trio()?;
    let before = one()?.frame;
    s.a.win.show_async(SW_MAXIMIZE);
    pause(500);
    let g = steady()?;
    let m = Monitor::at_rect(g.frame);
    ensure!(
        g.max && g.frame == Rect::new(m.work.l, m.work.t + scale(36, m.dpi), m.work.r, m.work.b),
        "maximized: {g:?}"
    );
    let (x, y) = g.tab_point(2)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.c.win), "tab change once maximized");
    ensure!(steady()?.max, "the maximized state is lost when changing tab");
    order(&format!("select {}", s.a.win.0));
    pause(200);
    s.a.win.show_async(SW_RESTORE);
    pause(500);
    let g = steady()?;
    ensure!(!g.max && g.frame.close_to(before, 1), "restored at {:?} instead of {before:?}", g.frame);
    Ok(())
}

/// Program and class in the foreground, to tell a defect from an action of the user.
fn front() -> String {
    let w = win::foreground();
    let p = win::process_path(w.owner_ids().0).unwrap_or_default();
    format!("in front: {} {} {}", w.0, p.rsplit('\\').next().unwrap_or("?"), w.class())
}

fn minimize_restore() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    s.a.win.show_async(SW_MINIMIZE);
    ensure!(until(|| [&s.a, &s.b, &s.c].iter().all(|g| g.win.minimized())), "the whole group should minimize");
    ensure!(!one()?.shown && one()?.min, "the bar should disappear");
    // Back through the taskbar, from a window of another program, by each of the tabs.
    let out = TestWindow::new("Stranger", (1000, 200, 420, 300), &[]);
    for g in [&s.b, &s.a, &s.c] {
        click(1200, 350);
        ensure!(until(|| win::foreground() == out.win), "foreign window not activated");
        // Alt releases the foreground lock, which the taskbar does not have to face.
        keys(&[VK_MENU]);
        keys(&[VK_MENU]);
        g.win.show_async(SW_RESTORE);
        g.win.activate();
        let v = steady()?;
        ensure!(v.active == Some(g.win) && win::foreground() == g.win, "return ({}): {v:?}", front());
        ensure!(v.frame.close_to(f, 1) && v.tabs.iter().all(|t| !t.0.minimized()), "incomplete return: {v:?}");
        ensure!(v.bar.is_some_and(|b| directly_below(b, g.win)), "the bar is not behind the restored tab");
        g.win.show_async(SW_MINIMIZE);
        ensure!(until(|| [&s.a, &s.b, &s.c].iter().all(|g| g.win.minimized())), "next minimization");
    }
    Ok(())
}

/// Minimize, then bring a tab back at the very moment TabSpace checks that everything is minimized.
fn quick_return() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    let all = [&s.a, &s.b, &s.c];
    let _out = TestWindow::new("Stranger", (1000, 200, 420, 300), &[]);
    let (mut wrong, mut blinks) = (Vec::new(), 0);
    for i in 0..24 {
        let g = all[i % 3];
        let wait = 120 + 5 * i as u64;
        all[(i + 1) % 3].win.show_async(SW_MINIMIZE);
        ensure!(until(|| all.iter().all(|g| g.win.minimized())), "round {i}: the whole group should minimize");
        pause(wait);
        // Alt releases the foreground lock, which the taskbar does not have to face.
        keys(&[VK_MENU]);
        keys(&[VK_MENU]);
        g.win.show_async(SW_RESTORE);
        g.win.activate();
        // Once back, the window must stay: TabSpace must not take it for one that resists.
        ensure!(until(|| !g.win.minimized()), "round {i}: the window did not come back");
        let since = Instant::now();
        while since.elapsed() < Duration::from_millis(400) {
            if g.win.minimized() {
                blinks += 1;
                break;
            }
            pause(2);
        }
        pause(100);
        let back = |v: GroupView| v.aligned() && v.frame.close_to(f, 1) && v.active == Some(g.win) && v.shown;
        if !until(|| one().is_ok_and(back)) {
            wrong.push(format!("after {wait} ms: {:?}", one()));
            g.win.show_async(SW_RESTORE);
            pause(1500);
        }
    }
    ensure!(wrong.is_empty(), "{} return(s) out of 24 failed: {}", wrong.len(), wrong.join("; "));
    ensure!(blinks == 0, "{blinks} window(s) out of 24 minimized again after coming back");
    Ok(())
}

fn detach_and_rejoin() -> Check {
    let s = trio()?;
    let g = one()?;
    let p = g.tab_point(1)?;
    drag(p, (p.0 + 60, p.1 + 260), 30);
    pause(200);
    let g = steady()?;
    ensure!(g.tabs.len() == 2, "Beta should leave the group");
    let at = s.b.win.visible_rect().unwrap_or_default();
    ensure!(at.contains(p.0 + 60, p.1 + 262), "Beta did not follow the pointer: {at:?}");
    // Any window dropped on the bar joins the group.
    order(&format!("select {}", s.a.win.0));
    let e = g.empty_point()?;
    let c = TestWindow::new("Delta", (1000, 560, 500, 300), &[]);
    drag((c.win.visible_rect().unwrap_or_default().l + 200, 574), e, 30);
    pause(250);
    let g = steady()?;
    ensure!(g.tabs.len() == 3 && g.active == Some(c.win), "Delta should join the group: {g:?}");
    // Reorder inside the bar.
    let (from, to) = (g.tab_point(2)?, g.tab_point(0)?);
    drag(from, (to.0 - 20, to.1), 20);
    let g = steady()?;
    ensure!(g.tabs[0].0 == c.win && g.active == Some(c.win), "reordering: {g:?}");
    Ok(())
}

fn exit_restores() -> Check {
    let Set { a, b, c, app } = trio()?;
    let z = TestWindow::new("Zeta", (200, 260, 640, 420), &[]);
    z.win.show_async(SW_MAXIMIZE);
    pause(400);
    let zoomed = z.win.rect();
    order(&format!("group {} {}", z.win.0, a.win.0));
    pause(300);
    drop(app);
    pause(700);
    for (n, g) in [("Alpha", &a), ("Beta", &b), ("Gamma", &c)] {
        ensure!(g.win.rect() == Some(g.start), "{n} at {:?} instead of {:?}", g.win.rect(), g.start);
    }
    ensure!(z.win.rect() == zoomed, "maximized Zeta changed");
    ensure!(!journal_path().exists(), "journal not removed");
    Ok(())
}

fn crash_recovers() -> Check {
    let mut s = trio()?;
    // Maximized and at another size: the worst moment to die.
    s.a.win.show_async(SW_MAXIMIZE);
    pause(600);
    s.app.0.kill().map_err(|e| e.to_string())?;
    let t = Instant::now();
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start) && !g.win.zoomed());
    ensure!(until(back), "Alpha {:?}/{:?} Beta {:?}/{:?}", s.a.win.rect(), s.a.start, s.b.win.rect(), s.b.start);
    println!("    guardian: windows returned in {} ms", t.elapsed().as_millis());
    ensure!(until(|| !journal_path().exists()), "journal not removed");
    Ok(())
}

/// TabSpace AND its guardian are killed: only the journal is left.
fn double_crash_recovers() -> Check {
    // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
    unsafe { env::set_var("TABSPACE_FAULT", "no-guardian") };
    let s = trio();
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    let mut s = s?;
    s.app.0.kill().map_err(|e| e.to_string())?;
    pause(500);
    ensure!(Journal::load(&journal_path()).is_some_and(|j| j.entries.len() == 3), "incomplete journal");
    ensure!([&s.a, &s.b, &s.c].iter().all(|g| g.win.visible()), "a window disappeared");
    s.app = Instance::start();
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start));
    ensure!(until(back), "not returned at the next start");
    Ok(())
}

fn app_dies() -> Check {
    let mut s = trio()?;
    let f = one()?.frame;
    click((f.l + f.r) / 2, (f.t + f.b) / 2);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha does not have the keyboard");
    pause(200);
    let _ = s.a.child.kill();
    let _ = s.a.child.wait();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "the dead tab stayed");
    let g = steady()?;
    ensure!(g.active == Some(win::foreground()), "image and keyboard apart ({}): {g:?}", front());
    ensure!(g.bar.is_some_and(|b| directly_below(b, win::foreground())), "the bar is not behind the active window");
    let _ = s.b.child.kill();
    ensure!(until(|| groups().is_empty()), "the group should disappear");
    ensure!(s.c.win.visible(), "Gamma disappeared");
    Ok(())
}

/// A window of another program covers the group; a click in the visible tab raises the bar too.
fn covered() -> Check {
    let s = trio()?;
    let out = TestWindow::new("Stranger", (500, 150, 700, 300), &[]);
    let mut late = 0;
    for i in 0..12 {
        click(1000, 300);
        ensure!(until(|| win::foreground() == out.win), "foreign window not activated");
        pause(150);
        let g = one()?;
        click(g.frame.l + 60, g.frame.b - 60);
        ensure!(until(|| win::foreground() == s.a.win), "click {i}: Alpha does not have the keyboard");
        let bar = g.bar.ok_or("no bar")?;
        ensure!(until(|| directly_below(bar, s.a.win)), "click {i}: bar left behind another window");
        pause(200);
        late += i32::from(!directly_below(bar, s.a.win));
    }
    ensure!(late == 0, "bar back behind {late} times out of 12");
    Ok(())
}

/// True if `low` follows `high` in the stacking order, ignoring invisible windows.
fn directly_below(low: Win, high: Win) -> bool {
    let mut h = high.hwnd();
    loop {
        // SAFETY: read-only walk; null at the end.
        h = unsafe { GetWindow(h, GW_HWNDNEXT) };
        if h.is_null() || Win::from_hwnd(h) == low {
            return !h.is_null();
        }
        if Win::from_hwnd(h).visible() {
            return false;
        }
    }
}

/// True if `a` is above `b`.
fn in_front(a: Win, b: Win) -> bool {
    let mut w = a;
    while w.0 != 0 {
        // SAFETY: read-only walk; null at the end.
        w = Win::from_hwnd(unsafe { GetWindow(w.hwnd(), GW_HWNDNEXT) });
        if w == b {
            return true;
        }
    }
    false
}

/// Normal closing, by the close button of the tab, then by the application itself.
fn closing() -> Check {
    let s = trio()?;
    let g = one()?;
    let (x, y) = g.tab_point(0)?;
    let close = g.close_point(0)?;
    move_to(x, y);
    pause(60);
    click(close.0, close.1);
    ensure!(until(|| !s.a.win.exists()), "the close button did not close Alpha");
    let g = steady()?;
    ensure!(g.active == Some(s.b.win) && win::foreground() == s.b.win, "Beta should follow: {g:?}");
    let d = TestWindow::new("Delta", (700, 500, 500, 320), &[]);
    order(&format!("add {} {}", s.b.win.0, d.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "adding Delta");
    order(&format!("select {}", s.b.win.0));
    steady()?;
    s.b.win.request_close();
    ensure!(until(|| !s.b.win.exists()), "Beta should close");
    let g = steady()?;
    ensure!(g.active == Some(win::foreground()), "image and keyboard apart ({}): {g:?}", front());
    Ok(())
}

fn awkward_windows() -> Check {
    let big = TestWindow::new("Grande", (120, 200, 900, 620), &["min=900x620"]);
    let small = TestWindow::new("Petite", (300, 300, 500, 360), &[]);
    let fixed = TestWindow::new("Fixed", (500, 340, 420, 300), &["fixed"]);
    let old = TestWindow::new("Old", (200, 260, 600, 400), &["dpi-unaware"]);
    let _p = Instance::start();
    order(&format!("group {} {} {} {}", small.win.0, big.win.0, fixed.win.0, old.win.0));
    pause(1100);
    let g = one()?;
    let get = |w: Win| g.tabs.iter().find(|t| t.0 == w).map(|t| t.1).unwrap_or_default();
    let well = |r: Rect| if single_shadow() { g.waits(r) } else { r.close_to(g.frame, 1) };
    ensure!(well(get(big.win)) && get(small.win).close_to(g.frame, 1), "minimum size: {g:?}");
    // Those that are not shown wait outside with the option: same size, elsewhere.
    let here = |r: Rect| match single_shadow() && !Monitor::shows(r) {
        true => r.offset(g.frame.l - r.l, g.frame.t - r.t),
        false => r,
    };
    ensure!(!single_shadow() || !Monitor::shows(get(old.win)) && !Monitor::shows(get(fixed.win)), "on screen: {g:?}");
    ensure!(here(get(old.win)).close_to(g.frame, 2), "old application (DPI): {g:?}");
    let f = here(get(fixed.win));
    ensure!((f.l, f.t) == (g.frame.l, g.frame.t) && f.w() < g.frame.w(), "fixed window: {f:?}");
    let i = g.tabs.iter().position(|t| t.0 == fixed.win).ok_or("no fixed tab")?;
    let (x, y) = g.tab_point(i)?;
    click(x, y);
    ensure!(until(|| win::foreground() == fixed.win), "click without effect on the fixed window");
    pause(400);
    let bar = one()?.bar.and_then(|b| b.rect()).unwrap_or_default();
    let own = fixed.win.visible_rect().unwrap_or_default();
    ensure!((own.w(), own.h()) == (f.w(), f.h()), "a window of fixed size was resized: {own:?} {f:?}");
    ensure!(bar.w() == f.w(), "the bar should follow the fixed window: {bar:?} {f:?}");
    order(&format!("select {}", small.win.0));
    pause(400);
    ensure!(one()?.frame == g.frame, "the frame changed by going through the fixed window");
    Ok(())
}

fn monitors() -> Check {
    let s = trio()?;
    let mut seen = Vec::new();
    // Every screen really connected, then back to the first one.
    let all = Monitor::all();
    for r in all.iter().chain(&all[..1]) {
        let m = Monitor::at_rect(*r);
        let (x, y) = (m.work.l + 200, m.work.t + 200);
        let f = one()?.frame;
        // By the title bar, as by hand: crosses the border between densities.
        drag((f.l + 300, f.t + 14), (x + 300, y + 14), 40);
        pause(500);
        let g = steady()?;
        ensure!(Monitor::at_rect(g.frame) == m, "expected screen {m:?}, frame {:?}", g.frame);
        let (cx, cy) = g.tab_point(2)?;
        click(cx, cy);
        ensure!(until(|| win::foreground() == s.c.win), "click on the screen at {x},{y}");
        let (cx, cy) = g.tab_point(0)?;
        click(cx, cy);
        steady()?;
        seen.push(format!("{} x {} at {} dpi", m.full.w(), m.full.h(), m.dpi));
    }
    println!("    screens: {}", seen.join("; "));
    Ok(())
}

fn rapid() -> Check {
    let s = trio()?;
    let g = one()?;
    for i in 0..60 {
        let (x, y) = g.tab_point(i % 3)?;
        click(x, y);
    }
    let last = g.tabs[59 % 3].0;
    // On a busy computer the clicks wait in line, and this tab was also active in between: the right state is
    // the one that lasts.
    let (start, mut since) = (Instant::now(), None);
    while since.is_none_or(|t: Instant| t.elapsed() < Duration::from_millis(500)) {
        let right = win::foreground() == last && one().is_ok_and(|g| g.active == Some(last));
        since = if right { since.or_else(|| Some(Instant::now())) } else { None };
        ensure!(start.elapsed() < Duration::from_secs(10), "the last click asked for {last:?}: {:?}", one());
        pause(20);
    }
    steady()?;
    for _ in 0..30 {
        keys(&[VK_CONTROL, VK_MENU, VK_RIGHT]);
        pause(12);
    }
    pause(200);
    let g = steady()?;
    ensure!(Some(win::foreground()) == g.active, "shortcuts: state and foreground differ");
    drop(s);
    Ok(())
}

/// Click followed at once by a move, all sent together: a click is where the button went down, not where the
/// mouse is when TabSpace gets round to it. Otherwise the tab is dragged, reordered or detached.
fn click_and_leave() -> Check {
    let _s = trio()?;
    // SAFETY: calls without pointer.
    let [vx, vy, vw, vh] = unsafe {
        [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m))
    };
    let mouse = |(x, y): (i32, i32), flags: u32| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: ((x - vx) * 65536 + 32768) / vw,
                dy: ((y - vy) * 65536 + 32768) / vh,
                dwFlags: flags | MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                ..Default::default()
            },
        },
    };
    let before = one()?.tabs.iter().map(|t| t.0).collect::<Vec<_>>();
    for i in 0..12 {
        let g = one()?;
        let (from, away) = (g.tab_point(i % 3)?, g.tab_point((i + 1) % 3)?);
        // Every other time, far below the bar: a tab dragged there is detached.
        let away = if i % 2 == 0 { away } else { (away.0, away.1 + 200) };
        only_ours(g.bar.ok_or("no bar")?, "a click");
        send(&[
            mouse(from, 0),
            mouse(from, MOUSEEVENTF_LEFTDOWN),
            mouse((from.0 + 1, from.1), 0),
            mouse((from.0 + 1, from.1), MOUSEEVENTF_LEFTUP),
            mouse(away, 0),
        ]);
        ensure!(until(|| win::foreground() == g.tabs[i % 3].0), "click {i} not followed ({})", front());
        pause(150);
        let after = groups().first().map(|g| g.tabs.iter().map(|t| t.0).collect::<Vec<_>>());
        ensure!(after.as_ref() == Some(&before), "click {i} moved a tab: {before:?} then {after:?}");
    }
    Ok(())
}

fn latency() -> Check {
    let s = trio()?;
    let g = one()?;
    let mut ms = Vec::new();
    for i in 0..60 {
        let want = g.tabs[(i + 1) % 3].0;
        let (x, y) = g.tab_point((i + 1) % 3)?;
        move_to(x, y);
        pause(70);
        only_ours(g.bar.ok_or("no bar")?, "a click");
        let t = Instant::now();
        press(x, y);
        while win::foreground() != want && t.elapsed().as_millis() < 1000 {
            std::hint::spin_loop();
        }
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
        button(MOUSEEVENTF_LEFTUP);
    }
    ms.sort_by(f64::total_cmp);
    println!("    click to active window: median {:.1} ms, 95 % {:.1} ms, max {:.1} ms", ms[30], ms[56], ms[59]);
    // Quick resize: delay of the bar and of the windows underneath.
    let f = g.frame;
    let (mut late, mut n, mut worst) = (0.0, 0, 0);
    move_to(f.r - 1, f.b - 1);
    pause(60);
    press(f.r - 1, f.b - 1);
    pause(60);
    for i in 0..100 {
        let d = if i < 50 { i * 6 } else { (100 - i) * 6 };
        move_to(f.r - 1 + d, f.b - 1 + d / 2);
        let t = Instant::now();
        let bar = g.bar.ok_or("no bar")?;
        let edge = |w: Win| w.visible_rect().map_or(0, |r| r.r);
        while (edge(win::foreground()) != f.r + d || edge(bar) != f.r + d) && t.elapsed().as_millis() < 100 {
            std::hint::spin_loop();
        }
        late += t.elapsed().as_secs_f64() * 1000.0;
        n += 1;
        worst = worst.max((edge(g.tabs[1].0) - edge(g.tabs[2].0)).abs());
        pause(8);
    }
    button(MOUSEEVENTF_LEFTUP);
    println!(
        "    resize: bar up to date in {:.1} ms on average over {n} steps, largest gap between hidden windows {worst} px",
        late / f64::from(n)
    );
    steady()?;
    drop(s);
    Ok(())
}

/// Complete tour with real applications, started on purpose and given by number.
fn real_apps() -> Check {
    let wins: Vec<Win> = env::args().skip(2).filter_map(|a| a.parse().ok()).map(Win).collect();
    let name = |w: Win| {
        let p = win::process_path(w.owner_ids().0).unwrap_or_default();
        p.rsplit('\\').next().unwrap_or("?").to_owned()
    };
    let start: Vec<(Win, Option<Rect>)> = wins.iter().map(|&w| (w, w.rect())).collect();
    let wrong = std::cell::RefCell::new(Vec::<String>::new());
    let note = |s: String| wrong.borrow_mut().push(s);
    let check = |step: &str| {
        pause(900);
        let Ok(g) = one() else { return note(format!("{step}: group lost")) };
        for t in g.tabs.iter().filter(|t| !t.1.close_to(g.frame, 1)) {
            note(format!("{step}: {} at {:?} instead of {:?}", name(t.0), t.1, g.frame));
        }
        if let Err(e) = bar_ok(&g) {
            note(format!("{step}: {e}"));
        }
    };
    let p = Instance::start();
    order(&format!("group {}", wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")));
    check("group");
    let click_all = |when: &str| {
        let g = one()?;
        for (i, t) in g.tabs.iter().enumerate() {
            let (x, y) = g.tab_point(i)?;
            click(x, y);
            let began = Instant::now();
            ensure!(until(|| win::foreground() == t.0), "{when}: click without effect on {}", name(t.0));
            println!("    {when} {:<26} {:>3} ms", name(t.0), began.elapsed().as_millis());
            pause(150);
        }
        Ok(())
    };
    click_all("normal")?;
    check("tabs");
    let e = one()?.empty_point()?;
    drag(e, (e.0 + 60, e.1 + 30), 20);
    check("moved");
    for &w in &wins {
        order(&format!("select {}", w.0));
        pause(250);
        w.show_async(SW_MAXIMIZE);
        check(&format!("maximized by {}", name(w)));
        w.show_async(SW_RESTORE);
        check(&format!("restored by {}", name(w)));
    }
    wins[0].show_async(SW_MAXIMIZE);
    pause(700);
    click_all("maximized")?;
    wins[0].show_async(SW_MINIMIZE);
    let began = Instant::now();
    if until(|| wins.iter().all(|w| w.minimized())) {
        println!("    group minimized in {} ms", began.elapsed().as_millis());
    } else {
        let left: Vec<String> = wins.iter().filter(|w| !w.minimized()).map(|&w| name(w)).collect();
        note(format!("incomplete minimization: {}", left.join(", ")));
    }
    pause(400);
    wins[1].show_async(SW_RESTORE);
    check("after minimization");
    drop(p);
    pause(900);
    for (w, r) in start {
        if w.rect() != r {
            note(format!("exit: {} at {:?} instead of {r:?}", name(w), w.rect()));
        }
    }
    let wrong = wrong.borrow();
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join("\n      ")) }
}

/// The way of the user: picker, three checked lines, "Group" button.
fn picker() -> Check {
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let _p = Instance::start();
    let (x, y) = (400, 500);
    click(x, y);
    order("picker");
    // SAFETY: search by zero-terminated class name.
    let find = || Win::from_hwnd(unsafe { FindWindowW(win::wide("TabSpacePicker").as_ptr(), std::ptr::null()) });
    ensure!(until(|| find().visible()), "the picker does not open");
    pause(150);
    let r = find().rect().ok_or("picker gone")?;
    let s = |v| scale(v, Monitor::at_rect(r).dpi);
    let rows = win::applications();
    for w in [a.win, b.win, c.win] {
        let row = rows.iter().position(|&r| r == w).ok_or("test window missing from the list")? as i32;
        click(r.l + s(150), r.t + s(60) + s(44) * row + s(22));
        pause(60);
    }
    click(r.r - s(100), r.b - s(32));
    ensure!(until(|| groups().len() == 1), "no group created");
    let g = steady()?;
    let got: Vec<isize> = g.tabs.iter().map(|t| t.0.0).collect();
    let want = vec![a.win.0, b.win.0, c.win.0];
    ensure!(got == want, "grouped windows: {got:?} instead of {want:?}");
    ensure!(!find().exists(), "the picker stayed open");
    Ok(())
}

/// Dialog box of a tab, and new window foreign to the group.
fn dialogs_and_new_windows() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    click((f.l + f.r) / 2, (f.t + f.b) / 2);
    // SAFETY: message without pointer.
    unsafe { PostMessageW(s.a.win.hwnd(), WM_CHAR, usize::from(b'!'), 0) };
    ensure!(until(|| win::foreground().owner() == Some(s.a.win)), "the dialog box is not in front");
    let dialog = win::foreground();
    let g = one()?;
    ensure!(g.active == Some(s.a.win) && g.shown && g.tabs.len() == 3, "group disturbed: {g:?}");
    ensure!(g.bar.is_some_and(|b| directly_below(b, s.a.win)), "the bar is no longer behind Alpha");
    dialog.request_close();
    ensure!(until(|| win::foreground() == s.a.win), "the focus does not come back to Alpha");
    let n = TestWindow::new("Nouvelle", (500, 400, 500, 300), &[]);
    pause(300);
    ensure!(one()?.tabs.len() == 3 && n.win.rect() == Some(n.start), "the new window was touched");
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    steady()?;
    Ok(())
}

/// Injects a swipe through the official synthetic touchpad API.
fn swipe(fingers: usize, dir: i32) -> Check {
    #[repr(C)]
    struct Params {
        kind: i32,
        max: u32,
        feedback: i32,
        monitor: isize,
        w: u32,
        h: u32,
        options: i32,
    }
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateSyntheticPointerDevice2(p: *const Params) -> isize;
        fn InjectSyntheticPointerInput(d: isize, i: *const u8, n: u32) -> i32;
        fn DestroySyntheticPointerDevice(d: isize);
    }
    const TOUCHPAD: u32 = 5;
    let p = Params { kind: TOUCHPAD as i32, max: 5, feedback: 3, monitor: 0, w: 10_000, h: 6_000, options: 3 };
    // SAFETY: structure as described by SYNTHETIC_DEVICE_CREATION_PARAMS.
    let d = unsafe { CreateSyntheticPointerDevice2(&p) };
    ensure!(d != 0, "synthetic touchpad refused");
    for k in 0..=15i32 {
        let (last, step) = (k == 15, k.min(14));
        let mut b = vec![0u8; 152 * fingers];
        for i in 0..fingers {
            let o = 152 * i;
            let mut put = |at: usize, v: u32| b[o + at..o + at + 4].copy_from_slice(&v.to_le_bytes());
            let x = 1500 + 1500 * i as i32 + if dir > 0 { 0 } else { 2500 } + dir * 250 * step;
            put(0, TOUCHPAD);
            put(8, TOUCHPAD);
            put(12, i as u32);
            put(20, if last { 0x4000 } else { 0x4006 });
            put(48, x as u32);
            put(52, 3000);
            put(72, 1 + 10 * k as u32);
        }
        // SAFETY: `fingers` POINTER_TYPE_INFO structures of 152 bytes.
        ensure!(unsafe { InjectSyntheticPointerInput(d, b.as_ptr(), fingers as u32) } != 0, "injection refused");
        pause(10);
    }
    // SAFETY: device created above.
    unsafe { DestroySyntheticPointerDevice(d) };
    Ok(())
}

/// Gives this run a state folder and a TabSpace of its own. Whatever the caller had set is ignored: nothing can lead a
/// test to the state of the user.
fn isolate() -> PathBuf {
    // Windows gives the number of a process again, and the guardian of an earlier run may have written a last line after its
    // folder was removed: the time makes the name unique.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    let dir = env::temp_dir().join("tabspace-tests").join(format!("{}-{now:x}", std::process::id()));
    if let Err(e) = isolation::prepare(&dir) {
        println!("STOP: no isolated state folder: {e}");
        std::process::exit(isolation::REFUSED);
    }
    let guests = env::var("BENCH_WINDOWS").unwrap_or_default();
    if let Err(why) = opened_for_tests(&guests) {
        println!("STOP: {why}");
        std::process::exit(isolation::REFUSED);
    }
    // SAFETY: no other thread yet; inherited by every TabSpace started or called from here.
    unsafe {
        env::set_var("TABSPACE_INSTANCE", "bench");
        env::set_var("TABSPACE_DIR", &dir);
        env::set_var(isolation::GUESTS, guests);
    }
    if let Err(why) = isolation::check() {
        println!("STOP: {why}");
        std::process::exit(isolation::REFUSED);
    }
    // Left by a bench that was killed: it would answer in place of the TabSpace of this run.
    if reliability::control().exists() {
        order("quit");
        if !until(|| !reliability::control().exists()) {
            println!("STOP: the TabSpace of another run does not stop");
            std::process::exit(isolation::REFUSED);
        }
    }
    dir
}

/// Real applications must come from `tests/real-apps.ps1`, which gives them empty storage of their own and writes the list.
/// Anything else may be a window of the user.
fn opened_for_tests(windows: &str) -> Check {
    if windows.trim().is_empty() {
        return Ok(());
    }
    let list = std::fs::read_to_string(exe("real-apps.txt"))
        .map_err(|_| "BENCH_WINDOWS without real-apps.txt: open them with tests/real-apps.ps1")?;
    for w in windows.split([' ', ',']).filter(|w| !w.is_empty()) {
        let win = Win(w.parse().map_err(|_| format!("BENCH_WINDOWS: {w} is not a number"))?);
        let line = format!("window {w} {}", win.owner_ids().0);
        ensure!(list.lines().any(|l| l.trim() == line), "BENCH_WINDOWS: {w} was not opened by tests/real-apps.ps1");
    }
    Ok(())
}

fn main() {
    tabspace::platform::system::trust_windows_only();
    // SAFETY: called before any computation of coordinates.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let state = isolate();
    let all: &[Scenario] = &[
        ("tabs", group_and_click),
        ("move", move_and_resize),
        ("maximize", maximize_restore),
        ("group-caption", group_caption),
        ("activation-geometry", activation_geometry),
        ("background-resize", background_resize),
        ("minimize", minimize_restore),
        ("quick-return", quick_return),
        ("detach", detach_and_rejoin),
        ("quit", exit_restores),
        ("crash", crash_recovers),
        ("double-crash", double_crash_recovers),
        ("app-killed", app_dies),
        ("covered", covered),
        ("awkward", awkward_windows),
        ("screens", monitors),
        ("rapid", rapid),
        ("click-and-leave", click_and_leave),
        ("latency", latency),
        ("desktops", spaces::native_switch),
        ("close", closing),
        ("real-apps", real_apps),
        ("picker", picker),
        ("dialogs", dialogs_and_new_windows),
        ("gesture", spaces::gesture),
        ("helper", spaces::helper_fails),
        ("crash-desktops", spaces::crash),
        ("space-move", spaces::there_and_back),
        ("space-taken", spaces::taken_away),
        ("space-pinned", spaces::pinned),
        ("space-failure", spaces::move_fails),
        ("space-navigator", spaces::navigator),
        ("space-saved", spaces::saved),
        ("space-no-helper", spaces::go_without_helper),
        ("space-fullscreen", spaces::fullscreen),
        ("tab-shortcuts", spaces::shortcuts),
        ("guardian", reliability::guard_relaunched),
        ("late-guardian", reliability::late_guard),
        ("stale-journal", reliability::stale_journal),
        ("upgrade", reliability::upgrade),
        ("remembered", reliability::remembered),
        ("session-end", reliability::session_end),
        ("hidden", reliability::hidden_and_back),
        ("exclusion", reliability::excluded),
        ("close-button", reliability::close_cross),
        ("minimize-storm", reliability::minimize_storm),
        ("maximized-under", reliability::maximized_under),
        ("minimize-unannounced", reliability::minimize_unannounced),
        ("compact", reliability::compact_bar),
        ("keyboard", reliability::keyboard),
        ("display-change", reliability::display_change),
        ("snap", reliability::snap),
        ("snap-between", reliability::snap_between),
        ("snap-mouse", reliability::snap_by_mouse),
        ("snap-bar", reliability::snap_by_bar),
        ("win-d", reliability::show_desktop),
        ("show-desktop", reliability::show_desktop_by_command),
        ("shell-panel", reliability::shell_panel),
        ("shell-panel-still", reliability::shell_panel_still),
        ("compare", compare::compare),
        ("instruments", compare::instruments),
        ("thumbnails", thumbnails::states),
        ("mission-pictures", mission::pictures),
        ("mission-navigate", mission::navigate),
        ("mission-search", mission::searches),
        ("mission-drag-group", mission::drag_groups),
        ("mission-drag-tab", mission::drag_tabs),
        ("mission-arrange", mission::arrange),
        ("mission-choose", mission::choose),
        ("mission-changes", mission::changes),
        ("mission-failures", mission::failures),
        ("mission-silent", mission::silent),
        ("mission-screens", mission::screens),
        ("mission-real", mission::real),
        ("mission-real-drag", mission::real_drag),
        ("mission-lasting", mission::lasting),
        ("mission-measure", mission::measure),
        ("movement", movement::movement),
        ("resize", movement::resizing::resize),
        ("composition", movement::composition::composition),
        ("split-measure", movement::composition::split_cost),
        ("compare-split", movement::composition::compare_split),
        ("drag-switch", dragging::drag_and_switch),
        ("drag-cancel", dragging::drag_cancelled),
        ("drag-change", dragging::drag_and_change),
        ("drag-edges", dragging::docked_and_back),
        ("drag-density", dragging::density),
        ("drag-app-dies", dragging::drag_and_die),
        ("drag-crash", dragging::drag_and_crash),
        ("drag-double-crash", dragging::drag_and_double_crash),
        ("drag-tree-kill", dragging::drag_and_tree_kill),
        ("drag-hung", dragging::drag_while_hung),
        ("drag-hung-bar", dragging::lead_hangs_by_the_bar),
        ("drag-hung-title", dragging::lead_hangs_by_the_title),
        ("grab-frozen", dragging::grab_frozen),
        ("frozen", dragging::frozen_at_rest),
        ("drag-maximized", dragging::drag_maximized),
        ("drag-bar", dragging::drag_by_the_bar),
        ("drag-heavy", dragging::drag_heavy),
        ("drag-two-groups", dragging::drag_two_groups),
        ("endurance", reliability::endurance),
        ("groups-lasting", reliability::groups_lasting),
        ("stacking", tabs::stacking),
        ("stacking-silent", tabs::stacking_silent),
        ("tab-move", tabs::move_between),
        ("tab-cancel", tabs::move_cancelled),
        ("tab-detach", tabs::detach_sizes),
        ("tab-guest", tabs::guest_kept_out),
        ("tab-pair", tabs::new_pair),
        ("tab-merge", tabs::merge),
        ("tab-app-dies", tabs::move_and_die),
        ("tab-crash", tabs::move_and_crash),
        ("tab-screens", tabs::move_across_screens),
        ("tab-successor", tabs::successor),
        ("overflow", tabs::overflow),
        ("name", tabs::naming),
        ("preview", tabs::preview),
        ("reform", tabs::reform),
        ("shuffle", tabs::shuffle),
        ("pinned", experience::pinned),
        ("choose", experience::choosing),
        ("carry", experience::carried),
        ("tab-names", experience::tab_names),
        ("close-many", experience::closing_many),
        ("recent", experience::recent),
        ("refusals", commanding::refusals),
        ("settings-window", additions::settings),
        ("resources", additions::resources),
        ("custom-layout", additions::layouts),
        ("theme-import", additions::themes),
        ("shadow", additions::shadow),
        ("one-shadow", additions::one_shadow),
        ("own-sizes", additions::own_sizes),
        ("own-sizes-ends", additions::own_sizes_ends),
        ("one-shadow-ends", additions::one_shadow_ends),
        ("one-shadow-crash", additions::one_shadow_crash),
        ("one-shadow-measure", additions::one_shadow_measure),
        ("group-menu", additions::group_menu),
        ("fresh-start", additions::fresh_start),
        ("new-order", additions::new_order),
        ("tips", additions::tips),
        ("tour", additions::tour),
        ("palette", commanding::palette_keys),
        ("palette-spaces", commanding::palette_spaces),
        ("palette-lasting", commanding::palette_lasting),
        ("switcher", switching::keyboard_only),
        ("switcher-mouse", switching::mouse_and_closing),
        ("switcher-groups", switching::groups_in_order),
        ("switcher-spaces", switching::over_spaces),
        ("switcher-screens", switching::over_screens),
        ("switcher-lasting", switching::lasting),
        ("alt-tab", switching::alt_tab_taken),
        ("alt-tab-left", switching::alt_tab_left),
        ("alt-tab-crash", switching::alt_tab_crash),
        ("taskbar", taskbars::one_button),
        ("taskbar-merge", taskbars::merged_and_closed),
        ("taskbar-crash", taskbars::crash),
        ("taskbar-refused", taskbars::refused),
        ("taskbar-others", taskbars::others),
        ("taskbar-spaces", taskbars::over_spaces),
        ("group-icon", taskbars::pictures),
        ("taskbar-show", taskbars::show),
        ("taskbar-cost", taskbars::cost),
        ("command-line", commanding::command_line),
        ("shortcut-manager", shortcuts::manage),
        ("shortcut-targets", shortcuts::targets),
        ("shortcut-workspace", shortcuts::workspace),
        ("corners", pointing::corners),
        ("edges", pointing::edges),
        ("gestures", pointing::gestures),
        ("inputs-manager", pointing::inputs_managed),
        ("left-alone", pointing::left_alone),
        ("inputs-cost", pointing::inputs_cost),
        ("sort", experience::sorted),
        ("sides", experience::sides),
        ("hide", experience::hiding),
        ("on-top", experience::on_top),
        ("file-drag", experience::file_drag),
        ("folder-tabs", filing::folder_tabs),
        ("folder-many", filing::folder_many),
        ("startup", experience::startup),
        ("tabs-measure", experience::measured),
        ("workspace-save", workspaces::save),
        ("workspace-restore", workspaces::restore),
        ("workspace-spaces", workspaces::over_spaces),
        ("workspace-launch", workspaces::launch),
        ("open-in", workspaces::open_in_group),
        ("workspace-cancel", workspaces::cancel),
        ("workspace-crash", workspaces::crash),
        ("workspace-manager", workspaces::managed),
        ("workspace-screens", workspaces::on_screens),
        ("workspace-measure", workspaces::measure),
        ("workspace-real", workspaces::real),
        ("workspace-import", workspaces::import),
        ("rules", workspaces::rules),
        ("rules-spaces", workspaces::rules_over_spaces),
        ("rules-manager", workspaces::rules_managed),
        ("rules-conditions", workspaces::rules_with_conditions),
        ("split-grid", splitting::grid),
        ("split", splitting::two_panes),
        ("split-separator", splitting::separator),
        ("split-move", splitting::moved),
        ("split-states", splitting::states),
        ("split-changes", splitting::changes),
        ("split-sizes", splitting::sizes),
        ("split-frozen", splitting::frozen),
        ("split-commands", splitting::commands),
        ("split-seen", splitting::seen_elsewhere),
        ("split-spaces", splitting::over_spaces),
        ("split-merge", splitting::merged),
        ("split-dialog", splitting::dialog),
        ("split-drop", splitting::dropped),
        ("split-nested", splitting::nested),
        ("split-nested-back", splitting::nested_back),
        ("stacks", stacking::stacks),
        ("stacks-back", stacking::back),
        ("stacks-split", stacking::with_panes),
        ("together", stacking::together),
        ("split-screens", splitting::across_screens),
        ("split-crash", splitting::crash),
        ("split-space-crash", splitting::space_crash),
        ("split-remembered", splitting::remembered),
        ("split-workspace", splitting::in_workspace),
        ("demo", demo::demo),
        ("demo-tabs", demo::demo_tabs),
        ("demo-split", demo::demo_split),
        ("film", film::film),
        ("integration-cost", switching::integration_cost),
        ("titles-cost", switching::titles_cost),
        ("demo-switcher", switching::pictures),
        ("demo-spaces", spaces::pictures),
        ("demo-screens", screens::pictures),
        ("space-apps", spaces::applications),
        ("away-park", hiding::park),
        ("away-rooms", hiding::rooms),
        ("away-minimize", hiding::minimize),
        ("away-hide", hiding::hide),
        ("away-cloak", hiding::cloak),
        ("away-desktop", hiding::desktop),
        ("local-switch", screens::switch),
        ("local-groups", screens::groups_move),
        ("local-crash", screens::crash),
        ("local-screens", screens::screen_lost),
        ("local-awkward", screens::awkward),
        ("local-mission", screens::mission_control),
        ("local-workspace", screens::in_workspace),
        ("local-full", screens::full_screen),
        ("local-browser", screens::browser),
        ("local-machine", screens::machine),
        ("local-page", screens::page),
        ("local-kinds", screens::kinds),
        ("local-faults", screens::faults),
        ("local-measure", screens::measure),
        ("local-cost", screens::cost),
        ("local-endurance", screens::endurance),
        ("language", language::languages),
        ("language-long", language::long_texts),
        ("language-real", language::real),
        ("isolation", reliability::isolation_holds),
        ("isolation-desktops", spaces::desktops_protected),
    ];
    let want: Vec<String> = env::args().skip(1).collect();
    // A mistake in a name must not count as a success.
    if let Some(w) = want.iter().find(|w| *w != "all" && !all.iter().any(|(n, _)| n == w)) {
        println!("FAIL  {w}: no scenario with this name");
        std::process::exit(5);
    }
    let timing = want.iter().any(|w| ["latency", "compare", "instruments", "local-measure"].contains(&w.as_str()));
    if !timing {
        // The hook delays every click a little: not during a latency measurement.
        watch_user();
    }
    spaces::remove_leftovers();
    wait_idle();
    // Left open by an interrupted run, it would receive the clicks of this one.
    reliability::close_panel();
    if reliability::panel_open() {
        println!("NOT STARTED: the Start menu does not close");
        std::process::exit(3);
    }
    let (mut passed, mut failed, mut lacking) = (0, 0, 0);
    for (name, f) in all.iter().filter(|(n, _)| want.iter().any(|w| w == n || w == "all")) {
        for attempt in 1..=3 {
            let (t, human) = (Instant::now(), HUMAN.load(Ordering::Relaxed));
            let r = f();
            let took = t.elapsed().as_secs_f32();
            let disturbed = HUMAN.load(Ordering::Relaxed) != human;
            match r {
                Ok(()) => {
                    passed += 1;
                    println!("OK    {name} ({took:.1} s)");
                }
                Err(e) if e.starts_with(SKIPPED) => {
                    lacking += 1;
                    println!("SKIP  {name}: {}", &e[SKIPPED.len()..]);
                }
                Err(e) if disturbed && attempt < 3 => {
                    println!(
                        "DISTURBED {name} ({took:.1} s) mouse or keyboard used during the test, trying again: {e}"
                    );
                    wait_idle();
                    continue;
                }
                Err(e) => {
                    failed += 1;
                    println!("FAIL  {name} ({took:.1} s){} {e}", if disturbed { " [disturbed]" } else { "" });
                }
            }
            break;
        }
        pause(300);
    }
    if passed + failed + lacking > 1 {
        println!("{passed} passed, {failed} failed, {lacking} skipped");
    }
    if failed == 0 {
        // Created empty by `isolate` for this run alone.
        let _ = fs::remove_dir_all(state);
    } else {
        println!("state kept in {}", state.file_name().unwrap_or_default().display());
    }
    std::process::exit(failed);
}

#[cfg(test)]
mod bar_targets {
    use super::*;
    use tabspace::model::{bar::BarSize, text::Direction};

    #[test]
    fn drag_handle_avoids_every_control() {
        for dpi in [96, 120, 144, 192] {
            for dir in [Direction::Ltr, Direction::Rtl] {
                for vertical in [false, true] {
                    for size in [BarSize::Normal, BarSize::Compact, BarSize::Icons] {
                        for close in [false, true] {
                            for (count, name) in [(2, None), (16, Some(scale(106, dpi)))] {
                                let (w, h) = if vertical {
                                    (if size == BarSize::Icons { 42 } else { 200 }, 440)
                                } else {
                                    (520, 36)
                                };
                                let strip = Rect::new(-1520, -340, -1520 + scale(w, dpi), -340 + scale(h, dpi));
                                let layout = Contents {
                                    count,
                                    name,
                                    vertical,
                                    size,
                                    pinned: 1,
                                    active: 1,
                                    first: 0,
                                    pieces: &[],
                                    heads: &[],
                                }
                                .group_layout_for(strip, dpi, close, dir);
                                let (x, y) = grip_point(strip, &layout).expect("reserved handle");
                                assert!(strip.contains(x, y));
                                assert!(layout.tab_at(x, y).is_none());
                                assert!(!layout.plus.contains(x, y));
                                assert!(!layout.name.is_some_and(|r| r.contains(x, y)));
                                assert!(!layout.more.is_some_and(|r| r.contains(x, y)));
                                assert!(!layout.caption.iter().any(|(_, r)| r.contains(x, y)));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn narrow_group_scrolls_to_the_selected_pair() {
        for dpi in [120, 144, 192] {
            for dir in [Direction::Ltr, Direction::Rtl] {
                let mut c = Contents {
                    count: 4,
                    name: None,
                    vertical: false,
                    size: BarSize::Normal,
                    pinned: 0,
                    active: 2,
                    first: 0,
                    pieces: &[],
                    heads: &[],
                };
                let strip = Rect::new(0, 0, 520, scale(36, dpi));
                for i in [1, 2, 1] {
                    let mut l = c.group_layout_for(strip, dpi, true, dir);
                    for _ in 0..c.count {
                        if l.tab(i).is_some() {
                            break;
                        }
                        assert!(l.more.is_some());
                        if i < l.first + l.fixed {
                            c.first -= 1;
                        } else {
                            c.first += 1;
                        }
                        l = c.group_layout_for(strip, dpi, true, dir);
                    }
                    let r = l.tab(i).expect("reachable tab");
                    assert_eq!(l.tab_at(r.l + r.w() / 2, r.t + r.h() / 2), Some(i));
                }
            }
        }
    }
}
