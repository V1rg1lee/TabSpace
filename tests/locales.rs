//! The language files, and what the program asks of them.
//!
//! `cargo test --test locales` is what the checks of a pull request run on every file of `locales`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use tabspace::model::command::{ALL, Takes};
use tabspace::model::text::{self, ENGLISH};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn files(dir: &Path, end: &str, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("a folder of the project").flatten() {
        let p = e.path();
        if p.is_dir() && !p.ends_with("bench") {
            files(&p, end, out);
        } else if p.extension().is_some_and(|x| x == end) {
            out.push(p);
        }
    }
}

/// The source without its tests.
fn source() -> Vec<(PathBuf, String)> {
    let mut all = Vec::new();
    files(&root().join("src"), "rs", &mut all);
    all.into_iter()
        .map(|p| {
            let text = fs::read_to_string(&p).expect("a source file").replace("\r\n", "\n");
            let end = text.find("#[cfg(test)]\nmod tests").unwrap_or(text.len());
            // Comments may show how a text is asked for.
            let code = text[..end].lines().filter(|l| !l.trim_start().starts_with("//"));
            (p, code.collect::<Vec<_>>().join("\n"))
        })
        .collect()
}

/// Names given to a text: `tr!("key", name = value, other = f(a, b))` gives `name` and `other`.
fn given(after: &str) -> BTreeSet<String> {
    let (mut depth, mut part, mut all, mut quoted) = (0, String::new(), Vec::new(), false);
    let mut chars = after.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted => _ = chars.next(),
            '"' => quoted = !quoted,
            _ if quoted => {}
            ')' | ']' | '}' if depth == 0 => break,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => all.push(std::mem::take(&mut part)),
            _ => {}
        }
        if !quoted && depth == 0 && c != ',' {
            part.push(c);
        }
    }
    all.push(part);
    all.iter()
        .filter_map(|p| p.split_once('='))
        .map(|p| p.0.trim().to_owned())
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .collect()
}

fn places(text: &str) -> BTreeSet<String> {
    text.split('{').skip(1).filter_map(|p| p.split_once('}')).map(|p| p.0.to_owned()).collect()
}

fn reference() -> BTreeMap<String, String> {
    text::english().entries().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
}

#[test]
fn the_reference_has_no_flaw() {
    let wrong = text::check_english(ENGLISH);
    assert!(wrong.is_empty(), "{}", wrong.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"));
}

#[test]
fn every_text_asked_for_exists_and_gets_its_values() {
    let all = reference();
    let mut wrong = Vec::new();
    for (path, text) in source() {
        for (call, counted) in [("tr!(", false), ("trn!(", true)] {
            for (i, _) in text.match_indices(call) {
                if text[..i].ends_with(|c: char| c.is_alphanumeric()) {
                    continue;
                }
                let Some(rest) = text[i + call.len()..].trim_start().strip_prefix('"') else { continue };
                let Some((key, after)) = rest.split_once('"') else { continue };
                let entry = if counted { format!("{key}[other]") } else { key.to_owned() };
                let Some(english) = all.get(&entry) else {
                    wrong.push(format!("{}: {entry} does not exist", path.display()));
                    continue;
                };
                let mut has = given(after);
                has.extend(counted.then(|| "n".to_owned()));
                let wants = places(english);
                if has != wants && !(counted && has.is_superset(&wants)) {
                    wrong.push(format!("{}: {key} wants {wants:?}, is given {has:?}", path.display()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_text_of_the_reference_is_used() {
    let source: String = source().into_iter().map(|s| s.1).collect();
    let mut families: Vec<String> =
        source.split("text::of(\"").skip(1).filter_map(|s| s.split_once('"')).map(|s| s.0.to_owned() + ".").collect();
    families.push("command.".into());
    let words: BTreeSet<&str> = source.split('"').collect();
    let unused: BTreeSet<String> = reference()
        .into_keys()
        .map(|k| k.split('[').next().unwrap_or_default().to_owned())
        .filter(|k| !families.iter().any(|f| k.starts_with(f)) && !words.contains(k.as_str()))
        .collect();
    assert!(unused.is_empty(), "never shown: {}", unused.into_iter().collect::<Vec<_>>().join(", "));
}

#[test]
fn every_command_and_choice_has_its_texts() {
    let all = reference();
    let mut wrong = Vec::new();
    let mut known = BTreeSet::new();
    for c in ALL {
        known.insert(format!("command.{}", c.name));
        for what in ["title", "about"] {
            if !all.contains_key(&c.text_key(what)) {
                wrong.push(c.text_key(what));
            }
        }
        if let Takes::Word(words) = c.takes {
            wrong.extend(words.iter().filter(|w| !all.contains_key(w.1)).map(|w| w.1.to_owned()));
        }
        if c.takes != Takes::Nothing {
            let kind = c.takes.kind();
            for family in ["target", "choose.which", "choose.first", "shortcuts.for-one", "shortcuts.asks-which"] {
                let key = format!("{family}.{kind}");
                if !all.contains_key(&key) {
                    wrong.push(key);
                }
            }
        }
    }
    let command =
        |k: &str| k.strip_suffix(".title").or(k.strip_suffix(".about")).or(k.strip_suffix(".words")).map(str::to_owned);
    let gone =
        all.keys().filter(|k| k.starts_with("command.")).filter(|k| command(k).is_none_or(|c| !known.contains(&c)));
    wrong.extend(gone.map(|k| format!("{k} is about no command")));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A draft may lack texts. A file that says it is complete may not. None may have a wrong line.
#[test]
fn every_language_of_the_project_is_ready_for_what_it_says() {
    let mut all = Vec::new();
    files(&root().join("locales"), "lang", &mut all);
    assert!(all.iter().any(|p| p.ends_with("en.lang")));
    let mut wrong = Vec::new();
    for p in all.iter().filter(|p| !p.ends_with("en.lang")) {
        let name = p.file_name().and_then(|n| n.to_str()).expect("a plain name");
        match tabspace::app::locales::read(p) {
            Err(why) => wrong.push(format!("{name}: {why}")),
            Ok((c, r)) => {
                println!("{name}: {} of {} texts, {} %", r.done, r.all, r.percent());
                wrong.extend(r.wrong.iter().map(|f| format!("{name}: {f}")));
                if c.head.complete {
                    wrong.extend(r.missing.iter().map(|k| format!("{name}: {k} is missing in a complete file")));
                }
            }
        }
        if name.starts_with("qps") {
            wrong.push(format!("{name}: the language of the tests is never delivered"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Links between the documents lead to a file, translated guides included.
#[test]
fn no_link_of_the_documents_is_broken() {
    let mut all: Vec<PathBuf> = fs::read_dir(root())
        .expect("the project")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    files(&root().join("docs"), "md", &mut all);
    let mut wrong = Vec::new();
    for p in all {
        let text = fs::read_to_string(&p).expect("a document");
        for (_, rest) in text.match_indices("](").map(|(i, _)| (i, &text[i + 2..])) {
            let Some((link, _)) = rest.split_once(')') else { continue };
            let link = link.split('#').next().unwrap_or_default();
            if link.is_empty() || link.contains("://") || link.contains(' ') || link.starts_with("mailto:") {
                continue;
            }
            if !p.parent().is_some_and(|d| d.join(link).exists()) {
                wrong.push(format!("{}: {link}", p.strip_prefix(root()).unwrap_or(&p).display()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
