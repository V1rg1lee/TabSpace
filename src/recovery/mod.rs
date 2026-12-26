//! Récupération : journal écrit avant toute modification, remise en place après un arrêt anormal.

pub mod diary;
pub mod journal;

use crate::platform::window::{self as win, Win};
use crate::spaces::Helper;
use diary::Diary;
use journal::{Journal, journal_path, state_dir};

/// Rend chaque fenêtre à sa place et à son état d'origine, puis à son bureau virtuel.
///
/// L'ordre compte : la première partie n'emploie que des appels documentés et réussit même si
/// l'Explorateur est arrêté.
pub fn recover(journal: &Journal, diary: &Diary) -> usize {
    let n = win::restore_all(&journal.entries);
    if !journal.entries.is_empty() {
        diary.note(&format!("{n} fenêtre(s) rendue(s) sur {}", journal.entries.len()));
    }
    if !journal.desktops.is_empty() {
        let moved: Vec<(Win, u128)> =
            journal.entries.iter().filter(|e| e.desktop != 0 && e.win.exists()).map(|e| (e.win, e.desktop)).collect();
        if !moved.is_empty() && !Helper::send(&moved) {
            diary.note("bureaux virtuels : des fenêtres n'ont pas pu être ramenées");
        }
        if !Helper::remove(&journal.desktops, moved.first().map_or(0, |m| m.1)) {
            diary.note("bureaux virtuels : un bureau créé par TabSpace n'a pas pu être supprimé");
        }
    }
    n
}

/// Rejoue le journal laissé par une fin anormale. Renvoie le nombre de fenêtres rendues.
///
/// `written_by` limite au journal d'un programme précis : un gardien en retard ne doit pas défaire
/// les groupes d'un TabSpace relancé entre-temps.
pub fn replay(written_by: Option<u32>) -> usize {
    let diary = Diary::new(state_dir());
    let Some(j) = Journal::load(&journal_path()) else { return 0 };
    if written_by.is_some() && j.owner.map(|o| o.0) != written_by {
        diary.note("journal d'un autre lancement : laissé tel quel");
        return 0;
    }
    diary.note("fin anormale détectée, remise en place des fenêtres");
    let n = recover(&j, &diary);
    // En cas d'échec le journal sera rejoué au prochain lancement, sans danger.
    if let Err(e) = Journal::default().save(&journal_path()) {
        diary.note(&format!("journal de récupération impossible à effacer : {e}"));
    }
    n
}
