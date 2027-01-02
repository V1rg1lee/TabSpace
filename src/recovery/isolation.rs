//! Keeps the tests away from the TabSpace in daily use.
//!
//! A test instance (`TABSPACE_INSTANCE` is set) stops at once unless its state folder carries a marker, which only the
//! bench writes and only in an empty folder. It groups nothing but test windows. Both rules live in the program
//! itself: a mistake in a test script cannot get around them.
//!
//! The desktops of the user are protected the same way. A test, and the TabSpace it starts, may rename or remove only
//! the desktops written in a list when a test created them. Their identifier decides, never their name.

#![forbid(unsafe_code)]

use crate::platform::identity::Start;
use crate::platform::window::Win;
use crate::recovery::journal::state_dir;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// File that tells the state folder of a test from a real one.
const MARKER: &str = "test-state";
/// Exit code of a test instance that refuses to start.
pub const REFUSED: i32 = 5;
/// Classes of the windows opened by the bench start like this.
pub const TEST_CLASS: &str = "TabSpaceTest";
/// Numbers of real windows opened on purpose for a test, separated by spaces.
pub const GUESTS: &str = "TABSPACE_TEST_WINDOWS";

/// File of the folders that test windows stand for.
pub const FOLDERS: &str = "test-folders.txt";

pub fn is_test() -> bool {
    env::var_os("TABSPACE_INSTANCE").is_some()
}

/// Refuses a test instance that would use a real state folder.
///
/// # Errors
/// The reason, to be shown before stopping.
pub fn check() -> Result<(), &'static str> {
    if is_test() && !state_dir().join(MARKER).is_file() {
        return Err("test instance refused: its state folder is not marked as a test folder");
    }
    Ok(())
}

/// Creates a state folder for tests.
///
/// # Errors
/// The folder holds anything not written by a test, or cannot be written.
pub fn prepare(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let marker = dir.join(MARKER);
    if !marker.is_file() && fs::read_dir(dir)?.next().is_some() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "this folder is in use, and not by a test"));
    }
    fs::write(marker, "State of a test. Never the state of a user.\n")
}

/// List of the desktops created by tests. Beside the state folders, which are never the same twice: the next run must find
/// what an interrupted one left.
fn ledger() -> Option<PathBuf> {
    Some(state_dir().parent()?.join("test-desktops.txt"))
}

fn listed(path: &Path) -> Vec<u128> {
    let text = fs::read_to_string(path).unwrap_or_default();
    text.lines().filter_map(|l| u128::from_str_radix(l, 16).ok()).collect()
}

/// Desktops created by the tests and not removed yet. Empty if the list cannot be read.
pub fn test_desktops() -> Vec<u128> {
    ledger().map(|p| listed(&p)).unwrap_or_default()
}

/// Writes down a desktop that was just created. False in a test that cannot do it: the desktop must then be removed.
pub fn adopt_desktop(id: u128) -> bool {
    let write = || {
        let path = ledger().filter(|_| state_dir().join(MARKER).is_file())?;
        let mut f = fs::OpenOptions::new().create(true).append(true).open(&path).ok()?;
        writeln!(f, "{id:x}").ok()?;
        listed(&path).contains(&id).then_some(())
    };
    !is_test() || write().is_some()
}

/// Forgets desktops that no longer exist.
pub fn forget_desktops(gone: impl Fn(u128) -> bool) {
    if let Some(path) = ledger().filter(|_| is_test()) {
        let left: String = listed(&path).into_iter().filter(|&d| !gone(d)).map(|d| format!("{d:x}\n")).collect();
        let _ = fs::write(path, left);
    }
}

fn may_change(test: bool, id: u128, created: &[u128]) -> bool {
    !test || id != 0 && created.contains(&id)
}

/// True if this program may rename or remove the desktop: always in daily use, only those of the tests in a test.
pub fn may_change_desktop(id: u128) -> bool {
    may_change(is_test(), id, &test_desktops())
}

fn accepts(test: bool, class: &str, number: isize, guests: &str) -> bool {
    !test || class.starts_with(TEST_CLASS) || guests.split_whitespace().any(|g| g.parse() == Ok(number))
}

/// True if this instance may touch the window: always in daily use, only test windows in a test.
pub fn may_touch(w: Win) -> bool {
    accepts(is_test(), &w.class(), w.0, &env::var(GUESTS).unwrap_or_default())
}

/// Folder that a test window stands for, written by the bench as `number path`. Only inside the state folder of the test:
/// files are released there.
pub fn folder_of(w: Win) -> Option<String> {
    let dir = state_dir();
    let text = fs::read_to_string(dir.join(FOLDERS)).ok().filter(|_| is_test() && may_touch(w))?;
    let own = |l: &str| l.split_once(' ').filter(|l| l.0.parse() == Ok(w.0)).map(|l| l.1.to_owned());
    text.lines().find_map(own).filter(|p| Path::new(p).starts_with(&dir) && !p.contains(".."))
}

/// True if this instance may start a program: always in daily use, only those standing next to it in a test.
pub fn may_start(how: &Start) -> bool {
    let next_to_us = |p: &Path| env::current_exe().is_ok_and(|me| me.parent().is_some() && me.parent() == p.parent());
    !is_test() || matches!(how, Start::Program(p) if next_to_us(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_touches_only_test_windows_and_its_guests() {
        assert!(accepts(true, "TabSpaceTestWindow", 1, ""));
        assert!(!accepts(true, "MozillaWindowClass", 42, ""));
        assert!(!accepts(true, "MozillaWindowClass", 42, "420 4 x"));
        assert!(accepts(true, "MozillaWindowClass", 42, "7 42"));
        assert!(accepts(false, "MozillaWindowClass", 42, ""));
    }

    #[test]
    fn a_test_changes_only_the_desktops_it_created() {
        assert!(may_change(true, 7, &[3, 7]));
        assert!(!may_change(true, 8, &[3, 7]), "a desktop of the user");
        assert!(!may_change(true, 7, &[]), "an unreadable list protects everything");
        assert!(!may_change(true, 0, &[0]), "an unknown desktop");
        assert!(may_change(false, 8, &[]), "daily use");
    }

    #[test]
    fn a_folder_already_in_use_never_becomes_a_test_folder() {
        let dir = env::temp_dir().join(format!("tabspace-isolation-{}", std::process::id()));
        let real = dir.join("real");
        fs::create_dir_all(&real).expect("temporary folder");
        fs::write(real.join("groups.txt"), "tabspace-groups 1\n").expect("temporary file");
        assert!(prepare(&real).is_err());
        assert!(!real.join(MARKER).exists());
        let fresh = dir.join("fresh");
        prepare(&fresh).expect("empty folder");
        fs::write(fresh.join("groups.txt"), "").expect("temporary file");
        prepare(&fresh).expect("test folder used again");
        fs::remove_dir_all(dir).expect("temporary folder removed");
    }
}
