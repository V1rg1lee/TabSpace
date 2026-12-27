//! The wheel, while the pointer is on an edge of the screen.
//!
//! Only a hook of the mouse can keep the window under the pointer from scrolling too. Such a hook sees every movement, and
//! a slow one slows the mouse of the whole computer. So it exists only while the pointer is on the edge, on a thread that
//! does nothing else, and the first movement away removes it. Windows removes it too if the program ends.

use crate::model::geom::Rect;
use crate::model::input::Held;
use crate::platform::keyboard;
use crate::platform::window::{Win, mouse_held};
use std::cell::Cell;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::thread;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostMessageW,
    PostQuitMessage, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_MOUSEWHEEL, WM_QUIT,
};

/// What the wheel is taken for.
#[derive(Debug, Clone, Copy)]
pub struct Wanted {
    /// Where the pointer must be, in the coordinates of the screens. It may go beyond the edge: Windows says where the mouse
    /// pushes, not where the pointer stops.
    pub strip: Rect,
    /// Exactly these keys must be held.
    pub keys: Held,
    /// Directions of the wheel that do something. The window under the pointer gets the others.
    pub up: bool,
    pub down: bool,
    /// Receives `message`, with the movement of the wheel in its first parameter.
    pub to: Win,
    pub message: u32,
}

thread_local! {
    static WANTED: Cell<Option<Wanted>> = const { Cell::new(None) };
}

/// Hook in place, removed with its value.
#[derive(Debug)]
pub struct EdgeWheel {
    thread: u32,
    ended: Arc<AtomicBool>,
}

impl Drop for EdgeWheel {
    fn drop(&mut self) {
        // SAFETY: message without pointer; refused if the thread is already over.
        unsafe { PostThreadMessageW(self.thread, WM_QUIT, 0, 0) };
    }
}

unsafe extern "system" fn on_mouse(code: i32, m: usize, l: isize) -> isize {
    if code == HC_ACTION as i32
        && let Some(w) = WANTED.get()
    {
        // SAFETY: for WH_MOUSE_LL, `l` points to this structure during the call.
        let e = unsafe { *(l as *const MSLLHOOKSTRUCT) };
        if !w.strip.contains(e.pt.x, e.pt.y) {
            WANTED.set(None);
            // SAFETY: call without pointer, for the loop of this thread.
            unsafe { PostQuitMessage(0) };
        } else if m == WM_MOUSEWHEEL as usize && !mouse_held() && keyboard::held_now() == w.keys {
            let delta = (e.mouseData >> 16) as i16;
            if delta > 0 && w.up || delta < 0 && w.down {
                // SAFETY: message without pointer to our own window.
                unsafe { PostMessageW(w.to.hwnd(), w.message, delta as isize as usize, 0) };
                return 1;
            }
        }
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { CallNextHookEx(ptr::null_mut(), code, m, l) }
}

impl EdgeWheel {
    /// `None` if Windows refuses the hook.
    pub fn watch(wanted: Wanted) -> Option<Self> {
        let ended = Arc::new(AtomicBool::new(false));
        let (tell, told) = channel();
        let over = ended.clone();
        thread::spawn(move || {
            WANTED.set(Some(wanted));
            let mut m = MSG::default();
            // SAFETY: `m` is valid for writing; the hook belongs to this thread, served by the loop below and removed after it.
            unsafe {
                // The queue must exist before another thread writes to it.
                PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_NOREMOVE);
                let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), ptr::null_mut(), 0);
                let _ = tell.send((!hook.is_null()).then(|| GetCurrentThreadId()));
                if !hook.is_null() {
                    while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {}
                    UnhookWindowsHookEx(hook);
                }
            }
            over.store(true, Ordering::Relaxed);
        });
        let thread = told.recv().ok()??;
        Some(Self { thread, ended })
    }
    /// False once the pointer has left the edge.
    pub fn is_on(&self) -> bool {
        !self.ended.load(Ordering::Relaxed)
    }
}
