//! The keys of Alt+Tab, for those who gave them to TabSpace.
//!
//! Windows keeps Alt+Tab for itself: only a hook of the keyboard can take it. Such a hook sees every key that is pressed,
//! and a slow one slows the keyboard of the whole computer. So it exists only while the option is on, on a thread that
//! does nothing else and never waits for the rest of TabSpace. It writes down no key and keeps none: it looks at Tab, at
//! the few keys of the switcher while this one is open, and lets everything else through ([`Watch`] decides).
//!
//! Windows removes the hook when the program ends, however it ends. Windows never shows it the keys of a program with more
//! rights, of the screen that locks the computer, nor of the one that asks for a permission.

use crate::model::alt_tab::{Press, Tell, Watch};
use crate::platform::keyboard;
use crate::platform::window::{Win, foreground, process_path};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Mutex, PoisonError};
use std::thread;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_ALTDOWN, LLKHF_UP, MSG, PM_NOREMOVE, PeekMessageW,
    PostMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_QUIT,
};

/// A key that no keyboard has and no program uses. Alt pressed and released alone opens the menu of the window in use;
/// with this one in between, it was not alone.
const NOTHING: u16 = 0xe8;
/// Longest silence of TabSpace before Windows gets its keys back.
const SILENCE_MS: u64 = 500;
/// These show another computer, which has its own Alt+Tab.
const OTHER_COMPUTERS: [&str; 7] = ["mstsc", "msrdc", "vmconnect", "vmware", "vmware-vmx", "vmplayer", "VirtualBoxVM"];

static TOLD: Mutex<VecDeque<Tell>> = Mutex::new(VecDeque::new());
/// What was said and what was handled, and when the oldest that was not handled was said.
static SAID: AtomicU32 = AtomicU32::new(0);
static HEARD: AtomicU32 = AtomicU32::new(0);
static SINCE: AtomicU64 = AtomicU64::new(0);
/// The switcher closed by itself.
static CLOSED: AtomicBool = AtomicBool::new(false);
/// The user wants the application in front to be left alone.
static SPARED: AtomicBool = AtomicBool::new(false);

struct Here {
    watch: Watch,
    to: Win,
    message: u32,
    /// Whether this window may be in front when the switcher opens.
    allows: fn(Win) -> bool,
}

thread_local! {
    static HERE: RefCell<Option<Here>> = const { RefCell::new(None) };
}

/// Hook in place, removed with its value.
#[derive(Debug)]
pub struct AltTab {
    thread: u32,
}

impl Drop for AltTab {
    fn drop(&mut self) {
        // SAFETY: message without pointer; refused if the thread is already over.
        unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
    }
}

fn now() -> u64 {
    // SAFETY: call without argument.
    unsafe { GetTickCount64() }
}

/// True if TabSpace answered everything, or is about to.
fn heard() -> bool {
    SAID.load(Ordering::Acquire) == HEARD.load(Ordering::Acquire)
        || now().saturating_sub(SINCE.load(Ordering::Acquire)) < SILENCE_MS
}

fn shows_another_computer(exe: &str) -> bool {
    let name = Path::new(exe).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    OTHER_COMPUTERS.iter().any(|o| name.eq_ignore_ascii_case(o))
}

/// False while Windows, or the application in front, must keep Alt+Tab.
fn is_free(allows: fn(Win) -> bool) -> bool {
    let w = foreground();
    !SPARED.load(Ordering::Relaxed)
        && allows(w)
        && !w.covers_screen()
        && !process_path(w.owner_ids().0).is_some_and(|p| shows_another_computer(&p))
}

fn tap_nothing() {
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: NOTHING, dwFlags: flags, ..Default::default() } },
    };
    let keys = [key(0), key(KEYEVENTF_KEYUP)];
    // SAFETY: complete structures, of the size given.
    unsafe { SendInput(keys.len() as u32, keys.as_ptr(), size_of::<INPUT>() as i32) };
}

