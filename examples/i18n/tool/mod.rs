//! The commands. Reading never writes: only `acknowledge` changes what is written down, for the texts it is given.

pub mod project;
pub mod sha256;

use project::{Forms, Item, Language, Page, Project, Resource, Status, fingerprint};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use tabspace::model::line::quoted;

const HELP: &str = "\
Follows the translations. Nothing but `acknowledge` writes in the project.

  status [--json]                      how many texts of each language are up to date, missing, stale…
  diff --lang fr [choice] [--json]     the texts of a language that need someone, with the English ones
  diff --lang fr [choice] --to FILE    the same as a sheet to review, for `acknowledge --from`
      choice: --status stale,untracked   --under menu.   --all (those that are up to date too)
  report [--json] [--to FILE]          the state of everything, for a person (Markdown) or for a program
  check [--release] [--github]         1 if something is wrong. --release: also if a complete language is behind
  acknowledge --lang fr --key menu.close [--key …]        these texts were read against the English of today
  acknowledge --lang fr --from FILE                       those marked [x] in the sheet were
  acknowledge --lang fr --document docs/QUICKSTART.md     this translated page was
";
/// Texts named in one warning, and rows of one table for a person.
const NAMED: usize = 8;
const ROWS: usize = 40;

type Said = Result<(u8, String), String>;

/// Runs a command on the project of this folder: the exit code, and what to print.
pub fn run(root: &Path, args: &[&str]) -> (u8, String) {
    let done = Options::read(args.get(1..).unwrap_or_default()).and_then(|o| match args.first().copied() {
        Some("status") => o.only(&["json"]).and_then(|()| status(&Project::load(root)?, &o)),
        Some("diff") => {
            o.only(&["lang", "status", "under", "all", "json", "to"]).and_then(|()| diff(&Project::load(root)?, &o))
        }
        Some("report") => o.only(&["json", "to"]).and_then(|()| report(&Project::load(root)?, &o)),
        Some("check") => o.only(&["release", "github"]).and_then(|()| Ok(check(&Project::load(root)?, &o))),
        Some("acknowledge") => {
            o.only(&["lang", "key", "from", "document"]).and_then(|()| acknowledge(Project::load(root)?, &o))
        }
        None | Some("help" | "--help" | "-h") => Ok((0, HELP.to_owned())),
        Some(other) => Err(format!("{other} is not a command: see `help`")),
    });
    done.unwrap_or_else(|why| (2, format!("{why}\n")))
}

struct Options(Vec<(String, String)>);

impl Options {
    fn read(args: &[&str]) -> Result<Self, String> {
        let (mut all, mut args) = (Vec::new(), args.iter());
        while let Some(a) = args.next() {
            let name = a.strip_prefix("--").ok_or(format!("{a} is not expected here: see `help`"))?;
            let value = match name {
                "json" | "all" | "release" | "github" => "",
                _ => args.next().ok_or(format!("--{name} needs a value"))?,
            };
            all.push((name.to_owned(), value.to_owned()));
        }
        Ok(Self(all))
    }
    fn only(&self, known: &[&str]) -> Result<(), String> {
        match self.0.iter().find(|o| !known.contains(&o.0.as_str())) {
            Some((other, _)) => Err(format!("--{other} is not an option of this command: see `help`")),
            None => Ok(()),
        }
    }
    fn all(&self, name: &str) -> Vec<&str> {
        self.0.iter().filter(|o| o.0 == name).map(|o| o.1.as_str()).collect()
    }
    fn get(&self, name: &str) -> Option<&str> {
        self.all(name).last().copied()
    }
    fn language<'a>(&self, p: &'a Project) -> Result<&'a Language, String> {
        let code = self.get("lang").ok_or("--lang is needed, such as --lang fr")?;
        p.languages.iter().find(|l| l.code == code).ok_or_else(|| format!("there is no translation in {code}"))
    }
}

