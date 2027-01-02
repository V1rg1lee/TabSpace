//! Follows a dragged window more closely than events can.
//!
//! Windows announces a move once the moved application has finished handling it. The screen shows it before: with
//! a busy application, the bar would trail by the time the application takes. So, during a drag and only then,
//! a thread reads the position of the dragged window and reports every change.

use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Message sent to the control window when the dragged window has moved.
pub(super) const MOVED: u32 = WM_APP + 4;
/// Time between two reads. A read takes a few microseconds. Measured (docs/BENCHMARKS.md): with 8 ms, or with events
/// alone, the bar is seen apart from a busy window far more often.
const PERIOD: Duration = Duration::from_millis(2);

/// Watch in progress, stopped with its value.
#[derive(Debug)]
pub(super) struct Watch {
    stop: Arc<AtomicBool>,
    reported: Arc<AtomicBool>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Watch {
    pub fn start(lead: Win, control: Win) -> Self {
        let (stop, reported) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let it = Self { stop: stop.clone(), reported: reported.clone() };
        std::thread::spawn(move || {
            let mut last = lead.rect();
            while !stop.load(Ordering::Relaxed) && last.is_some() {
                std::thread::sleep(PERIOD);
                let now = lead.rect();
                // One message at a time: a slow controller reads the last position, not all of them.
                if now != last && !reported.swap(true, Ordering::Relaxed) {
                    last = now;
                    // SAFETY: message without pointer; no effect if the window no longer exists.
                    if unsafe { PostMessageW(control.hwnd(), MOVED, 0, 0) } == 0 {
                        // Refused by a full queue: nobody will read it, so the next change must be told.
                        reported.store(false, Ordering::Relaxed);
                    }
                }
            }
        });
        it
    }
    /// The controller is about to read the position: later changes deserve a new message.
    pub fn seen(&self) {
        self.reported.store(false, Ordering::Relaxed);
    }
}
