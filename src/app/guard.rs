//! Guardian: a second process that returns the windows if TabSpace dies. If it dies, it is restarted.
//!
//! Ending a program "with its tree", or closing the terminal it was started from, also ends its children. So the
//! guardian is not a child of TabSpace: a third process starts it, gives its number and ends at once.

use super::*;
use crate::platform::usage;
use crate::platform::window::Handle;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::thread;
use windows_sys::Win32::System::Threading::{
    CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};

/// Argument that starts this same program as a guardian, followed by the process id to watch.
pub const ARG: &str = "--guard";
/// Argument of the short-lived process that starts the guardian, followed by the same process id.
pub const START: &str = "--start-guard";
pub(super) const GUARD: u32 = WM_APP + 3;
/// Beyond this, something keeps killing the guardian: no use insisting.
const ATTEMPTS: usize = 5;

/// News of the guardian, carried by `wparam`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum News {
    Relaunched,
    GivenUp,
}

impl News {
    pub fn from_wparam(w: WPARAM) -> Self {
        if w == 0 { Self::Relaunched } else { Self::GivenUp }
    }
}

/// Starts the guardian and replaces it if it disappears. The thread ends with the process.
pub(super) fn keep(control: Win) {
    if std::env::var("TABSPACE_FAULT").as_deref() == Ok("no-guardian") {
        return;
    }
    thread::spawn(move || {
        let me = std::process::id().to_string();
        let tell = |n: News| {
            // SAFETY: message without pointer; no effect if the window no longer exists.
            unsafe { PostMessageW(control.hwnd(), GUARD, n as usize, 0) };
        };
        for turn in 0..ATTEMPTS {
            if turn > 0 {
                thread::sleep(Duration::from_millis(300));
            }
            let Ok(exe) = std::env::current_exe() else { break };
            let start = Command::new(exe).args([START, &me]).creation_flags(CREATE_NO_WINDOW).status();
            let Some(guardian) = start.ok().and_then(|s| s.code()).filter(|&pid| pid != 0) else { break };
            usage::guardian_is(guardian as u32);
            // SAFETY: right to wait only; the handle is closed by `Handle`.
            let guardian = Handle(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, guardian as u32) });
            if turn > 0 {
                tell(News::Relaunched);
            }
            // The guardian ends before us only if it was killed.
            if !guardian.0.is_null() {
                // SAFETY: valid handle.
                unsafe { WaitForSingleObject(guardian.0, INFINITE) };
            }
            usage::guardian_is(0);
        }
        tell(News::GivenUp);
    });
}

/// Starts the guardian of process `pid`. Gives its own number, 0 if it could not start.
pub fn start(pid: &str) -> u32 {
    let Ok(exe) = std::env::current_exe() else { return 0 };
    // Some terminals end all that they started, unless it asks to be left out. Not all of them allow it.
    [CREATE_BREAKAWAY_FROM_JOB, 0]
        .iter()
        .find_map(|extra| Command::new(&exe).args([ARG, pid]).creation_flags(CREATE_NO_WINDOW | extra).spawn().ok())
        .map_or(0, |child| child.id())
}

impl App {
    pub(super) fn on_guard(&self, news: News) {
        match news {
            News::Relaunched => self.diary.note("guardian gone, restarted"),
            News::GivenUp => {
                self.diary.note("guardian cannot be kept alive; only the next start can repair a crash");
                self.notify(tr!("recovery.guardian-off"));
            }
        }
    }
}
