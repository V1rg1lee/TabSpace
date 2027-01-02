//! A file put beside the program must never be taken for a part of Windows.
//!
//! The portable version runs from any folder, the one of the downloads included, where a site may have left a `dwmapi.dll`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetErrorMode};

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Names of libraries written in an executable: those it asks for, and a few more.
fn libraries(exe: &[u8]) -> Vec<String> {
    let name = |b: &u8| b.is_ascii_alphanumeric() || b"-_.".contains(b);
    let words = exe.split(|b| !name(b)).filter_map(|w| std::str::from_utf8(w).ok());
    let mut all: Vec<String> = words.map(str::to_lowercase).filter(|w| w.len() > 4 && w.ends_with(".dll")).collect();
    all.sort();
    all.dedup();
    all
}

/// Runs a copy of `exe` from a folder where each of its libraries has a false one.
fn runs_among_false_ones(exe: &str, order: &str) {
    let name = Path::new(exe).file_name().expect("a file");
    let at = env::temp_dir().join(format!("tabspace-planted-{}-{}", std::process::id(), name.display()));
    let folder = Folder(at);
    fs::create_dir_all(&folder.0).expect("a folder");
    let content = fs::read(exe).expect("the program");
    let all = libraries(&content);
    assert!(all.iter().any(|l| l == "user32.dll"), "{all:?}");
    fs::write(folder.0.join(name), content).expect("a copy of the program");
    for l in &all {
        fs::write(folder.0.join(l), "not a library").expect("a false library");
    }
    // SAFETY: call without pointer. Programs started from here inherit it: Windows shows no box if one of them cannot start.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS) };
    let end = Command::new(folder.0.join(name))
        .arg(order)
        .current_dir(&folder.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("started");
    // Unable to load a library, Windows ends the program with a code of its own, 0xc000….
    let code = end.code().unwrap_or(i32::MIN);
    assert!((0..1000).contains(&code), "{}: ended with {code:#x}", name.display());
}

#[test]
fn the_helper_loads_only_what_belongs_to_windows() {
    runs_among_false_ones(env!("CARGO_BIN_EXE_tabspace-cli"), "--version");
}

#[test]
fn the_program_loads_only_what_belongs_to_windows() {
    runs_among_false_ones(env!("CARGO_BIN_EXE_tabspace"), "list");
}