/// Prints, or writes in a file. What someone wrote in a file is never replaced.
fn deliver(o: &Options, text: String) -> Said {
    let Some(file) = o.get("to") else { return Ok((0, text)) };
    if fs::metadata(file).is_ok_and(|m| m.len() > 0) {
        return Err(format!("{file} is already there: it is not replaced"));
    }
    fs::write(file, text).map_err(|e| format!("{file}: {e}"))?;
    Ok((0, format!("Written: {file}\n")))
}

fn count(l: &Language, resource: Option<Resource>, status: Status) -> usize {
    l.items.iter().filter(|i| i.status == status && resource.is_none_or(|r| r == i.resource)).count()
}

fn state(l: &Language) -> &'static str {
    if l.complete { "complete" } else { "draft" }
}

fn english(p: &Project) -> String {
    let [app, installer] = Resource::ALL.map(|r| p.english[&r].len());
    let pages = p.documents.iter().filter(|d| d.1).count();
    format!(
        "English: {app} messages of the program, {installer} of the installer, {} documents, {pages} of them first.\n",
        p.documents.len()
    )
}

/// One row for each language and resource. Pages that can come later are counted only once they exist.
fn rows(p: &Project) -> Vec<Vec<String>> {
    let mut all = Vec::new();
    for l in &p.languages {
        let mut row = |what: &str, number: &dyn Fn(Status) -> usize| {
            let mut row = vec![l.code.clone(), state(l).to_owned(), what.to_owned()];
            row.extend(Status::ALL.map(|s| number(s).to_string()));
            all.push(row);
        };
        for r in Resource::ALL {
            row(r.name(), &|s| count(l, Some(r), s));
        }
        row("documents", &|s| l.pages.iter().filter(|p| p.status == s && counts(p)).count());
    }
    all
}

fn counts(p: &Page) -> bool {
    p.required || p.status != Status::Missing
}

fn heads() -> Vec<String> {
    let mut all = vec!["language".to_owned(), "state".to_owned(), "texts".to_owned()];
    all.extend(Status::ALL.map(|s| s.name().to_owned()));
    all
}

fn status(p: &Project, o: &Options) -> Said {
    if o.get("json").is_some() {
        return Ok((0, json(p, &p.languages.iter().collect::<Vec<_>>(), &|_| false)));
    }
    let mut out = english(p);
    if p.languages.is_empty() {
        return Ok((0, out + "No translation yet.\n"));
    }
    let mut table = vec![heads()];
    table.extend(rows(p));
    let widths: Vec<usize> =
        (0..table[0].len()).map(|c| table.iter().map(|r| r[c].chars().count()).max().unwrap_or(0)).collect();
    for row in table {
        let cells: Vec<String> = row.iter().zip(&widths).map(|(c, &w)| format!("{c:<w$}")).collect();
        let _ = writeln!(out, "{}", cells.join("  ").trim_end());
    }
    Ok((0, out))
}

fn json_forms(forms: &Forms) -> String {
    match &forms[..] {
        [] => "null".into(),
        [(form, text)] if form.is_empty() => quoted(text),
        all => {
            let all: Vec<String> = all.iter().map(|(f, t)| format!("{}:{}", quoted(f), quoted(t))).collect();
            format!("{{{}}}", all.join(","))
        }
    }
}

fn json_option(text: Option<&String>) -> String {
    text.map_or("null".into(), |t| quoted(t))
}

fn json_list(all: impl Iterator<Item = String>) -> String {
    format!("[{}]", all.collect::<Vec<_>>().join(","))
}

