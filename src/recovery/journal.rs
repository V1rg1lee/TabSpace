//! Journal de récupération : l'état d'origine de chaque fenêtre, écrit avant toute modification.
//!
//! Aucun titre de fenêtre n'y figure. Le fichier est remplacé de façon atomique.

use crate::model::geom::Rect;
use crate::platform::window::Win;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// État d'affichage d'origine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Normal,
    Maximized,
    Minimized,
}

/// Fenêtre telle qu'elle était avant son entrée dans un groupe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub win: Win,
    pub pid: u32,
    /// Date de création du processus : évite de toucher une fenêtre qui aurait réutilisé l'identifiant.
    pub born: u64,
    pub show: Show,
    /// Position réelle au moment de l'entrée.
    pub rect: Rect,
    /// Position « normale » mémorisée par Windows (coordonnées de zone de travail).
    pub normal: Rect,
    /// Bureau virtuel d'origine, 0 si la fenêtre n'a pas été déplacée vers un autre.
    pub desktop: u128,
}

/// Contenu complet du journal.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Journal {
    /// Programme qui a écrit ce journal (numéro et date de création). Un gardien en retard ne doit pas
    /// rejouer le journal du lancement suivant.
    pub owner: Option<(u32, u64)>,
    pub entries: Vec<Entry>,
    /// Bureaux virtuels créés par le prototype.
    pub desktops: Vec<u128>,
}

/// Dossier d'état : `TABSPACE_DIR`, sinon `etat` à côté de l'exécutable.
pub fn state_dir() -> PathBuf {
    env::var_os("TABSPACE_DIR").map(PathBuf::from).unwrap_or_else(|| {
        let exe = env::current_exe().unwrap_or_default();
        exe.parent().unwrap_or(Path::new(".")).join("etat")
    })
}

pub fn journal_path() -> PathBuf {
    state_dir().join("journal.txt")
}

impl Journal {
    pub fn to_text(&self) -> String {
        let mut s = String::from("tabspace-journal 1\n");
        if let Some((pid, born)) = self.owner {
            s += &format!("p {pid} {born}\n");
        }
        for e in &self.entries {
            let show = match e.show {
                Show::Normal => 'n',
                Show::Maximized => 'x',
                Show::Minimized => 'm',
            };
            let (a, b) = (e.rect, e.normal);
            s += &format!(
                "w {} {} {} {show} {} {} {} {} {} {} {} {} {:x}\n",
                e.win.0, e.pid, e.born, a.l, a.t, a.r, a.b, b.l, b.t, b.r, b.b, e.desktop
            );
        }
        for d in &self.desktops {
            s += &format!("d {d:x}\n");
        }
        s + "fin\n"
    }

    /// Relit un journal ; les lignes abîmées sont ignorées une à une.
    pub fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            match f.as_slice() {
                ["w", rest @ ..] => out.entries.extend(parse_entry(rest)),
                ["p", pid, born] => out.owner = pid.parse().ok().zip(born.parse().ok()),
                ["d", id] => out.desktops.extend(u128::from_str_radix(id, 16)),
                _ => {}
            }
        }
        out
    }

    /// Lit le journal ; `None` s'il n'existe pas ou ne contient rien.
    pub fn load(path: &Path) -> Option<Self> {
        let j = Self::parse(&fs::read_to_string(path).ok()?);
        (!j.entries.is_empty() || !j.desktops.is_empty()).then_some(j)
    }

    /// Écrit le journal, ou le supprime s'il est vide.
    ///
    /// # Errors
    /// Toute erreur du système de fichiers. L'appelant ne doit alors modifier aucune fenêtre.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.entries.is_empty() && self.desktops.is_empty() {
            return match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.to_text())?;
        fs::rename(&tmp, path)
    }
}

fn parse_entry(f: &[&str]) -> Option<Entry> {
    let [win, pid, born, show, nums @ .., desktop] = f else { return None };
    let n: Vec<i32> = nums.iter().map(|x| x.parse()).collect::<Result<_, _>>().ok()?;
    let &[a, b, c, d, e, g, h, i] = n.as_slice() else { return None };
    Some(Entry {
        win: Win(win.parse().ok()?),
        pid: pid.parse().ok()?,
        born: born.parse().ok()?,
        show: match *show {
            "n" => Show::Normal,
            "x" => Show::Maximized,
            "m" => Show::Minimized,
            _ => return None,
        },
        rect: Rect::new(a, b, c, d),
        normal: Rect::new(e, g, h, i),
        desktop: u128::from_str_radix(desktop, 16).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Journal {
        let e = |w, show| Entry {
            win: Win(w),
            pid: 42,
            born: 133_000_000_000,
            show,
            rect: Rect::new(-1428, -1180, 492, -148),
            normal: Rect::new(1, 2, 3, 4),
            desktop: u128::MAX - 5,
        };
        Journal {
            owner: Some((4242, 133_000_000_001)),
            entries: vec![e(65_552, Show::Normal), e(7, Show::Maximized), e(9, Show::Minimized)],
            desktops: vec![0x1234_5678],
        }
    }

    #[test]
    fn text_round_trip() {
        assert_eq!(Journal::parse(&sample().to_text()), sample());
    }

    #[test]
    fn a_truncated_file_still_yields_every_complete_line() {
        let text = sample().to_text();
        for cut in 0..text.len() {
            let got = Journal::parse(&text[..cut]);
            let whole = text[..cut].lines().filter(|l| l.starts_with("w ")).count();
            assert!(got.entries.len() + 1 >= whole, "coupure à {cut}");
        }
    }

    #[test]
    fn saving_an_empty_journal_removes_the_file() {
        let p = env::temp_dir().join(format!("tabspace-test-{}.txt", std::process::id()));
        sample().save(&p).expect("écriture");
        assert_eq!(Journal::load(&p), Some(sample()));
        Journal::default().save(&p).expect("suppression");
        assert!(Journal::load(&p).is_none() && !p.exists());
    }
}
