//! TabSpace: workspace manager for Windows, based on universal tabs.
//!
//! See `ARCHITECTURE.md`. Dependencies always point down: `app` → `recovery`, `spaces` → `platform` →
//! `model`.

/// `tr!("tabs.none")` gives a `&'static str`; `tr!("tabs.of", name = x)` a `String`.
#[macro_export]
macro_rules! tr {
    ($key:literal) => { $crate::model::text::text($key) };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::model::text::filled($key, &[$((stringify!($name), &$value as &dyn ::std::fmt::Display)),+])
    };
}

/// `trn!("tabs.close-many", n)`: a text that depends on a number.
#[macro_export]
macro_rules! trn {
    ($key:literal, $n:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::model::text::counted($key, $n, &[$((stringify!($name), &$value as &dyn ::std::fmt::Display)),*])
    };
}

pub mod app;
#[forbid(unsafe_code)]
pub mod model;
pub mod platform;
pub mod recovery;
pub mod spaces;