/// One message on each line, so that a part can be read without a parser.
fn json(p: &Project, languages: &[&Language], wanted: &dyn Fn(&Item) -> bool) -> String {
    let item = |l: &Language, i: &Item| {
        format!(
            "\n{{\"language\":{},\"resource\":{},\"file\":{},\"key\":{},\"status\":{},\"english\":{},\"translation\":{},\
             \"fingerprint\":{},\"recorded\":{},\"notes\":{}}}",
            quoted(&l.code),
            quoted(i.resource.name()),
            quoted(&i.resource.file(&l.code)),
            quoted(&i.key),
            quoted(i.status.name()),
            json_forms(&i.english),
            json_forms(&i.translation),
            json_option(i.now.as_ref()),
            json_option(i.recorded.as_ref()),
            json_list(i.notes.iter().map(|n| quoted(n))),
        )
    };
    let page = |d: &Page| {
        format!(
            "\n{{\"document\":{},\"file\":{},\"required\":{},\"status\":{},\"note\":{}}}",
            quoted(&d.document),
            quoted(&d.path),
            d.required,
            quoted(d.status.name()),
            quoted(&d.note)
        )
    };
    let language = |l: &&Language| {
        let counts = |r| {
            let all = Status::ALL.map(|s| format!("{}:{}", quoted(s.name()), count(l, Some(r), s)));
            format!("{}:{{{}}}", quoted(Resource::name(r)), all.join(","))
        };
        format!(
            "\n{{\"language\":{},\"complete\":{},\"ready\":{},\"counts\":{{{}}},\"errors\":{},\"documents\":{},\"messages\":{}}}",
            quoted(&l.code),
            l.complete,
            l.complete && behind(p, l).is_empty() && errors(l).is_empty(),
            Resource::ALL.map(counts).join(","),
            json_list(l.errors.iter().map(|e| quoted(e))),
            json_list(l.pages.iter().map(page)),
            json_list(l.items.iter().filter(|i| wanted(i)).map(|i| item(l, i))),
        )
    };
    format!(
        "{{\"errors\":{},\"languages\":{}}}\n",
        json_list(p.errors.iter().map(|e| quoted(e))),
        json_list(languages.iter().map(language))
    )
}

fn shown(name: &str, forms: &Forms) -> String {
    let mut out = String::new();
    for (form, text) in forms {
        let form = if form.is_empty() { String::new() } else { format!(" [{form}]") };
        let _ = writeln!(out, "    {name}{form}: {}", text.replace('\\', "\\\\").replace('\n', "\\n"));
    }
    out
}

/// Whether only the eyes of someone are missing: the text exists, and fits the English one.
fn reviewable(i: &Item) -> bool {
    matches!(i.status, Status::Current | Status::Stale | Status::Untracked) && i.notes.is_empty()
}

fn diff(p: &Project, o: &Options) -> Said {
    let l = o.language(p)?;
    let statuses: Vec<&str> = o.all("status").iter().flat_map(|s| s.split(',')).collect();
    if let Some(other) = statuses.iter().find(|s| !Status::ALL.iter().any(|k| k.name() == **s)) {
        let all: Vec<&str> = Status::ALL.iter().map(|s| s.name()).collect();
        return Err(format!("{other} is not a status: {}", all.join(", ")));
    }
    let under = o.get("under").unwrap_or_default();
    let wanted = |i: &Item| {
        let status = if statuses.is_empty() {
            i.status != Status::Current || o.get("all").is_some()
        } else {
            statuses.contains(&i.status.name())
        };
        status && i.key.starts_with(under)
    };
    if o.get("json").is_some() {
        return deliver(o, json(p, &[l], &wanted));
    }
    let items = l.items.iter().filter(|i| wanted(i));
    if o.get("to").is_some() {
        let mut out = format!(
            "# Texts of {0} to read against the English ones. To correct one, change it in its file and make this sheet again.\n\
             # Put an x between the brackets of each text that was read and is right, then:\n\
             # cargo run --example i18n -- acknowledge --lang {0} --from <this file>\n",
            l.code
        );
        for i in items.filter(|i| reviewable(i)) {
            let now = i.now.as_deref().unwrap_or_default();
            let _ = writeln!(out, "\n[ ] {} {} {now} {}", i.resource.name(), i.key, fingerprint(&i.translation));
            out += &shown("en", &i.english);
            out += &shown(&l.code, &i.translation);
        }
        return deliver(o, out);
    }
    let mut out = String::new();
    for i in items {
        let _ = writeln!(out, "{} {}: {}", i.resource.name(), i.key, i.status.name());
        i.notes.iter().for_each(|n| _ = writeln!(out, "    {n}"));
        out += &shown("en", &i.english);
        out += &shown(&l.code, &i.translation);
        if let (Status::Stale, Some(old), Some(now)) = (i.status, &i.recorded, &i.now) {
            let _ = writeln!(out, "    made from the English text {old}, which is now {now}");
        }
    }
    if statuses.is_empty() && under.is_empty() {
        for d in l.pages.iter().filter(|d| d.status != Status::Current && counts(d)) {
            let _ = writeln!(out, "{}: {} {}", d.path, d.status.name(), d.note);
            if d.status == Status::Stale {
                let _ = writeln!(out, "    {}", p.changes(d));
            }
        }
    }
    l.errors.iter().for_each(|e| _ = writeln!(out, "{e}"));
    Ok((0, if out.is_empty() { format!("{}: nothing to do here.\n", l.code) } else { out }))
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('<', "&lt;").replace('\n', "<br>")
}

