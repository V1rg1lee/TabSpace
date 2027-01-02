//! Data left by version 0.1.0, whose folder, file names and settings were in French.
//!
//! Settings and groups are copied: the old folder stays usable by the old version. The recovery journal is
//! moved: it must be replayed only once.

#![forbid(unsafe_code)]

use super::diary::Diary;
use super::journal::{journal_path, state_dir};
use crate::model::{session, settings::Settings};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Window class of the control window of version 0.1.0.
pub const CONTROL_CLASS: &str = "TabSpaceControle";

const FOLDER: &str = "etat";
const SETTINGS: &str = "reglages.txt";
const GROUPS: &str = "groupes.txt";

/// Folder of version 0.1.0: `TABSPACE_DIR`, else `etat` next to the executable.
fn old_dir() -> PathBuf {
    if env::var_os("TABSPACE_DIR").is_some() { state_dir() } else { state_dir().with_file_name(FOLDER) }
}

/// Brings settings and groups to their current names. Call it once no other TabSpace runs.
pub fn adopt() {
    adopt_from(&old_dir(), &state_dir(), &Diary::new(state_dir()));
}

fn adopt_from(old: &Path, new: &Path, diary: &Diary) {
    let settings = |t: &str| Settings::parse(t).to_text();
    let groups = |t: &str| session::to_text(&session::parse(t));
    for (result, what) in [
        (convert(&old.join(SETTINGS), &new.join("settings.txt"), settings), "settings"),
        (convert(&old.join(GROUPS), &new.join("groups.txt"), groups), "groups"),
    ] {
        match result {
            Ok(true) => diary.note(&format!("{what} of version 0.1.0 adopted")),
            Ok(false) => {}
            Err(e) => diary.note(&format!("{what} of version 0.1.0 cannot be adopted: {e}")),
        }
    }
}

/// Moves a journal left by version 0.1.0 to its current place. True if it must now be replayed.
///
/// An existing journal is never replaced: replay it first.
pub(super) fn adopt_journal() -> bool {
    move_journal(&old_dir().join("journal.txt"), &journal_path())
}

fn move_journal(old: &Path, new: &Path) -> bool {
    old != new
        && old.exists()
        && !new.exists()
        && new.parent().is_some_and(|d| fs::create_dir_all(d).is_ok())
        && fs::rename(old, new).is_ok()
}

/// Writes `new` from `old` if only the old file exists. True if it did.
fn convert(old: &Path, new: &Path, text: impl Fn(&str) -> String) -> io::Result<bool> {
    if new.exists() || !old.exists() {
        return Ok(false);
    }
    let t = text(&fs::read_to_string(old)?);
    if let Some(dir) = new.parent() {
        fs::create_dir_all(dir)?;
    }
    // In one step: an interrupted copy starts again at the next launch.
    let tmp = new.with_extension("tmp");
    fs::write(&tmp, t)?;
    fs::rename(&tmp, new)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::bar::BarSize;
    use crate::model::settings::{Regroup, ThemeChoice};

    const OLD_SETTINGS: &str = "\u{feff}# Réglages de TabSpace.\ntheme = sombre\nbarre = compacte\n\
        regrouper = memes-fenetres\nraccourcis = non\nexclure = jeu.exe\nfutur = 3\n";
    const OLD_GROUPS: &str = "tabspace-groupes 1\ng\t1\t10\t20\t300\t400\nf\t11\t22\t33\tClasse\tC:\\a.exe\n\
        f\t12\t23\t34\tClasse\tC:\\b.exe\n";

    /// Empty folder, removed at the end of the test.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let d = env::temp_dir().join(format!("tabspace-legacy-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(d.join("etat")).expect("temporary folder");
            Self(d)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn settings_and_groups_of_0_1_0_are_adopted() {
        let d = Dir::new("adopt");
        let (old, new) = (d.0.join("etat"), d.0.join("state"));
        fs::write(old.join(SETTINGS), OLD_SETTINGS).expect("write");
        fs::write(old.join(GROUPS), OLD_GROUPS).expect("write");
        adopt_from(&old, &new, &Diary::new(new.clone()));

        let text = fs::read_to_string(new.join("settings.txt")).expect("settings adopted");
        let s = Settings::parse(&text);
        assert_eq!((s.theme, s.bar), (ThemeChoice::Dark, BarSize::Compact), "{text}");
        assert_eq!((s.regroup, s.hotkeys), (Regroup::SameWindows, false), "{text}");
        assert!(s.excludes("jeu.exe") && text.contains("futur = 3"), "{text}");
        for french in ["sombre", "barre", "regrouper", "raccourcis", "exclure"] {
            assert!(!text.contains(french), "{french} left in {text}");
        }
        let g = session::parse(&fs::read_to_string(new.join("groups.txt")).expect("groups adopted"));
        assert_eq!((g.len(), g[0].active, g[0].slots.len()), (1, 1, 2));
        assert_eq!(fs::read_to_string(old.join(GROUPS)).expect("kept"), OLD_GROUPS, "the old file must stay");
    }

    #[test]
    fn files_of_the_current_version_win() {
        let d = Dir::new("keep");
        let (old, new) = (d.0.join("etat"), d.0.join("state"));
        fs::create_dir_all(&new).expect("folder");
        fs::write(old.join(SETTINGS), OLD_SETTINGS).expect("write");
        fs::write(new.join("settings.txt"), "theme = light\n").expect("write");
        adopt_from(&old, &new, &Diary::new(new.clone()));
        assert_eq!(fs::read_to_string(new.join("settings.txt")).expect("read"), "theme = light\n");
    }

    #[test]
    fn old_and_new_names_can_share_a_folder() {
        let d = Dir::new("shared");
        fs::write(d.0.join(SETTINGS), OLD_SETTINGS).expect("write");
        adopt_from(&d.0, &d.0, &Diary::new(d.0.clone()));
        let text = fs::read_to_string(d.0.join("settings.txt")).expect("settings adopted");
        assert_eq!(Settings::parse(&text).theme, ThemeChoice::Dark);
    }

    #[test]
    fn an_old_journal_moves_once_and_never_replaces_a_newer_one() {
        let d = Dir::new("journal");
        let (old, new) = (d.0.join("etat/journal.txt"), d.0.join("state/journal.txt"));
        assert!(!move_journal(&old, &new), "nothing to move");
        fs::write(&old, "old").expect("write");
        assert!(move_journal(&old, &new) && !old.exists());
        fs::write(&old, "older").expect("write");
        assert!(!move_journal(&old, &new), "a journal was replaced");
        assert_eq!(fs::read_to_string(&new).expect("read"), "old");
        assert!(!move_journal(&new, &new), "same file");
    }
}
