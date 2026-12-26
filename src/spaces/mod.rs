//! Virtual desktops of Windows.
//!
//! **Everything runs in a short-lived helper process** ([`Helper`]): these interfaces depend on Explorer and
//! can bring down the program that calls them. Observed during a restart of Explorer: neither tabs nor
//! recovery may depend on them.
//!
//! Reading goes through `IVirtualDesktopManager`, which is documented. Moving the window of another program
//! and creating a desktop require **undocumented internal interfaces**: they are isolated in [`Internal`],
//! checked when opened, and their absence removes only these two features.

use crate::platform::window::Win;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, ffi::c_void, ptr, thread};
use windows_sys::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows_sys::core::GUID;

type Raw = *mut c_void;

const MANAGER_CLSID: GUID = GUID::from_u128(0xaa509086_5ca9_4c25_8f95_589d3c07b48a);
const MANAGER_IID: GUID = GUID::from_u128(0xa5cd92ff_29be_454c_8d04_d82879fb3f1b);
const SHELL_CLSID: GUID = GUID::from_u128(0xc2f03a33_21f5_47fa_b4bb_156362a2f239);
const PROVIDER_IID: GUID = GUID::from_u128(0x6d5140c1_7436_11ce_8034_00aa006009fa);
const INTERNAL_SERVICE: GUID = GUID::from_u128(0xc5e0cdca_7b6e_41b2_9fc4_d93975cc467b);
/// Version 24H2 and later (26100+). Windows changes this identifier when the table changes.
const INTERNAL_IID: GUID = GUID::from_u128(0x53f5ca0b_158f_4124_900c_057158060b27);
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
    fn view(&self, w: Win) -> Option<Com> {
        let mut p = ptr::null_mut();
        type View = unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32;
        // SAFETY: index 6 = GetViewForHwnd(this, hwnd, out view) of IApplicationViewCollection.
        let hr = unsafe { self.views.slot::<View>(6)(self.views.0, w.hwnd(), &mut p) };
        (hr >= 0 && !p.is_null()).then_some(Com(p))
    }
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
        // SAFETY: index 11 = CreateDesktop(this, out desktop).
        Internal::id(&unsafe { self.internal.as_ref()?.manager.object(11) }?)
    }
    /// Moves the window of another program to a desktop (internal interface).
    pub fn move_window(&self, w: Win, desktop: u128) -> bool {
        let Some(i) = &self.internal else { return false };
        let (Some(v), Some(d)) = (i.view(w), i.find(desktop)) else { return false };
        // SAFETY: index 4 = MoveViewToDesktop(this, view, desktop).
        unsafe { i.manager.slot::<TwoObjects>(4)(i.manager.0, v.0, d.0) >= 0 }
    }
    /// Removes a desktop; Windows brings any window left there to `fallback`.
    pub fn remove(&self, desktop: u128, fallback: u128) -> bool {
        let Some(i) = &self.internal else { return false };
        if desktop == fallback {
            return false;
        }
        let (Some(d), Some(f)) = (i.find(desktop), i.find(fallback)) else { return false };
        // SAFETY: index 13 = RemoveDesktop(this, desktop, fallback).
        unsafe { i.manager.slot::<TwoObjects>(13)(i.manager.0, d.0, f.0) >= 0 }
    }
}

/// New desktop, and original desktop of each window, in the requested order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub desktop: u128,
    pub origins: Vec<u128>,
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
    /// Creates a desktop and reads that of each window, without moving anything.
    pub fn prepare(wins: &[Win]) -> Option<Prepared> {
        let mut args = vec!["create".to_owned()];
        args.extend(wins.iter().map(|w| w.0.to_string()));
        let (ok, text) = Self::run(&args)?;
        let ids: Vec<u128> =
            text.split_whitespace().map(|s| u128::from_str_radix(s, 16)).collect::<Result<_, _>>().ok()?;
        let (&desktop, origins) = ids.split_first()?;
        if ok && origins.len() == wins.len() {
            return Some(Prepared { desktop, origins: origins.to_vec() });
        }
        // Died after creating the desktop: without this cleanup, it would stay empty and ownerless.
        Self::remove(&[desktop], 0);
        None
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
    match env::var("TABSPACE_FAULT").as_deref() {
        Ok("crash") => std::process::abort(),
        Ok("hang") => thread::sleep(Duration::from_secs(20)),
        _ => {}
    }
    let hex = |s: &str| u128::from_str_radix(s, 16).ok();
    let sp = Spaces::open();
    let Some((verb, rest)) = args.split_first().filter(|_| sp.can_move()) else { return false };
    match verb.as_str() {
        "create" => {
            let wins: Vec<Win> = rest.iter().filter_map(|s| s.parse().ok()).map(Win).collect();
            let origins: Vec<String> = wins.iter().map(|&w| format!("{:x}", sp.desktop_of(w))).collect();
            let Some(id) = sp.create() else { return false };
            println!("{id:x} {}", origins.join(" "));
            if env::var("TABSPACE_FAULT").as_deref() == Ok("after-creation") {
                std::process::abort();
            }
            true
        }
        "move" => rest.iter().all(|s| {
            s.split_once(':').and_then(|(w, d)| Some(sp.move_window(Win(w.parse().ok()?), hex(d)?))).unwrap_or(false)
        }),
        "remove" => {
            let mut ids = rest.iter().filter_map(|s| hex(s));
            let home = ids.next().filter(|&d| d != 0).or_else(|| sp.current());
            home.is_some_and(|home| ids.filter(|&d| !sp.remove(d, home)).count() == 0)
        }
        _ => false,
    }
}