fn report(p: &Project, o: &Options) -> Said {
    if o.get("json").is_some() {
        return deliver(o, json(p, &p.languages.iter().collect::<Vec<_>>(), &|i| i.status != Status::Current));
    }
    let mut out = format!("## Translations\n\n{}\n", english(p));
    if p.languages.is_empty() {
        out += "No translation yet.\n";
    } else {
        let row = |cells: Vec<String>| format!("| {} |\n", cells.join(" | "));
        out += &row(heads());
        out += &"|---".repeat(heads().len());
        out += "|\n";
        rows(p).into_iter().for_each(|r| out += &row(r));
    }
    p.errors.iter().for_each(|e| _ = writeln!(out, "\n**Wrong:** {}", cell(e)));
    for l in &p.languages {
        let (errors, behind) = (errors(l), behind(p, l));
        let _ = match (l.complete, errors.is_empty() && behind.is_empty()) {
            (true, true) => writeln!(out, "\n### {}: ready for a release", l.code),
            (true, false) => writeln!(out, "\n### {}: says it is complete, and **is not ready for a release**", l.code),
            (false, _) => writeln!(out, "\n### {}: draft, left out of a release", l.code),
        };
        out.push('\n');
        errors.iter().for_each(|e| _ = writeln!(out, "- **Wrong:** {}", cell(e)));
        behind.iter().for_each(|b| _ = writeln!(out, "- {}", cell(&b.1)));
        // A missing text has nothing to compare: its key above is enough.
        let items: Vec<&Item> =
            l.items.iter().filter(|i| !matches!(i.status, Status::Current | Status::Missing)).collect();
        if !items.is_empty() {
            out += "\n| Text | Status | English | Translation |\n|---|---|---|---|\n";
        }
        let said = |f: &Forms| cell(&f.iter().map(|f| f.1.as_str()).collect::<Vec<_>>().join("\n"));
        for i in items.iter().take(ROWS) {
            let _ = writeln!(
                out,
                "| `{}` | {} | {} | {} |",
                i.key,
                i.status.name(),
                said(&i.english),
                said(&i.translation)
            );
        }
        if items.len() > ROWS {
            let _ = writeln!(out, "\nAnd {} more: `i18n diff --lang {}`.", items.len() - ROWS, l.code);
        }
    }
    deliver(o, out)
}

fn named(all: &[&str]) -> String {
    let more = all.len().saturating_sub(NAMED);
    let first = all[..all.len() - more].join(", ");
    if more == 0 { first } else { format!("{first} and {more} more") }
}

