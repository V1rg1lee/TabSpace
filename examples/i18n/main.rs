//! Follows the translations: which text was translated, from which English text, and which one must be read again.
//!
//! `cargo run --example i18n -- help`. It is a tool for contributors, never part of a release. See `TRANSLATING.md`.

mod tool;

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(|| PathBuf::from("."), PathBuf::from);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (code, said) = tool::run(&root, &args.iter().map(String::as_str).collect::<Vec<_>>());
    // A reader that closes early, such as `head`, is not a mistake.
    let _ = std::io::stdout().write_all(said.as_bytes());
    ExitCode::from(code)
}
