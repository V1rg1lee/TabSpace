//! Récupération : journal écrit avant toute modification, remise en place après un arrêt anormal.

pub mod journal;

use crate::platform::window::{self as win, Win};
use crate::spaces::Helper;
use journal::Journal;

/// Rend chaque fenêtre à sa place et à son état d'origine, puis à son bureau virtuel.
///
/// L'ordre compte : la première partie n'emploie que des appels documentés et réussit même si
/// l'Explorateur est arrêté.
pub fn recover(journal: &Journal) -> usize {
    let n = win::restore_all(&journal.entries);
    if !journal.desktops.is_empty() {
        let moved: Vec<(Win, u128)> =
            journal.entries.iter().filter(|e| e.desktop != 0 && e.win.exists()).map(|e| (e.win, e.desktop)).collect();
        if !moved.is_empty() {
            Helper::send(&moved);
        }
        Helper::remove(&journal.desktops, moved.first().map_or(0, |m| m.1));
    }
    n
}
