//! Keeps the tests away from the TabSpace in daily use.
//!
//! A test instance (`TABSPACE_INSTANCE` is set) stops at once unless its state folder carries a marker, which only the
//! bench writes and only in an empty folder. It groups nothing but test windows. Both rules live in the program
//! itself: a mistake in a test script cannot get around them.

use crate::platform::window::Win;
use crate::recovery::journal::state_dir;
use std::path::Path;
use std::{env, fs, io};

/// File that tells the state folder of a test from a real one.
const MARKER: &str = "test-state";
/// Exit code of a test instance that refuses to start.
pub const REFUSED: i32 = 5;
/// Classes of the windows opened by the bench start like this.
pub const TEST_CLASS: &str = "TabSpaceTest";
/// Numbers of real windows opened on purpose for a test, separated by spaces.
pub const GUESTS: &str = "TABSPACE_TEST_WINDOWS";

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

fn accepts(test: bool, class: &str, number: isize, guests: &str) -> bool {
    !test || class.starts_with(TEST_CLASS) || guests.split_whitespace().any(|g| g.parse() == Ok(number))
}

/// True if this instance may touch the window: always in daily use, only test windows in a test.
pub fn may_touch(w: Win) -> bool {
    accepts(is_test(), &w.class(), w.0, &env::var(GUESTS).unwrap_or_default())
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
