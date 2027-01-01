//! Virtual desktops of Windows.
//!
//! **Everything runs in a short-lived helper process** ([`Helper`]): these interfaces depend on Explorer and
//! can bring down the program that calls them. Observed during a restart of Explorer: neither tabs nor
//! recovery may depend on them.
//!
//! Reading goes through `IVirtualDesktopManager`, which is documented. Moving the window of another program
//! and creating a desktop require **undocumented internal interfaces**: they are isolated in [`Internal`],
//! checked when opened, and their absence removes only these features. The list of the desktops comes from the
//! registry instead ([`Layout`]), without any interface.

mod layout;

pub use layout::{Desktop, Layout, watch};

use crate::platform::window::{self, Win};
use crate::recovery::isolation;
use crate::recovery::journal::state_dir;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use std::{env, ffi::c_void, fs::File, mem, ptr, thread};
use windows_sys::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows_sys::core::GUID;

type Raw = *mut c_void;

/// True if this "desktop" means all of them: the user pinned the window, or its whole application, in the Task View.
pub const fn everywhere(desktop: u128) -> bool {
    matches!(desktop, 0xc2ddea68_66f2_4cf9_8264_1bfd00fbbbac | 0xbb64d5b7_4de3_4ab2_a87c_db7601aea7dc)
}

/// True if Explorer does not show the desktop: nobody answers about the virtual desktops then, and Windows shows no
/// notification. Seen with a dock that had taken the place of the taskbar before Explorer started.
pub fn without_explorer() -> bool {
    window::shell().0 == 0 || env::var("TABSPACE_FAULT").as_deref() == Ok("no-explorer")
}

// Documented, but absent from `windows-sys`.
#[link(name = "combase", kind = "raw-dylib")]
unsafe extern "system" {
    fn WindowsCreateString(text: *const u16, length: u32, out: *mut Raw) -> i32;
    fn WindowsDeleteString(s: Raw) -> i32;
}

const MANAGER_CLSID: GUID = GUID::from_u128(0xaa509086_5ca9_4c25_8f95_589d3c07b48a);
const MANAGER_IID: GUID = GUID::from_u128(0xa5cd92ff_29be_454c_8d04_d82879fb3f1b);
const SHELL_CLSID: GUID = GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239);
const PROVIDER_IID: GUID = GUID::from_u128(0x6d5140c1_7436_11ce_8034_00aa006009fa);
const INTERNAL_SERVICE: GUID = GUID::from_u128(0xc5e0cdca_7b6e_41b2_9fc4_d93975cc467b);
/// Version 24H2 and later (26100+). Windows changes this identifier when the table changes.
const INTERNAL_IID: GUID = GUID::from_u128(0x53f5ca0b_158f_4124_900c_057158060b27);
const PINNED_SERVICE: GUID = GUID::from_u128(0xb5a399e7_1c87_46b8_88e9_fc5747b171bd);
const PINNED_IID: GUID = GUID::from_u128(0x4ce81583_1e4c_4632_a621_07a53543148f);
const VIEWS_IID: GUID = GUID::from_u128(0x1841c6d7_4f9d_42c0_af41_8747538f10e5);

const fn to_u128(g: &GUID) -> u128 {
    (g.data1 as u128) << 96 | (g.data2 as u128) << 80 | (g.data3 as u128) << 64 | u64::from_be_bytes(g.data4) as u128
}

/// Owned COM pointer, released on destruction.
#[derive(Debug)]
struct Com(Raw);

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: `Release` is at index 2 of every COM interface; the reference belongs to us.
        unsafe { self.slot::<unsafe extern "system" fn(Raw) -> u32>(2)(self.0) };
    }
}

