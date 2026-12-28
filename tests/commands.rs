//! The reference of the commands says what the program really has.
//!
//! After a change of the registry: `$env:UPDATE_DOCS = 1; cargo test --test commands`.

use std::fmt::Write as _;
use std::{env, fs};
use tabspace::model::command::{ALL, Care, Category, Needs, Takes};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/COMMANDS.md");
const FROM: &str = "<!-- commands: written by tests/commands.rs -->\n";
const TO: &str = "<!-- end of the commands -->";

fn table() -> String {
    let mut out = String::new();
    for category in Category::ALL {
        let _ = write!(
            out,
            "\n### {}\n\n| Command | What it does | Given | Needs | Keys |\n|---|---|---|---|---|\n",
            category.title()
        );
        for c in ALL.iter().filter(|c| c.category == category) {
            let given = match c.takes {
                Takes::Word(all) => all.iter().map(|w| format!("`{}`", w.0)).collect::<Vec<_>>().join(", "),
                other => other.title().to_owned(),
            };
            let needs = match c.needs {
                Needs::Nothing => "",
                Needs::Group => "a group in front",
                Needs::ChosenTabs => "chosen tabs",
                Needs::Spaces => "virtual desktops",
                Needs::GroupAndSpaces => "a group in front, virtual desktops",
            };
            let yes = if c.care == Care::Deliberate { ". Asks for `--yes`" } else { "" };
            let keys = if c.shortcut == "none" { String::new() } else { format!("`{}`", c.shortcut) };
            let about = c.about().trim_end_matches('.');
            let about = if about.is_empty() { String::new() } else { format!(". {about}") };
            let title = c.title().trim_end_matches('\u{2026}');
            let _ = writeln!(out, "| `{}` | {title}{about}{yes} | {given} | {needs} | {keys} |", c.name);
        }
    }
    out + "\n"
}

#[test]
fn reference_is_up_to_date() {
    let text = fs::read_to_string(FILE).expect("docs/COMMANDS.md is there").replace("\r\n", "\n");
    let (head, rest) = text.split_once(FROM).expect("the mark where the commands start");
    let (old, tail) = rest.split_once(TO).expect("the mark where the commands end");
    let new = table();
    if env::var_os("UPDATE_DOCS").is_some() {
        fs::write(FILE, format!("{head}{FROM}{new}{TO}{tail}")).expect("docs/COMMANDS.md can be written");
        return;
    }
    assert!(old == new, "docs/COMMANDS.md is out of date: run this test with UPDATE_DOCS=1");
}
