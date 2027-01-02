//! The wheel, while the pointer is on an edge of the screen.
//!
//! Only a hook of the mouse can keep the window under the pointer from scrolling too. Such a hook sees every movement, and
//! a slow one slows the mouse of the whole computer. So it exists only while the pointer is on the edge, on a thread that
//! does nothing else, and the first movement away removes it. Windows removes it too if the program ends.

use crate::model::geom::Rect;
use crate::model::input::Held;
use crate::platform::hook::Hook;
use crate::platform::keyboard;
use crate::platform::window::{Win, mouse_held};
use std::cell::Cell;
use std::ptr;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, MSLLHOOKSTRUCT, PostMessageW, PostQuitMessage, WH_MOUSE_LL, WM_MOUSEWHEEL,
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
pub struct EdgeWheel(Hook);

/// # Safety
/// Called by Windows only: if `code` is not negative, `l` points to an MSLLHOOKSTRUCT.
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
        // SAFETY: `on_mouse` is a procedure of this kind.
        unsafe { Hook::set(WH_MOUSE_LL, Some(on_mouse), move || WANTED.set(Some(wanted))) }.map(Self)
    }
    /// False once the pointer has left the edge.
    pub fn is_on(&self) -> bool {
        self.0.is_on()
    }
}