/// What is wrong whatever the English text becomes: it stops every change.
fn errors(l: &Language) -> Vec<String> {
    let mut all = l.errors.clone();
    for i in l.items.iter().filter(|i| i.status == Status::Invalid) {
        all.push(format!("{}: {}: {}", i.resource.file(&l.code), i.key, i.notes.join("; ")));
    }
    for d in l.pages.iter().filter(|d| d.status == Status::Invalid) {
        all.push(format!("{}: {}", d.path, d.note));
    }
    all
}

/// What waits for a translator: it stops a release of a complete language only.
fn behind(p: &Project, l: &Language) -> Vec<(Status, String)> {
    let mut all = Vec::new();
    for r in Resource::ALL {
        for s in [Status::Missing, Status::Stale, Status::Untracked, Status::Obsolete] {
            let keys: Vec<&str> =
                l.items.iter().filter(|i| i.resource == r && i.status == s).map(|i| i.key.as_str()).collect();
            if !keys.is_empty() {
                all.push((s, format!("{}: {} {}: {}", r.file(&l.code), keys.len(), s.name(), named(&keys))));
            }
        }
    }
    for d in l.pages.iter().filter(|d| counts(d)) {
        match d.status {
            Status::Missing => all.push((d.status, format!("{}: missing", d.path))),
            Status::Stale => all.push((d.status, format!("{}: stale, {}. See: {}", d.path, d.note, p.changes(d)))),
            _ => {}
        }
    }
    all
}

fn check(p: &Project, o: &Options) -> (u8, String) {
    let release = o.get("release").is_some();
    let (mut wrong, mut later, mut said) = (p.errors.clone(), Vec::new(), String::new());
    for l in &p.languages {
        let (errors, behind) = (errors(l), behind(p, l));
        let right = errors.is_empty();
        wrong.extend(errors);
        if l.complete {
            let verdict = match (right, behind.is_empty()) {
                (true, true) => "complete, nothing is behind",
                (true, false) => "complete, but behind",
                (false, _) => "says it is complete, with mistakes",
            };
            let _ = writeln!(said, "{}: {verdict}", l.code);
            if release { &mut wrong } else { &mut later }.extend(behind.into_iter().map(|b| b.1));
            continue;
        }
        let (all, done) = (l.items.len(), count(l, None, Status::Current));
        let _ = writeln!(said, "{}: draft, {done} of {all} texts up to date. A release leaves it out", l.code);
        // A draft lacks texts, by definition. The others were there, and someone should know.
        later.extend(behind.into_iter().filter(|b| b.0 != Status::Missing).map(|b| b.1));
        let shown = [(l.linked, "README.md has a link to it"), (l.installer, "the installer would offer it")];
        for (_, where_) in shown.iter().filter(|s| s.0) {
            let what = format!("{}: it is a draft, but {where_}", l.code);
            if release { &mut wrong } else { &mut later }.push(what);
        }
    }
    if p.languages.is_empty() {
        said += "No translation yet.\n";
    }
    let github = o.get("github").is_some();
    for (kind, all) in [("warning", &later), ("error", &wrong)] {
        for what in all {
            let _ = match github {
                // The format of the messages of GitHub Actions.
                true => writeln!(said, "::{kind} title=Translations::{}", what.replace('%', "%25")),
                false => writeln!(said, "{kind}: {what}"),
            };
        }
    }
    let _ = match (wrong.len(), release) {
        (0, true) => writeln!(said, "The translations are ready for a release."),
        (0, false) => writeln!(said, "The translations have no mistake. {} remark(s).", later.len()),
        (n, true) => writeln!(said, "NOT ready for a release: {n} reason(s)."),
        (n, false) => writeln!(said, "{n} mistake(s)."),
    };
    (u8::from(!wrong.is_empty()), said)
}

