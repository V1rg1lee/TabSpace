//! TabSpace: workspace manager for Windows, based on universal tabs.
//!
//! See `ARCHITECTURE.md`. Dependencies always point down: `app` → `recovery`, `spaces` → `platform` →
//! `model`.

pub mod app;
pub mod model;
pub mod platform;
pub mod recovery;
pub mod spaces;
