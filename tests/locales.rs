//! The language files, and what the program asks of them.
//!
//! `cargo test --test locales` is what the checks of a pull request run on every file of `locales`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use tabspace::model::command::{ALL, Takes};
use tabspace::model::settings::Settings;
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

/// Every document of the project: those of the root, and all of `docs`.
fn documents() -> Vec<(String, String)> {
    let mut all: Vec<PathBuf> = fs::read_dir(root())
        .expect("the project")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    files(&root().join("docs"), "md", &mut all);
    all.into_iter()
        .map(|p| {
            let name = p.strip_prefix(root()).expect("inside the project").to_string_lossy().replace('\\', "/");
            (name, fs::read_to_string(&p).expect("a document").replace("\r\n", "\n"))
        })
        .collect()
}

/// What GitHub makes of a heading, for the part of a link after `#`.
fn anchor(heading: &str) -> String {
    let mut plain = String::new();
    let mut rest = heading;
    // Of a link, only its words count.
    while let Some((before, after)) = rest.split_once("](") {
        plain.push_str(before);
        rest = after.split_once(')').map_or("", |p| p.1);
    }
    plain.push_str(rest);
    plain
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn anchors(text: &str) -> BTreeSet<String> {
    let mut code = false;
    let mut all = BTreeSet::new();
    for l in text.lines() {
        if l.trim_start().starts_with("```") {
            code = !code;
        } else if !code && l.starts_with('#') {
            let name = anchor(l.trim_start_matches('#'));
            let again = (1..).map(|n| format!("{name}-{n}")).find(|n| !all.contains(n)).filter(|_| all.contains(&name));
            all.insert(again.unwrap_or(name));
        }
    }
    all
}

#[test]
fn headings_become_the_anchors_of_github() {
    assert_eq!(anchor(" What was tried"), "what-was-tried");
    assert_eq!(anchor(" `Alt+Tab`, if you want it"), "alttab-if-you-want-it");
    assert_eq!(anchor(" 0.5.1: Tab (done)"), "051-tab-done");
    assert_eq!(anchor(" Démarrage rapide"), "démarrage-rapide");
    assert_eq!(anchor(" See [the guide](a.md) now"), "see-the-guide-now");
    let twice = anchors("# A\n## B\n```\n# no\n```\n## B\n");
    assert_eq!(twice.into_iter().collect::<Vec<_>>(), ["a", "b", "b-1"]);
}

/// Links between the documents lead to a file, and to a heading that it has. Translated guides included.
#[test]
fn no_link_of_the_documents_is_broken() {
    let mut wrong = Vec::new();
    for (name, text) in documents() {
        let here = root().join(&name);
        // What is between backquotes is an example.
        let text: String = text.split('`').step_by(2).collect();
        let links = text.split("](").skip(1).filter_map(|r| r.split_once(')')).map(|p| p.0);
        let html = ["href=\"", "src=\""]
            .into_iter()
            .flat_map(|a| text.split(a).skip(1))
            .filter_map(|r| r.split_once('"'))
            .map(|p| p.0);
        for link in links.chain(html) {
            if link.contains("://") || link.contains(' ') || link.starts_with("mailto:") {
                continue;
            }
            let (file, part) = link.split_once('#').unwrap_or((link, ""));
            let target = if file.is_empty() { here.clone() } else { here.parent().expect("a folder").join(file) };
            if !target.exists() {
                wrong.push(format!("{name}: {link}"));
            } else if !part.is_empty() && target.extension().is_some_and(|e| e == "md") {
                let there = fs::read_to_string(&target).expect("a document");
                if !anchors(&there).contains(part) {
                    wrong.push(format!("{name}: {link}, no such heading"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The two tables of `docs/i18n/MANIFEST.md`: what is translated, and what is not (a folder ends with `/`).
fn manifest() -> (BTreeSet<String>, BTreeSet<String>) {
    let text = fs::read_to_string(root().join("docs/i18n/MANIFEST.md")).expect("the list of what to translate");
    let (first, rest) = text.split_once("## Only in English").expect("two tables");
    let second = rest.split("\n## ").next().unwrap_or_default();
    let cells = |part: &str| -> BTreeSet<String> {
        let rows = part.lines().filter(|l| l.starts_with("| `")).filter_map(|l| l.split('|').nth(1));
        rows.flat_map(|c| c.split('`').skip(1).step_by(2).map(str::to_owned).collect::<Vec<_>>()).collect()
    };
    (cells(first), cells(second))
}

/// What git calls this version of a document, whatever the ends of its lines here.
fn version(document: &str) -> Option<String> {
    let out =
        std::process::Command::new("git").current_dir(root()).args(["hash-object", "--", document]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The English document and the version that the first line of a translated page names.
fn origin(text: &str) -> Option<(&str, &str)> {
    let line = text.lines().next()?.strip_prefix("<!-- Translation of ")?;
    let (document, rest) = line.split_once(", version ")?;
    let version = rest.strip_suffix(". The English page prevails. -->")?;
    (version.len() >= 7 && version.chars().all(|c| c.is_ascii_hexdigit())).then_some((document, version))
}

/// A page that is behind is only reported: a correction of the English text must not wait for eight languages.
#[test]
fn translated_pages_say_which_english_text_they_follow() {
    let (translated, english) = manifest();
    let mut wrong = Vec::new();
    for name in translated.iter().chain(&english).filter(|n| !root().join(n).exists()) {
        wrong.push(format!("docs/i18n/MANIFEST.md: {name} does not exist"));
    }
    let readme = fs::read_to_string(root().join("README.md")).expect("the README");
    for (name, text) in documents() {
        let page = name.strip_prefix("docs/i18n/").and_then(|p| p.split_once('/'));
        let Some((code, page)) = page else {
            if !translated.contains(&name)
                && !english.iter().any(|e| *e == name || e.ends_with('/') && name.starts_with(e))
            {
                wrong.push(format!("{name} is not in docs/i18n/MANIFEST.md"));
            }
            continue;
        };
        let source = if page == "README.md" { page.to_owned() } else { format!("docs/{page}") };
        if !translated.contains(&source) {
            wrong.push(format!("{name}: {source} is not a document to translate"));
        }
        match origin(&text) {
            Some((of, from)) if of == source => match version(of) {
                Some(now) if now.starts_with(from) => println!("{name}: up to date"),
                Some(now) => println!("{name}: behind {of}, now {}. See: git diff {from} HEAD:{of}", &now[..12]),
                None => println!("{name}: git did not answer"),
            },
            _ => wrong.push(format!(
                "{name}: the first line must be <!-- Translation of {source}, version …. The English page prevails. -->"
            )),
        }
        if !root().join(format!("locales/{code}.lang")).exists() {
            wrong.push(format!("{name}: there is no locales/{code}.lang"));
        }
        if page == "README.md" && !readme.contains(&name) {
            wrong.push(format!("{name} is not linked from README.md"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The texts of a file of `installer/languages` made for TabSpace, by name.
fn installer_texts(name: &str) -> BTreeMap<String, String> {
    let text = fs::read_to_string(root().join("installer/languages").join(name)).expect("UTF-8");
    let (_, texts) = text.split_once("[CustomMessages]").expect("the part [CustomMessages]");
    let lines = texts.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';'));
    lines.filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
}

/// `%1`, `%2`: what the installer puts in a text.
fn marks(text: &str) -> BTreeSet<char> {
    text.split('%').skip(1).filter_map(|p| p.chars().next()).filter(char::is_ascii_digit).collect()
}

#[test]
fn the_installer_speaks_every_complete_language() {
    let script = fs::read_to_string(root().join("installer/tabspace.iss")).expect("the script of the installer");
    let english = installer_texts("en.isl");
    let mut wrong = Vec::new();
    for key in english.keys().filter(|k| !script.contains(&format!("'{k}'")) && !script.contains(&format!("cm:{k}}}")))
    {
        wrong.push(format!("en.isl: {key} is not used by the installer"));
    }
    let mut all = Vec::new();
    files(&root().join("installer/languages"), "isl", &mut all);
    let names: BTreeSet<String> = all.iter().filter_map(|p| Some(p.file_name()?.to_str()?.to_owned())).collect();
    // This one comes from the authors of Inno Setup, whose compiler checks it.
    for name in names.iter().filter(|n| *n != "ChineseSimplified.isl") {
        let code = name.trim_end_matches(".isl");
        if !script.contains(&format!("Lang(\"{code}\"")) {
            wrong.push(format!("{name}: tabspace.iss does not know this language"));
        }
        if !root().join(format!("locales/{code}.lang")).exists() {
            wrong.push(format!("{name}: there is no locales/{code}.lang"));
        }
        let texts = installer_texts(name);
        for (key, reference) in &english {
            match texts.get(key) {
                None => wrong.push(format!("{name}: {key} is missing")),
                Some(t) if t.is_empty() => wrong.push(format!("{name}: {key} is empty")),
                Some(t) if marks(t) != marks(reference) => wrong.push(format!("{name}: {key} must keep %1")),
                _ => {}
            }
        }
        wrong.extend(texts.keys().filter(|k| !english.contains_key(*k)).map(|k| format!("{name}: {k} is not known")));
        println!("{name}: {} of {} texts", texts.len(), english.len());
    }
    let mut languages = Vec::new();
    files(&root().join("locales"), "lang", &mut languages);
    for p in languages {
        let complete = fs::read_to_string(&p).is_ok_and(|t| t.lines().any(|l| l == "@state = complete"));
        let code = p.file_stem().and_then(|s| s.to_str()).expect("a plain name");
        if complete && !names.contains(&format!("{code}.isl")) {
            wrong.push(format!("{code} is complete, but installer/languages/{code}.isl is missing"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The installer finds TabSpace by these names, and writes its first settings: both must stay those of the program.
#[test]
fn the_installer_and_the_program_agree() {
    let script = fs::read_to_string(root().join("installer/tabspace.iss")).expect("the script of the installer");
    let read = |p: &str| fs::read_to_string(root().join(p)).expect("a source file");
    for (constant, file) in [
        ("TabSpaceControl", "src/app/mod.rs"),
        ("TabSpaceUnique", "src/main.rs"),
        ("journal.txt", "src/recovery/journal.rs"),
    ] {
        assert!(script.contains(constant) && read(file).contains(constant), "{constant}");
    }
    // Windows knows the installed version by it: another one would install a second TabSpace beside the first.
    assert_eq!(script.matches("{8E0C6A52-6B1D-4D0B-9C57-1F6B2C7D9A34}").count(), 2);
    let written: Vec<&str> =
        script.split("Lines + '").skip(1).filter_map(|p| p.split_once('\'')).map(|p| p.0).collect();
    assert_eq!(written, ["language = ", "alt-tab = yes", "taskbar-groups = yes", "screen-spaces = yes"]);
    let s = Settings::parse(&written.join("\n").replace("language = ", "language = pt-BR"));
    assert!(s.alt_tab && s.taskbar && s.screens.on);
    assert_eq!(s.to_text(), Settings::parse(&s.to_text()).to_text());
    assert!(s.to_text().contains("language = pt-BR"));
}