/// The texts marked in a sheet, with what was read: the English text, and its translation.
fn marked(sheet: &str) -> Result<Vec<(Resource, String, String, String)>, String> {
    let mut all = Vec::new();
    for (i, line) in sheet.trim_start_matches('\u{feff}').lines().enumerate().filter(|(_, l)| l.starts_with('[')) {
        let wrong = || format!("line {}: this is not a line of a sheet", i + 1);
        let (mark, rest) = line[1..].split_once(']').ok_or_else(wrong)?;
        let parts: Vec<&str> = rest.split_whitespace().collect();
        let [resource, key, now, read] = parts[..] else { return Err(wrong()) };
        let resource = Resource::ALL.into_iter().find(|r| r.name() == resource).ok_or_else(wrong)?;
        match mark.trim() {
            "x" | "X" => all.push((resource, key.to_owned(), now.to_owned(), read.to_owned())),
            "" => {}
            _ => return Err(wrong()),
        }
    }
    Ok(all)
}

/// All or nothing: a refused text means that something is not what the reader believed.
fn acknowledge(mut p: Project, o: &Options) -> Said {
    let l = o.language(&p)?;
    let code = l.code.clone();
    let (mut reviewed, mut refused) = (Vec::new(), Vec::new());
    let by_key: BTreeMap<(Resource, &str), &Item> = l.items.iter().map(|i| ((i.resource, i.key.as_str()), i)).collect();
    for key in o.all("key") {
        let found: Vec<&&Item> = Resource::ALL.iter().filter_map(|&r| by_key.get(&(r, key))).collect();
        match found[..] {
            [i] => reviewed.push((*i, None)),
            [] => refused.push(format!("{key}: no text has this key")),
            _ => refused.push(format!("{key}: the program and the installer both have it. Use a sheet")),
        }
    }
    if let Some(file) = o.get("from") {
        let sheet = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        for (resource, key, now, read) in marked(&sheet).map_err(|e| format!("{file}: {e}"))? {
            match by_key.get(&(resource, key.as_str())) {
                Some(i) => reviewed.push((*i, Some((now, read)))),
                None => refused.push(format!("{key}: no text has this key")),
            }
        }
    }
    for (i, sheet) in &reviewed {
        if !reviewable(i) {
            let why = if i.notes.is_empty() { String::new() } else { format!(", {}", i.notes.join("; ")) };
            refused.push(format!("{}: {}{why}", i.key, i.status.name()));
        } else if let Some((now, read)) = sheet {
            if i.now.as_ref() != Some(now) {
                refused.push(format!("{}: the English text changed after the sheet was made", i.key));
            } else if fingerprint(&i.translation) != *read {
                refused.push(format!("{}: the translation changed after the sheet was made", i.key));
            }
        }
    }
    let documents: Vec<String> = o.all("document").into_iter().map(str::to_owned).collect();
    for d in &documents {
        match l.pages.iter().find(|p| p.document == *d) {
            None => refused.push(format!("{d}: not a document to translate, see docs/i18n/MANIFEST.md")),
            Some(p) if p.status == Status::Missing => refused.push(format!("{}: missing", p.path)),
            Some(_) => {}
        }
    }
    if !refused.is_empty() {
        return Err(format!("Nothing was written down.\n{}", refused.join("\n")));
    }
    if !l.errors.is_empty() {
        return Err(format!("Nothing was written down: correct this first.\n{}", l.errors.join("\n")));
    }
    if reviewed.is_empty() && documents.is_empty() {
        return Err(
            "Nothing to write down: --key, --document, or --from with a sheet where texts are marked [x]".into()
        );
    }
    let mut keys: Vec<(Resource, String)> = reviewed.iter().map(|(i, _)| (i.resource, i.key.clone())).collect();
    keys.sort();
    keys.dedup();
    if !keys.is_empty() {
        p.record(&code, &keys)?;
    }
    for d in &documents {
        p.record_page(&code, d)?;
    }
    Ok((0, format!("{code}: {} text(s) and {} page(s) written down as read.\n", keys.len(), documents.len())))
}
