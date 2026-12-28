//! The language files that are on this computer.
//!
//! They are data: nothing in them is run, opened or used as a path. A file that is too large, that is not UTF-8 or whose
//! head is wrong is listed with the reason, and never used.

use crate::model::settings::Settings;
use crate::model::text::{self, Catalog, Report};
use crate::recovery::journal::state_dir;
use std::fs;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};

/// End of the name of a language file.
pub const EXTENSION: &str = "lang";
/// Files looked at in one folder: far more than there are languages.
const MOST: usize = 200;
/// Follows the language of Windows.
pub const SYSTEM: &str = "system";
pub const ENGLISH: &str = "en";

/// A file that was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Name of the file without its extension: the code of the language.
    pub code: String,
    pub path: PathBuf,
    pub read: Result<(Catalog, Report), String>,
}

/// Where languages are looked for. The first one wins: a file put in the state folder outlives an update of the program.
pub fn folders() -> [PathBuf; 2] {
    let program = std::env::current_exe().unwrap_or_default();
    [state_dir().join("locales"), program.parent().unwrap_or(Path::new(".")).join("locales")]
}

/// Reads one file against the reference.
pub fn read(path: &Path) -> Result<(Catalog, Report), String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?;
    if !size.is_file() || size.len() > text::LARGEST as u64 {
        return Err(format!("it is not a file of at most {} KB", text::LARGEST / 1024));
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let content = String::from_utf8(bytes).map_err(|e| {
        let line = 1 + e.as_bytes()[..e.utf8_error().valid_up_to()].iter().filter(|b| **b == b'\n').count();
        format!("line {line} is not UTF-8: save the file in this encoding")
    })?;
    let (catalog, report) = text::read(&content, text::english())?;
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    if name != catalog.head.code {
        return Err(format!("the file is named {name}, but says `@code = {}`", catalog.head.code));
    }
    Ok((catalog, report))
}

/// Path of the file of a language, if there is one.
fn path_of(code: &str) -> Option<PathBuf> {
    if !text::is_code(code) || code == ENGLISH {
        return None;
    }
    folders().into_iter().map(|f| f.join(format!("{code}.{EXTENSION}"))).find(|p| p.is_file())
}

/// Codes of the files that are there, sorted.
fn codes() -> Vec<String> {
    let mut all: Vec<String> = folders()
        .iter()
        .filter_map(|f| fs::read_dir(f).ok())
        .flat_map(|d| d.flatten().take(MOST))
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|p| p.file_stem()?.to_str().map(str::to_owned))
        .filter(|c| text::is_code(c) && c != ENGLISH)
        .collect();
    all.sort();
    all.dedup();
    all
}

/// Every language file, English apart.
pub fn all() -> Vec<Found> {
    codes().into_iter().filter_map(|code| path_of(&code).map(|path| Found { read: read(&path), code, path })).collect()
}

/// Languages of Windows for this user, the preferred one first: `fr-BE`, `en-US`.
fn of_windows() -> Vec<String> {
    let (mut count, mut size) = (0, 0);
    // SAFETY: a null buffer with a size of zero asks for the size.
    let ok = unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size) };
    if ok == 0 || size == 0 {
        return Vec::new();
    }
    let mut names = vec![0_u16; size as usize];
    // SAFETY: the buffer has the size that Windows just gave.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut size) } == 0 {
        return Vec::new();
    }
    names.split(|c| *c == 0).filter(|n| !n.is_empty()).map(String::from_utf16_lossy).collect()
}

/// The file that suits Windows best: `fr-BE`, else `fr`, else another French. English stops the search.
fn suited(wanted: &[String], there: &[String]) -> Option<String> {
    for w in wanted {
        let base = w.split('-').next().unwrap_or(w);
        let same = |c: &&String| c.eq_ignore_ascii_case(w);
        let plain = |c: &&String| c.as_str() == base;
        let near = |c: &&String| c.split('-').next() == Some(base);
        if let Some(c) = there.iter().find(same).or(there.iter().find(plain)).or(there.iter().find(near)) {
            return Some(c.clone());
        }
        if base == ENGLISH {
            return None;
        }
    }
    None
}

/// Code of the language that a choice of the settings means now.
pub fn meant(choice: &str) -> String {
    if choice != SYSTEM {
        return choice.to_owned();
    }
    suited(&of_windows(), &codes()).unwrap_or_else(|| ENGLISH.to_owned())
}

/// Uses the language of the settings. An error says why the interface stays in English.
pub fn apply(choice: &str) -> Result<(), String> {
    let code = meant(choice);
    if code == ENGLISH {
        text::speak(None);
        return Ok(());
    }
    let read = path_of(&code).ok_or_else(|| "there is no file for it".to_owned()).and_then(|p| read(&p));
    match read {
        Ok((catalog, _)) => {
            text::speak(Some(catalog));
            Ok(())
        }
        Err(why) => {
            text::speak(None);
            Err(format!("language {code}: {why}"))
        }
    }
}

/// For the programs that only answer in a console: the language of the settings, English if there is any doubt.
pub fn apply_settings() {
    if let Ok(text) = fs::read_to_string(super::persist::settings_path()) {
        let _ = apply(&Settings::parse(&text).language);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_of_windows_finds_the_nearest_file() {
        let list = |all: &[&str]| all.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let there = list(&["de", "fr", "pt-BR"]);
        let suits = |wanted: &[&str]| suited(&list(wanted), &there);
        assert_eq!(suits(&["fr-BE", "en-US"]).as_deref(), Some("fr"));
        assert_eq!(suits(&["pt-PT"]).as_deref(), Some("pt-BR"));
        assert_eq!(suits(&["nl-BE", "de-DE"]).as_deref(), Some("de"));
        // Who prefers English to French gets English.
        assert_eq!(suits(&["en-GB", "fr-FR"]), None);
        assert_eq!(suits(&["ja"]), None);
    }
}
