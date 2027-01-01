//! Diagnostic log: the life of grouped windows, to explain a disappearance afterwards.
//!
//! No window title. One rare event per line, never the moves. Bounded size.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

/// Beyond this, the file becomes `diagnostic.1.log` and a new one starts.
const LIMIT: u64 = 256 * 1024;

#[derive(Debug, Clone)]
pub struct Diary(PathBuf);

impl Diary {
    pub fn new(dir: PathBuf) -> Self {
        Self(dir.join("diagnostic.log"))
    }
    /// Nothing was ever written: TabSpace starts in this folder for the first time.
    pub fn is_new(&self) -> bool {
        !self.0.exists() && !self.0.with_extension("1.log").exists()
    }
    /// Adds a line. A failure is ignored: diagnostics must never get in the way of the windows.
    pub fn note(&self, text: &str) {
        if fs::metadata(&self.0).is_ok_and(|m| m.len() > LIMIT) {
            let _ = fs::rename(&self.0, self.0.with_extension("1.log"));
        }
        if let Some(dir) = self.0.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let mut t = SYSTEMTIME::default();
        // SAFETY: `t` is valid for writing.
        unsafe { GetLocalTime(&mut t) };
        let line = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} [{}] {text}\n",
            t.wYear,
            t.wMonth,
            t.wDay,
            t.wHour,
            t.wMinute,
            t.wSecond,
            t.wMilliseconds,
            std::process::id()
        );
        // A single write per line: the guardian and the program may write at the same time.
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.0) {
            let _ = f.write_all(line.as_bytes());
        }
    }
}
