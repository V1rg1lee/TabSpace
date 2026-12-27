//! `tabspace-cli`: asks the running TabSpace from a shell or a script, prints its answer and gives its result.
//!
//! A program of its own because `tabspace.exe` has no console: a shell neither waits for it nor sees what it prints. It
//! never starts TabSpace, and does nothing by itself: what it can say alone is what the commands are.

use std::io::{self, Write};
use std::time::Duration;
use std::{env, process, ptr};
use tabspace::model::line::{self, Code, What};
use tabspace::platform::ask;
use tabspace::platform::window::{Win, wide};
use tabspace::{app, recovery::isolation};
use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, FindWindowW};

/// An answer comes at once, unless TabSpace waits for Windows.
const PATIENCE: Duration = Duration::from_secs(5);

fn answer(args: &[String]) -> (Code, String) {
    let request = match line::parse(args) {
        Ok(r) => r,
        Err(why) => return (Code::Usage, why),
    };
    match request.what {
        What::Usage => return (Code::Done, line::USAGE.into()),
        What::Version => return (Code::Done, format!("TabSpace {}", env!("CARGO_PKG_VERSION"))),
        What::Commands(of) => return (Code::Done, line::commands(of, request.json)),
        What::Help(id) => return (Code::Done, line::help(id, request.json)),
        What::List(_) | What::Check(..) | What::Run(..) => {}
    }
    // SAFETY: zero-terminated class, alive during the call.
    let control = Win::from_hwnd(unsafe { FindWindowW(wide(&app::control_class()).as_ptr(), ptr::null()) });
    let text = args.join(&line::SPLIT.to_string());
    if control.0 == 0 {
        return (
            Code::NotRunning,
            line::result(request.json, "not-running", "TabSpace is not running. Start it first."),
        );
    }
    if text.len() > line::LONGEST {
        return (Code::Usage, "This is too long.".into());
    }
    // The shell in use may bring a window to the front; TabSpace may do it for this program, if this one says so.
    // SAFETY: call without pointer.
    unsafe { AllowSetForegroundWindow(control.owner_ids().0) };
    ask::ask(control, &text, PATIENCE).unwrap_or_else(|| {
        (
            Code::NoAnswer,
            line::result(request.json, "no-answer", "TabSpace did not answer. What was asked may still happen."),
        )
    })
}

fn main() {
    if let Err(why) = isolation::check() {
        eprintln!("{why}");
        process::exit(isolation::REFUSED);
    }
    let (code, text) = answer(&env::args().skip(1).collect::<Vec<_>>());
    let json = text.starts_with(['{', '[']);
    // A reader that closes early, such as `| head`, is no failure of the command.
    let _ =
        if code == Code::Done || json { writeln!(io::stdout(), "{text}") } else { writeln!(io::stderr(), "{text}") };
    process::exit(code as i32);
}