impl Com {
    /// # Safety `F` must be the exact signature of the method at index `i`.
    unsafe fn slot<F: Copy>(&self, i: usize) -> F {
        // SAFETY: a COM object starts with a pointer to its method table; the caller guarantees the
        // index and the signature.
        unsafe { (*self.0.cast::<*const *const c_void>()).add(i).cast::<F>().read() }
    }
    fn create(clsid: &GUID, ctx: u32, iid: &GUID) -> Option<Self> {
        let mut p = ptr::null_mut();
        // SAFETY: valid pointers; `p` is used only on success.
        let hr = unsafe { CoCreateInstance(clsid, ptr::null_mut(), ctx, iid, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Self(p))
    }
    fn service(&self, service: &GUID, iid: &GUID) -> Option<Self> {
        type Query = unsafe extern "system" fn(Raw, *const GUID, *const GUID, *mut Raw) -> i32;
        let mut p = ptr::null_mut();
        // SAFETY: `self` is an IServiceProvider, whose QueryService is at index 3.
        let hr = unsafe { self.slot::<Query>(3)(self.0, service, iid, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Self(p))
    }
    /// Calls a method `(this, out object)`.
    ///
    /// # Safety Method `i` must have this signature.
    unsafe fn object(&self, i: usize) -> Option<Self> {
        let mut p = ptr::null_mut();
        // SAFETY: guaranteed by the caller.
        let hr = unsafe { self.slot::<unsafe extern "system" fn(Raw, *mut Raw) -> i32>(i)(self.0, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Self(p))
    }
}

/// Internal interfaces of Explorer, version 24H2+.
#[derive(Debug)]
struct Internal {
    manager: Com,
    views: Com,
}

type TwoObjects = unsafe extern "system" fn(Raw, Raw, Raw) -> i32;

impl Internal {
    fn open() -> Option<Self> {
        let shell = Com::create(&SHELL_CLSID, CLSCTX_LOCAL_SERVER, &PROVIDER_IID)?;
        let it = Self {
            manager: shell.service(&INTERNAL_SERVICE, &INTERNAL_IID)?,
            views: shell.service(&VIEWS_IID, &VIEWS_IID)?,
        };
        (1..=256).contains(&it.count()?).then_some(it)
    }
    fn count(&self) -> Option<u32> {
        let mut n = 0u32;
        // SAFETY: indice 3 = GetCount(this, out).
        let hr =
            unsafe { self.manager.slot::<unsafe extern "system" fn(Raw, *mut u32) -> i32>(3)(self.manager.0, &mut n) };
        (hr >= 0).then_some(n)
    }
    fn id(desktop: &Com) -> Option<u128> {
        let mut g = GUID::from_u128(0);
        // SAFETY: index 4 = GetId(this, out GUID) of IVirtualDesktop.
        let hr = unsafe { desktop.slot::<unsafe extern "system" fn(Raw, *mut GUID) -> i32>(4)(desktop.0, &mut g) };
        (hr >= 0).then(|| to_u128(&g))
    }
    fn find(&self, id: u128) -> Option<Com> {
        let g = GUID::from_u128(id);
        let mut p = ptr::null_mut();
        type Find = unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> i32;
        // SAFETY: index 14 = FindDesktop(this, in GUID, out desktop).
        let hr = unsafe { self.manager.slot::<Find>(14)(self.manager.0, &g, &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Com(p))
    }
    /// Desktop about to be renamed or removed: the object given by Explorer must carry this very identifier, and a test
    /// must have created it.
    fn to_change(&self, id: u128) -> Option<Com> {
        self.find(id).filter(|d| Self::id(d) == Some(id) && isolation::may_change_desktop(id))
    }
    fn view(&self, w: Win) -> Option<Com> {
        let mut p = ptr::null_mut();
        type View = unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32;
        // SAFETY: index 6 = GetViewForHwnd(this, hwnd, out view) of IApplicationViewCollection.
        let hr = unsafe { self.views.slot::<View>(6)(self.views.0, w.hwnd(), &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Com(p))
    }
}

/// Shows the desktop itself, or its windows again, as Win+D does. Documented interface (`IShellDispatch4`), absent from
/// `windows-sys`. A test does it only on a desktop that it made.
fn toggle_desktop() -> bool {
    const CLSID: GUID = GUID::from_u128(0x13709620_c279_11ce_a49e_444553540000);
    const IID: GUID = GUID::from_u128(0xefd84b2d_4bcf_4298_be25_eb542a59fbda);
    let here = Layout::read().map_or(0, |l| l.current());
    if !isolation::may_change_desktop(here) {
        return false;
    }
    let Some(shell) = Com::create(&CLSID, CLSCTX_INPROC_SERVER, &IID) else { return false };
    // SAFETY: index 41 = ToggleDesktop(this), after 7 methods of IDispatch, 23 of IShellDispatch, 9 of the second version, 1
    // of the third one, and WindowsSecurity.
    unsafe { shell.slot::<unsafe extern "system" fn(Raw) -> i32>(41)(shell.0) >= 0 }
}

/// Access to virtual desktops, with or without the internal interfaces.
#[derive(Debug)]
pub struct Spaces {
    documented: Option<Com>,
    internal: Option<Internal>,
}

impl Spaces {
    /// Opens what is available on this version of Windows.
    pub fn open() -> Self {
        // SAFETY: initializes COM on this thread; a second call is harmless.
        unsafe { CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        let internal = if std::env::var_os("TABSPACE_NO_INTERNALS").is_some() { None } else { Internal::open() };
        Self { documented: Com::create(&MANAGER_CLSID, CLSCTX_INPROC_SERVER, &MANAGER_IID), internal }
    }
    /// True if the undocumented functions answer.
    pub fn can_move(&self) -> bool {
        self.internal.is_some()
    }
    /// Desktop of a window (documented API), 0 if unknown.
    pub fn desktop_of(&self, w: Win) -> u128 {
        let mut g = GUID::from_u128(0);
        if let Some(m) = &self.documented {
            type GetId = unsafe extern "system" fn(Raw, Raw, *mut GUID) -> i32;
            // SAFETY: indice 4 = GetWindowDesktopId(this, hwnd, out GUID).
            unsafe { m.slot::<GetId>(4)(m.0, w.hwnd(), &mut g) };
        }
        to_u128(&g)
    }
    /// Number of desktops (internal interface).
    pub fn count(&self) -> Option<u32> {
        self.internal.as_ref()?.count()
    }
    /// Desktop on screen (internal interface).
    pub fn current(&self) -> Option<u128> {
        // SAFETY: index 6 = GetCurrentDesktop(this, out desktop).
        Internal::id(&unsafe { self.internal.as_ref()?.manager.object(6) }?)
    }
    /// Creates a desktop without going there (internal interface).
    pub fn create(&self) -> Option<u128> {
        let i = self.internal.as_ref()?;
        // SAFETY: index 11 = CreateDesktop(this, out desktop).
        let new = unsafe { i.manager.object(11) }?;
        let id = Internal::id(&new)?;
        if !isolation::adopt_desktop(id) {
            // Nothing would ever let the test remove it: it goes at once.
            // SAFETY: index 6 = GetCurrentDesktop, 13 = RemoveDesktop(this, desktop, fallback), on the desktop made above.
            unsafe {
                let here = i.manager.object(6)?;
                i.manager.slot::<TwoObjects>(13)(i.manager.0, new.0, here.0);
            }
            return None;
        }
        Some(id)
    }
    /// Moves the window of another program to a desktop (internal interface).
    pub fn move_window(&self, w: Win, desktop: u128) -> bool {
        let Some(i) = self.internal.as_ref().filter(|_| isolation::may_touch(w)) else { return false };
        let (Some(v), Some(d)) = (i.view(w), i.find(desktop)) else { return false };
        // SAFETY: index 4 = MoveViewToDesktop(this, view, desktop).
        unsafe { i.manager.slot::<TwoObjects>(4)(i.manager.0, v.0, d.0) >= 0 }
    }
    /// Shows a window on all desktops, or on one again. TabSpace never does it: only its tests.
    pub fn pin(&self, w: Win, on: bool) -> bool {
        let Some(v) = self.internal.as_ref().filter(|_| isolation::may_touch(w)).and_then(|i| i.view(w)) else {
            return false;
        };
        let shell = Com::create(&SHELL_CLSID, CLSCTX_LOCAL_SERVER, &PROVIDER_IID);
        let Some(pins) = shell.and_then(|s| s.service(&PINNED_SERVICE, &PINNED_IID)) else { return false };
        // SAFETY: index 7 = PinView(this, view), 8 = UnpinView(this, view).
        unsafe { pins.slot::<unsafe extern "system" fn(Raw, Raw) -> i32>(if on { 7 } else { 8 })(pins.0, v.0) >= 0 }
    }
    /// Shows a desktop (internal interface).
    pub fn switch(&self, desktop: u128) -> bool {
        let Some(i) = &self.internal else { return false };
        let Some(d) = i.find(desktop) else { return false };
        // SAFETY: index 9 = SwitchDesktop(this, desktop).
        unsafe { i.manager.slot::<unsafe extern "system" fn(Raw, Raw) -> i32>(9)(i.manager.0, d.0) >= 0 }
    }
    /// Names a desktop (internal interface). Explorer writes the name in the registry itself.
    pub fn rename(&self, desktop: u128, name: &str) -> bool {
        let Some(i) = &self.internal else { return false };
        let Some(d) = i.to_change(desktop) else { return false };
        let text: Vec<u16> = name.encode_utf16().collect();
        let mut s = ptr::null_mut();
        // SAFETY: index 16 = SetDesktopName(this, desktop, HSTRING); the string is copied by `WindowsCreateString` and
        // freed once, after the call.
        unsafe {
            if WindowsCreateString(text.as_ptr(), text.len() as u32, &mut s) < 0 {
                return false;
            }
            let hr = i.manager.slot::<TwoObjects>(16)(i.manager.0, d.0, s);
            WindowsDeleteString(s);
            hr >= 0
        }
    }
    /// Removes a desktop; Windows brings any window left there to `fallback`.
    pub fn remove(&self, desktop: u128, fallback: u128) -> bool {
        let Some(i) = &self.internal else { return false };
        if desktop == fallback {
            return false;
        }
        let (Some(d), Some(f)) = (i.to_change(desktop), i.find(fallback)) else { return false };
        // SAFETY: index 13 = RemoveDesktop(this, desktop, fallback).
        unsafe { i.manager.slot::<TwoObjects>(13)(i.manager.0, d.0, f.0) >= 0 }
    }
}

/// Ties the helper to this process: after a crash, it must not go on moving windows that the guardian brings back.
fn end_with_us(child: &Child) {
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| {
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = mem::size_of_val(&limits) as u32;
        // SAFETY: complete structure of the size given. The handle stays open until this process ends, on purpose.
        unsafe {
            let job = CreateJobObjectW(ptr::null(), ptr::null());
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size);
            job as usize
        }
    });
    // SAFETY: both handles are valid during the call. A failure leaves an ordinary child process.
    unsafe { AssignProcessToJobObject(job as Raw, child.as_raw_handle()) };
}

/// Failure asked for by a test, `TABSPACE_FAULT=name:count`: true for the first `count` calls, in all the processes that
/// share this state folder.
fn fault(name: &str) -> bool {
    let Ok(wanted) = env::var("TABSPACE_FAULT") else { return false };
    let Some(count) = wanted.strip_prefix(name).and_then(|n| n.strip_prefix(':')?.parse::<u32>().ok()) else {
        return false;
    };
    (1..=count).any(|n| File::create_new(state_dir().join(format!("fault-{n}"))).is_ok())
}

fn numbers(text: &str) -> Option<Vec<u128>> {
    text.split_whitespace().map(|s| u128::from_str_radix(s, 16).ok()).collect()
}

/// Requests sent to the helper process. `None` or false: failure, crash or timeout.
#[derive(Debug, Clone, Copy)]
pub struct Helper;

impl Helper {
    /// Argument that starts the helper.
    pub const ARG: &str = "--desktops";
    /// Well beyond the usual 50 ms, without freezing the interface if Explorer does not answer.
    const LIMIT: Duration = Duration::from_millis(2500);

    /// Starts the helper. Gives its success and what it had time to write.
    fn run(args: &[String]) -> Option<(bool, String)> {
        const NO_WINDOW: u32 = 0x0800_0000;
        let mut child = Command::new(env::current_exe().ok()?)
            .arg(Self::ARG)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn()
            .ok()?;
        end_with_us(&child);
        let began = Instant::now();
        while child.try_wait().ok()?.is_none() {
            if began.elapsed() > Self::LIMIT {
                // Our own helper process, with nothing to lose.
                let _ = child.kill();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let out = child.wait_with_output().ok()?;
        Some((out.status.success(), String::from_utf8(out.stdout).ok()?))
    }
    fn done(args: &[String]) -> bool {
        Self::run(args).is_some_and(|r| r.0)
    }
    /// Desktop of each window, 0 if unknown. Uses the documented interface only.
    pub fn locate(wins: &[Win]) -> Option<Vec<u128>> {
        let args: Vec<String> =
            [String::from("locate")].into_iter().chain(wins.iter().map(|w| w.0.to_string())).collect();
        let (ok, text) = Self::run(&args)?;
        numbers(&text).filter(|n| ok && n.len() == wins.len())
    }
    /// Creates a desktop, named unless `name` is empty, without going there.
    pub fn create(name: &str) -> Option<u128> {
        let (ok, text) = Self::run(&["create".into(), name.into()])?;
        let id = *numbers(&text)?.first()?;
        if !ok {
            // Died after creating the desktop: without this cleanup, it would stay empty and ownerless.
            Self::remove(&[id], 0);
        }
        ok.then_some(id)
    }
    pub fn rename(desktop: u128, name: &str) -> bool {
        Self::done(&["rename".into(), format!("{desktop:x}"), name.into()])
    }
    /// Shows a desktop.
    pub fn switch(desktop: u128) -> bool {
        Self::done(&["switch".into(), format!("{desktop:x}")])
    }
    /// Shows the desktop itself, or its windows again.
    pub fn show_desktop() -> bool {
        Self::done(&["toggle-desktop".into()])
    }
    /// Moves windows, each to the given desktop.
    pub fn send(moves: &[(Win, u128)]) -> bool {
        let mut args = vec!["move".to_owned()];
        args.extend(moves.iter().map(|(w, d)| format!("{}:{d:x}", w.0)));
        Self::done(&args)
    }
    /// Removes desktops created by TabSpace.
    pub fn remove(desktops: &[u128], fallback: u128) -> bool {
        let mut args = vec!["remove".to_owned(), format!("{fallback:x}")];
        args.extend(desktops.iter().map(|d| format!("{d:x}")));
        Self::done(&args)
    }
}

/// Body of the helper process. False on failure.
pub fn serve(args: &[String]) -> bool {
    // Without this, the report that Windows writes about a crash keeps the dead process for one to four seconds, and
    // TabSpace would wait for it.
    // SAFETY: changes only how this process ends if it fails.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    match env::var("TABSPACE_FAULT").as_deref() {
        Ok("crash" | "no-explorer") => std::process::abort(),
        Ok("hang") => thread::sleep(Duration::from_secs(20)),
        _ => {}
    }
    let hex = |s: &str| u128::from_str_radix(s, 16).ok();
    let sp = Spaces::open();
    let Some((verb, rest)) =
        args.split_first().filter(|a| sp.can_move() || matches!(a.0.as_str(), "locate" | "toggle-desktop"))
    else {
        return false;
    };
    match verb.as_str() {
        "locate" => {
            if fault("silent") {
                std::process::abort();
            }
            let at = |s: &String| s.parse().map_or(0, |w| sp.desktop_of(Win(w)));
            let all: Vec<String> = rest.iter().map(|s| format!("{:x}", at(s))).collect();
            println!("{}", all.join(" "));
            sp.documented.is_some()
        }
        "create" => {
            let Some(id) = sp.create() else { return false };
            println!("{id:x}");
            if env::var("TABSPACE_FAULT").as_deref() == Ok("after-creation") {
                std::process::abort();
            }
            // A desktop without its name is still the one that was asked for.
            if let Some(name) = rest.first().filter(|n| !n.is_empty()) {
                sp.rename(id, name);
            }
            true
        }
        "toggle-desktop" => toggle_desktop(),
        "rename" => matches!(rest, [d, name] if hex(d).is_some_and(|d| sp.rename(d, name))),
        "switch" => matches!(rest, [d] if hex(d).is_some_and(|d| sp.switch(d))),
        "move" => rest.iter().enumerate().all(|(i, s)| {
            if i == 1 && fault("half-move") {
                std::process::abort();
            } else if i == 1 && fault("slow-move") {
                thread::sleep(Duration::from_millis(1500));
            }
            if rest.len() == 1 && fault("lone-crash") {
                std::process::abort();
            }
            let moved = s.split_once(':').and_then(|(w, d)| Some(sp.move_window(Win(w.parse().ok()?), hex(d)?)));
            if rest.len() == 1 && fault("lone-slow") {
                thread::sleep(Duration::from_millis(1500));
            }
            moved.unwrap_or(false)
        }),
        "remove" => {
            let mut ids = rest.iter().filter_map(|s| hex(s));
            let home = ids.next().filter(|&d| d != 0).or_else(|| sp.current());
            home.is_some_and(|home| ids.filter(|&d| !sp.remove(d, home)).count() == 0)
        }
        _ => false,
    }
}
