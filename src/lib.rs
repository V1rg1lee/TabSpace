//! TabSpace : gestionnaire d'espaces de travail pour Windows, à base d'onglets universels.
//!
//! Voir `ARCHITECTURE.md`. Les dépendances vont toujours vers le bas :
//! `app` → `recovery`, `spaces` → `platform` → `model`.

pub mod app;
pub mod model;
pub mod platform;
pub mod recovery;
pub mod spaces;
