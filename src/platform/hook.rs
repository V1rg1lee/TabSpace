//! A hook of the keyboard or of the mouse, served by a thread of its own and removed with its value.

use std::os::windows::io::AsRawHandle;
use std::ptr;
use std::sync::mpsc::channel;
use std::thread::{self, JoinHandle};
use windows_sys::Win32::System::Threading::GetThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, HOOKPROC, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    WINDOWS_HOOK_ID, WM_QUIT,
};

/// Hook in place. Its thread may end before it: see [`Hook::is_on`].
///
/// The handle of the thread is kept, not its number alone: Windows gives the number of a thread that is over to another
/// one, of any program, and the order to stop would then close that one.
#[derive(Debug)]
pub struct Hook(JoinHandle<()>);

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: the handle is open, so this number is still the one of our thread. Message without pointer, refused if
        // the thread is over.
        unsafe { PostThreadMessageW(self.number(), WM_QUIT, 0, 0) };
    }
}

impl Hook {
    /// Runs `prepare` on a new thread, then sets the hook there. `None` if Windows refuses it. The thread ends with the
    /// value, or when `called` posts the end of its message loop.
    ///
    /// # Safety
    /// `called` is a procedure for a hook of this kind, which must be a low-level one: only those are called on the
    /// thread that set them, without any library.
    pub unsafe fn set(
        kind: WINDOWS_HOOK_ID,
        called: HOOKPROC,
        prepare: impl FnOnce() + Send + 'static,
    ) -> Option<Self> {
        let (tell, told) = channel();
        let thread = thread::spawn(move || {
            prepare();
            let mut m = MSG::default();
            // SAFETY: `m` is valid for writing; the hook belongs to this thread, served by the loop below and removed after
            // it. The caller guarantees the procedure.
            unsafe {
                // The queue must exist before another thread writes to it.
                PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_NOREMOVE);
                let hook = SetWindowsHookExW(kind, called, ptr::null_mut(), 0);
                let _ = tell.send(!hook.is_null());
                if !hook.is_null() {
                    while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {}
                    UnhookWindowsHookEx(hook);
                }
            }
        });
        told.recv().is_ok_and(|set| set).then_some(Self(thread))
    }

    /// False once its thread is over.
    pub fn is_on(&self) -> bool {
        !self.0.is_finished()
    }

    fn number(&self) -> u32 {
        // SAFETY: handle open as long as this value.
        unsafe { GetThreadId(self.0.as_raw_handle()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CallNextHookEx, PostQuitMessage, WH_MOUSE_LL};

    /// # Safety
    /// Called by Windows only.
    unsafe extern "system" fn nothing(code: i32, w: usize, l: isize) -> isize {
        // SAFETY: arguments received as they are from Windows.
        unsafe { CallNextHookEx(ptr::null_mut(), code, w, l) }
    }

    fn ends(h: &Hook) -> bool {
        let began = Instant::now();
        while h.is_on() && began.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(1));
        }
        !h.is_on()
    }

    #[test]
    fn the_number_of_a_thread_that_is_over_is_given_to_no_other() {
        // SAFETY: low-level procedure that lets everything through. The loop ends at once by itself, as when the pointer
        // leaves the edge of the screen.
        let h = unsafe { Hook::set(WH_MOUSE_LL, Some(nothing), || PostQuitMessage(0)) }.expect("a hook of the mouse");
        assert!(ends(&h), "the thread ends by itself");
        let number = h.number();
        assert_ne!(number, 0);
        for _ in 0..1000 {
            // SAFETY: call without argument.
            let other = thread::spawn(|| unsafe { GetCurrentThreadId() }).join().expect("a thread");
            assert_ne!(other, number, "the order to stop would reach another thread");
        }
    }

    #[test]
    fn a_hook_goes_with_its_value() {
        // SAFETY: as above.
        let h = unsafe { Hook::set(WH_MOUSE_LL, Some(nothing), || {}) }.expect("a hook of the mouse");
        assert!(h.is_on());
        // SAFETY: what `drop` does, while the thread can still be looked at.
        unsafe { PostThreadMessageW(h.number(), WM_QUIT, 0, 0) };
        assert!(ends(&h));
    }
}