fn say(h: &Here, t: Tell) {
    if SAID.load(Ordering::Acquire) == HEARD.load(Ordering::Acquire) {
        SINCE.store(now(), Ordering::Release);
    }
    TOLD.lock().unwrap_or_else(PoisonError::into_inner).push_back(t);
    SAID.fetch_add(1, Ordering::AcqRel);
    // SAFETY: message without pointer to our own window.
    unsafe { PostMessageW(h.to.hwnd(), h.message, 0, 0) };
}

unsafe extern "system" fn on_key(code: i32, m: usize, l: isize) -> isize {
    if code == HC_ACTION as i32 {
        // SAFETY: for WH_KEYBOARD_LL, `l` points to this structure during the call.
        let e = unsafe { *(l as *const KBDLLHOOKSTRUCT) };
        // Windows may call this again while a key is being sent from here.
        let taken = HERE.with(|h| h.try_borrow_mut().ok().and_then(|mut h| h.as_mut().map(|h| handle(h, &e))));
        if taken == Some(true) {
            return 1;
        }
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { CallNextHookEx(ptr::null_mut(), code, m, l) }
}

/// True if no other program must see this key.
fn handle(h: &mut Here, e: &KBDLLHOOKSTRUCT) -> bool {
    let key = e.vkCode as u16;
    if key == NOTHING {
        return false;
    }
    if CLOSED.swap(false, Ordering::AcqRel) {
        h.watch.closed();
    }
    let held = keyboard::held_now();
    let press = Press {
        key,
        down: e.flags & LLKHF_UP == 0,
        alt: e.flags & LLKHF_ALTDOWN != 0,
        shift: held.shift,
        other: held.ctrl || held.win,
    };
    let allows = h.allows;
    let fate = h.watch.press(press, || is_free(allows), heard());
    if let Some(t) = fate.tell {
        say(h, t);
        if matches!(t, Tell::Open { .. }) {
            tap_nothing();
        }
    }
    fate.taken
}

/// What the keys said, the oldest first.
pub fn next_told() -> Option<Tell> {
    let t = TOLD.lock().unwrap_or_else(PoisonError::into_inner).pop_front();
    if t.is_some() {
        SINCE.store(now(), Ordering::Release);
        HEARD.fetch_add(1, Ordering::AcqRel);
    }
    t
}

/// The switcher closed without the keyboard.
pub fn closed() {
    CLOSED.store(true, Ordering::Release);
}

pub fn spare(on: bool) {
    SPARED.store(on, Ordering::Relaxed);
}

impl AltTab {
    /// `None` if Windows refuses the hook. `to` receives `message`, then reads [`next_told`].
    pub fn watch(to: Win, message: u32, allows: fn(Win) -> bool) -> Option<Self> {
        let (tell, told) = channel();
        thread::spawn(move || {
            HERE.set(Some(Here { watch: Watch::default(), to, message, allows }));
            let mut m = MSG::default();
            // SAFETY: `m` is valid for writing; the hook belongs to this thread, served by the loop below and removed after it.
            unsafe {
                // Every key of the computer goes through here.
                SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
                // The queue must exist before another thread writes to it.
                PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_NOREMOVE);
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), ptr::null_mut(), 0);
                let _ = tell.send((!hook.is_null()).then(|| GetCurrentThreadId()));
                if !hook.is_null() {
                    while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {}
                    UnhookWindowsHookEx(hook);
                }
            }
        });
        let thread = told.recv().ok()??;
        Some(Self { thread })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_computers_keep_their_keys() {
        assert!(shows_another_computer(r"C:\Windows\System32\MSTSC.exe"));
        assert!(shows_another_computer(r"C:\Program Files\Oracle\VirtualBox\VirtualBoxVM.exe"));
        assert!(!shows_another_computer(r"C:\Windows\notepad.exe") && !shows_another_computer(""));
    }
}
