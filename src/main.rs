#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Entry point of TabSpace.
//!
//! Without argument: starts TabSpace. `restore`: returns the windows. Anything else: order sent to the
//! running instance (`group`, `select`, `detach`, `space`, `next`, `prev`, `dump`, `quit`).

use std::{env, ptr};
use tabspace::platform::filing;
use tabspace::platform::system;
use tabspace::platform::window::{self as win, Handle, wide};
use tabspace::recovery::isolation;
use tabspace::recovery::journal::instance_name;
use tabspace::spaces::{self, Helper};
use tabspace::{app, recovery, trn};
use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::Threading::{
    CreateMutexW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COPYDATA};

/// Waits for the end of the main process, then returns the windows if it could not do so.
fn watch(pid: u32) {
    // SAFETY: right to wait only; the handle is closed by `Handle`.
    let h = Handle(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) });
    if !h.0.is_null() {
        // SAFETY: valid handle.
        unsafe { WaitForSingleObject(h.0, INFINITE) };
    }
    recovery::replay(Some(pid));
}

fn send(line: &str) -> bool {
    let d = COPYDATASTRUCT { dwData: 0, cbData: line.len() as u32, lpData: line.as_ptr().cast_mut().cast() };
    let mut out = 0;
    // SAFETY: zero-terminated class; `d` and `line` live during the synchronous send.
    unsafe {
        let find = |class: &str| FindWindowW(wide(class).as_ptr(), ptr::null());
        // Version 0.1.0 understands the same orders.
        let class = app::control_class();
        let current = find(&class);
        let h = if current.is_null() { find(recovery::legacy::CONTROL_CLASS) } else { current };
        !h.is_null()
            && SendMessageTimeoutW(h, WM_COPYDATA, 0, (&raw const d) as isize, SMTO_ABORTIFHUNG, 3000, &mut out) != 0
    }
}

/// Takes the place of the only TabSpace of the session. `None` if another one keeps it for more than 3 s.
fn only_instance() -> Option<Handle> {
    // SAFETY: zero-terminated name; the handle is kept until the end of the process.
    unsafe {
        let h = Handle(CreateMutexW(ptr::null(), 0, wide(&instance_name("Local\\TabSpaceUnique")).as_ptr()));
        // Released by a normal exit or abandoned by a crash: the place is free in both cases.
        (h.0.is_null() || WaitForSingleObject(h.0, 3000) != WAIT_TIMEOUT).then_some(h)
    }
}

fn main() {
    system::trust_windows_only();
    // SAFETY: called before any window is created.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(why) = isolation::check() {
        eprintln!("{why}");
        std::process::exit(isolation::REFUSED);
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [app::guard::START, pid] => std::process::exit(app::guard::start(pid) as i32),
        [app::guard::ARG, pid] => watch(pid.parse().unwrap_or(0)),
        [filing::ARG] => std::process::exit(i32::from(!filing::serve())),
        [Helper::ARG, ..] => std::process::exit(i32::from(!spaces::serve(&args[1..]))),
        // While running, TabSpace returns the windows itself when it stops.
        ["restore"] if send("quit") => {}
        ["restore"] => {
            app::locales::apply_settings();
            println!("{}", trn!("recovery.returned", recovery::replay_all()));
        }
        ["list"] => {
            for w in win::applications() {
                let app = win::process_path(w.owner_ids().0).unwrap_or_default();
                println!("{} {}", w.0, app.rsplit('\\').next().unwrap_or(""));
            }
        }
        [] => {
            // Only one instance: the second one opens the picker of the first.
            if send("picker") {
                return;
            }
            // Two starts at the same time: the second one waits, then gives way to the first.
            let Some(_alone) = only_instance() else {
                send("picker");
                return;
            };
            recovery::replay_all();
            recovery::legacy::adopt();
            app::run();
        }
        _ => {
            if !send(&args.join(" ")) {
                eprintln!("no instance answers");
                std::process::exit(1);
            }
        }
    }
}
