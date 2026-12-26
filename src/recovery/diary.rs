//! Journal de diagnostic : la vie des fenêtres groupées, pour expliquer une disparition après coup.
//!
//! Aucun titre de fenêtre. Un événement rare par ligne, jamais les déplacements. Taille bornée.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use windows_sys::Win32::Foundation::SYSTEMTIME;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

/// Au-delà, le fichier devient `diagnostic.1.log` et un nouveau commence.
const LIMIT: u64 = 256 * 1024;

#[derive(Debug, Clone)]
pub struct Diary(PathBuf);

impl Diary {
    pub fn new(dir: PathBuf) -> Self {
        Self(dir.join("diagnostic.log"))
    }
    /// Ajoute une ligne. Un échec est ignoré : le diagnostic ne doit jamais gêner les fenêtres.
    pub fn note(&self, text: &str) {
        if fs::metadata(&self.0).is_ok_and(|m| m.len() > LIMIT) {
            let _ = fs::rename(&self.0, self.0.with_extension("1.log"));
        }
        if let Some(dir) = self.0.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let mut t = SYSTEMTIME::default();
        // SAFETY: `t` est valide en écriture.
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
        // Une seule écriture par ligne : le gardien et le programme peuvent écrire en même temps.
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.0) {
            let _ = f.write_all(line.as_bytes());
        }
    }
}
