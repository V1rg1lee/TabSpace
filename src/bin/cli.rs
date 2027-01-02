//! `tabspace-cli`: asks the running TabSpace from a shell or a script, prints its answer and gives its result.
//!
//! A program of its own because `tabspace.exe` has no console: a shell neither waits for it nor sees what it prints. It
//! never starts TabSpace, and does nothing by itself: what it can say alone is what the commands are.

use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::time::Duration;
use std::{env, process, ptr};
use tabspace::app::{self, locales};
use tabspace::model::line::{self, Cell, Code, What};
use tabspace::model::text;
use tabspace::model::text::Plural;
use tabspace::platform::ask;
use tabspace::platform::system;
use tabspace::platform::window::{Win, wide};
use tabspace::recovery::isolation;
use tabspace::{tr, trn};
use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, FindWindowW};

/// An answer comes at once, unless TabSpace waits for Windows.
const PATIENCE: Duration = Duration::from_secs(5);

fn answer(args: &[String]) -> (Code, String) {
    let request = match line::parse(args) {
        Ok(r) => r,
        Err(why) => return (Code::Usage, why),
    };
    match request.what {
        What::Usage => return (Code::Done, line::usage()),
        What::Version => return (Code::Done, format!("TabSpace {}", env!("CARGO_PKG_VERSION"))),
        What::Commands(of) => return (Code::Done, line::commands(of, request.json)),
        What::Help(id) => return (Code::Done, line::help(id, request.json)),
        What::Languages => return (Code::Done, languages(request.json)),
        What::CheckLanguage(path) => return check(&path, request.json),
        What::NewLanguage(code, forms, name) => return new_language(&code, &forms, &name),
        What::List(_) | What::Check(..) | What::Run(..) => {}
    }
    // SAFETY: zero-terminated class, alive during the call.
    let control = Win::from_hwnd(unsafe { FindWindowW(wide(&app::control_class()).as_ptr(), ptr::null()) });
    let text = args.join(&line::SPLIT.to_string());
    if control.0 == 0 {
        return (Code::NotRunning, line::result(request.json, "not-running", tr!("cli.not-running")));
    }
    if text.len() > line::LONGEST {
        return (Code::Usage, tr!("cli.too-long").into());
    }
    // The shell in use may bring a window to the front; TabSpace may do it for this program, if this one says so.
    // SAFETY: call without pointer.
    unsafe { AllowSetForegroundWindow(control.owner_ids().0) };
    ask::ask(control, &text, PATIENCE)
        .unwrap_or_else(|| (Code::NoAnswer, line::result(request.json, "no-answer", tr!("cli.no-answer"))))
}

/// The languages that the page of the settings offers.
fn languages(json: bool) -> String {
    let all = locales::all();
    let row = |code: &str, name: &str, percent: usize, complete: bool, problem: &str| {
        vec![
            Cell::Text(code.into()),
            Cell::Text(name.into()),
            Cell::Number(percent),
            Cell::Flag(complete),
            Cell::Text(problem.into()),
        ]
    };
    let mut rows = vec![row("en", &text::english().head.name, 100, true, "")];
    rows.extend(all.iter().map(|f| match &f.read {
        Ok((c, r)) => row(&f.code, &c.head.name, r.percent(), c.head.complete, &wrong_lines(r)),
        Err(why) => row(&f.code, "", 0, false, why),
    }));
    line::table(&["code", "name", "percent", "complete", "problem"], &rows, json)
}

fn wrong_lines(r: &text::Report) -> String {
    if r.wrong.is_empty() { String::new() } else { trn!("language.problems", r.wrong.len()) }
}

/// What is wrong in a file, then what it lacks. Refused if a line is wrong, or if a file that says it is complete is not.
fn check(path: &str, json: bool) -> (Code, String) {
    let (catalog, report) = match locales::read(Path::new(path)) {
        Ok(r) => r,
        Err(why) => return (Code::Refused, line::result(json, "unusable", &why)),
    };
    let ready = report.missing.is_empty() && report.wrong.is_empty();
    let good = report.wrong.is_empty() && (ready || !catalog.head.complete);
    let code = if good { Code::Done } else { Code::Refused };
    if json {
        let wrong = report.wrong.iter().map(|f| vec![Cell::Number(f.line), Cell::Text(f.what.clone())]);
        let missing = report.missing.iter().map(|k| vec![Cell::Number(0), Cell::Text(format!("{k} is missing"))]);
        return (code, line::table(&["line", "problem"], &wrong.chain(missing).collect::<Vec<_>>(), true));
    }
    let mut out: Vec<String> =
        report.wrong.iter().map(|f| tr!("cli.language.line", line = f.line, problem = f.what)).collect();
    if !report.missing.is_empty() {
        out.push(trn!("cli.language.missing", report.missing.len()));
        out.extend(report.missing.iter().map(|k| format!("  {k}")));
    }
    out.push(tr!("cli.language.done", done = report.done, all = report.all, percent = report.percent()));
    out.push(
        match (ready, catalog.head.complete) {
            (true, true) => tr!("cli.language.nothing-wrong"),
            (true, false) => tr!("cli.language.draft-complete"),
            (false, true) => tr!("cli.language.not-complete"),
            (false, false) => return (code, out.join("\n")),
        }
        .into(),
    );
    (code, out.join("\n"))
}

/// Writes a file to translate in the present folder. Never over another one.
fn new_language(code: &str, forms: &str, name: &str) -> (Code, String) {
    if !text::is_code(code) {
        return (Code::Usage, tr!("cli.language.bad-code", code = code));
    }
    let Some((_, plural)) = Plural::ALL.into_iter().find(|p| p.0 == forms) else {
        let all: Vec<&str> = Plural::ALL.iter().map(|p| p.0).collect();
        return (Code::Usage, tr!("cli.language.bad-forms", forms = forms, all = all.join(", ")));
    };
    let file = format!("{code}.{}", locales::EXTENSION);
    let written = File::create_new(&file).and_then(|mut f| f.write_all(text::template(code, name, plural).as_bytes()));
    match written {
        Ok(()) => (Code::Done, tr!("cli.language.written", file = file)),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => (Code::Refused, tr!("cli.language.exists", file = file)),
        Err(e) => (Code::Refused, e.to_string()),
    }
}

fn main() {
    system::trust_windows_only();
    if let Err(why) = isolation::check() {
        eprintln!("{why}");
        process::exit(isolation::REFUSED);
    }
    let args: Vec<String> = env::args().skip(1).collect();
    // A program that reads the answer gets the same one in every language.
    if !args.iter().any(|a| a == "--json") {
        locales::apply_settings();
    }
    let (code, text) = answer(&args);
    let json = text.starts_with(['{', '[']);
    // A reader that closes early, such as `| head`, is no failure of the command.
    let _ =
        if code == Code::Done || json { writeln!(io::stdout(), "{text}") } else { writeln!(io::stderr(), "{text}") };
    process::exit(code as i32);
}
