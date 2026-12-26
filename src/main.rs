#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Point d'entrée de TabSpace.
//!
//! Sans argument : lance TabSpace. `restore` : rend les fenêtres. Autre chose : ordre envoyé
//! à l'instance déjà lancée (`group`, `select`, `detach`, `space`, `next`, `prev`, `dump`, `quit`).

use std::{env, ptr};
use tabspace::platform::window::{self as win, Handle, wide};
use tabspace::spaces::{self, Helper};
use tabspace::{app, recovery};
use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::Threading::{
    CreateMutexW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COPYDATA};

/// Attend la fin du processus principal, puis rend les fenêtres s'il n'a pas pu le faire.
fn watch(pid: u32) {
    // SAFETY: droit d'attente seulement ; la poignée est fermée par `Handle`.
    let h = Handle(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) });
    if !h.0.is_null() {
        // SAFETY: poignée valide.
        unsafe { WaitForSingleObject(h.0, INFINITE) };
    }
    recovery::replay(Some(pid));
}

fn send(line: &str) -> bool {
    let d = COPYDATASTRUCT { dwData: 0, cbData: line.len() as u32, lpData: line.as_ptr().cast_mut().cast() };
    let mut out = 0;
    // SAFETY: classe terminée par zéro ; `d` et `line` vivent pendant l'envoi synchrone.
    unsafe {
        let h = FindWindowW(wide(app::CONTROL_CLASS).as_ptr(), ptr::null());
        !h.is_null()
            && SendMessageTimeoutW(h, WM_COPYDATA, 0, (&raw const d) as isize, SMTO_ABORTIFHUNG, 3000, &mut out) != 0
    }
}

/// Réserve la place de l'unique TabSpace de la session. `None` si un autre la garde plus de 3 s.
fn only_instance() -> Option<Handle> {
    // SAFETY: nom terminé par zéro ; la poignée est gardée jusqu'à la fin du processus.
    unsafe {
        let h = Handle(CreateMutexW(ptr::null(), 0, wide("Local\\TabSpaceUnique").as_ptr()));
        // Rendu par un arrêt normal ou abandonné par un plantage : la place est libre dans les deux cas.
        (h.0.is_null() || WaitForSingleObject(h.0, 3000) != WAIT_TIMEOUT).then_some(h)
    }
}

fn main() {
    // SAFETY: appelé avant la création de toute fenêtre.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [app::guard::ARG, pid] => watch(pid.parse().unwrap_or(0)),
        [Helper::ARG, ..] => std::process::exit(i32::from(!spaces::serve(&args[1..]))),
        // En marche, TabSpace rend lui-même les fenêtres en s'arrêtant.
        ["restore"] if send("quit") => {}
        ["restore"] => println!("{} fenêtre(s) restaurée(s)", recovery::replay(None)),
        ["list"] => {
            for w in win::applications() {
                let app = win::process_path(w.owner_ids().0).unwrap_or_default();
                println!("{} {}", w.0, app.rsplit('\\').next().unwrap_or(""));
            }
        }
        [] => {
            // Une seule instance : la seconde ouvre le sélecteur de la première.
            if send("picker") {
                return;
            }
            // Deux lancements simultanés : le second attend, puis laisse la place au premier.
            let Some(_alone) = only_instance() else {
                send("picker");
                return;
            };
            recovery::replay(None);
            app::run();
        }
        _ => {
            if !send(&args.join(" ")) {
                eprintln!("aucune instance ne répond");
                std::process::exit(1);
            }
        }
    }
}
