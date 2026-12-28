//! The English texts, their translations, and what is written down about each one.
//!
//! `locales/reviewed/<code>.txt` says from which English text each translation was made and read again: one line for each
//! message, with the start of the SHA-256 of the English text. Only `acknowledge` writes it. The program never reads it.

use super::sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tabspace::model::text::{self, Head, Plural};

pub const REVIEWED: &str = "locales/reviewed";
/// Digits kept of a SHA-256: 64 bits, far more than a few thousand short texts need to never be confused.
const DIGITS: usize = 16;
/// Comes from the authors of Inno Setup, and is not ours to translate.
const NOT_OURS: &str = "ChineseSimplified";
const LANGUAGES_START: &str = "<!-- languages";
const LANGUAGES_END: &str = "<!-- end of the languages -->";

/// Where a message is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Resource {
    App,
    Installer,
}

impl Resource {
    pub const ALL: [Self; 2] = [Self::App, Self::Installer];

    pub fn name(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Installer => "installer",
        }
    }
    pub fn file(self, code: &str) -> String {
        match self {
            Self::App => format!("locales/{code}.lang"),
            Self::Installer => format!("installer/languages/{code}.isl"),
        }
    }
}

/// What a translation is worth against the English text of today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Current,
    Missing,
    /// The English text has changed since the translation was read.
    Stale,
    /// The English text was removed.
    Obsolete,
    /// Nothing says which English text it was made from.
    Untracked,
    Invalid,
}

impl Status {
    pub const ALL: [Self; 6] =
        [Self::Current, Self::Missing, Self::Stale, Self::Obsolete, Self::Untracked, Self::Invalid];

    pub fn name(self) -> &'static str {
        match self {
            Self::Current => "up to date",
            Self::Missing => "missing",
            Self::Stale => "stale",
            Self::Obsolete => "obsolete",
            Self::Untracked => "untracked",
            Self::Invalid => "invalid",
        }
    }
}

/// The forms of a message and their texts. A message that does not depend on a number has one, without a name.
pub type Forms = Vec<(String, String)>;

#[derive(Debug, Clone)]
pub struct Item {
    pub resource: Resource,
    pub key: String,
    pub status: Status,
    /// Why, when the status does not say it all.
    pub notes: Vec<String>,
    /// Empty if there is none any more.
    pub english: Forms,
    pub translation: Forms,
    /// Fingerprint of the English text of today.
    pub now: Option<String>,
    /// The one that was written down.
    pub recorded: Option<String>,
}

/// A translated document.
#[derive(Debug, Clone)]
pub struct Page {
    /// `docs/QUICKSTART.md`
    pub document: String,
    /// `docs/i18n/fr/QUICKSTART.md`
    pub path: String,
    /// Marked "first" in the list: a complete language has it.
    pub required: bool,
    pub status: Status,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct Language {
    pub code: String,
    /// `@state = complete`
    pub complete: bool,
    /// The README has a link to it.
    pub linked: bool,
    pub installer: bool,
    pub items: Vec<Item>,
    pub pages: Vec<Page>,
    /// A file that cannot be read, a line that is not one.
    pub errors: Vec<String>,
}

pub struct Project {
    root: PathBuf,
    pub english: BTreeMap<Resource, BTreeMap<String, Forms>>,
    pub documents: Vec<(String, bool)>,
    pub languages: Vec<Language>,
    pub errors: Vec<String>,
    versions: BTreeMap<String, Option<String>>,
}

type Records = BTreeMap<(Resource, String), String>;

/// A line `key = text` of a resource.
struct Line {
    number: usize,
    key: String,
    form: Option<String>,
    text: Result<String, &'static str>,
}

/// The name of an English message: what it says, in all its forms. Neither its place in the file, nor the remarks around it,
/// nor the ends of lines count.
pub fn fingerprint(forms: &Forms) -> String {
    let mut all = Vec::new();
    for part in forms.iter().flat_map(|(form, text)| [form, text]) {
        all.extend((part.len() as u64).to_be_bytes());
        all.extend(part.as_bytes());
    }
    sha256::hex(&all)[..DIGITS].to_owned()
}

fn is_fingerprint(text: &str) -> bool {
    text.len() == DIGITS && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn read(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| "it is not UTF-8".to_owned())?;
    Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}

/// The same rule as the program: `\n`, `\\` and `\s` only.
fn unescaped(text: &str) -> Result<String, &'static str> {
    let (mut out, mut all) = (String::new(), text.chars());
    while let Some(c) = all.next() {
        out.push(match (c, if c == '\\' { all.next() } else { None }) {
            ('\\', Some('n')) => '\n',
            ('\\', Some('\\')) => '\\',
            ('\\', Some('s')) => ' ',
            ('\\', _) => return Err("after \\ only n, s and \\ have a meaning"),
            (c, _) if c.is_control() => return Err("it holds a character that cannot be shown"),
            (c, _) => c,
        });
    }
    Ok(out)
}

/// The messages of a file, and its lines that are none.
fn lines(resource: Resource, content: &str) -> Result<(Vec<Line>, Vec<String>), String> {
    let (mut all, mut wrong) = (Vec::new(), Vec::new());
    let (skipped, content) = match resource {
        Resource::App => (0, content),
        Resource::Installer => {
            let (before, texts) = content.split_once("[CustomMessages]").ok_or("there is no part [CustomMessages]")?;
            (before.matches('\n').count(), texts)
        }
    };
    let comment = if resource == Resource::App { '#' } else { ';' };
    for (i, line) in content.lines().enumerate() {
        let (number, line) = (skipped + i + 1, line.trim());
        if line.is_empty() || line.starts_with(comment) || resource == Resource::App && line.starts_with('@') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            wrong.push(format!("line {number}: this is not `key = text`"));
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        let (key, form) = match key.strip_suffix(']').and_then(|k| k.split_once('[')) {
            Some((key, form)) if resource == Resource::App => (key, Some(form.to_owned())),
            _ => (key, None),
        };
        let text = if resource == Resource::App { unescaped(value) } else { Ok(value.to_owned()) };
        all.push(Line { number, key: key.to_owned(), form, text });
    }
    Ok((all, wrong))
}

fn english(resource: Resource, content: &str) -> Result<BTreeMap<String, Forms>, String> {
    let (lines, wrong) = lines(resource, content)?;
    if let Some(wrong) = wrong.into_iter().next() {
        return Err(wrong);
    }
    let mut all: BTreeMap<String, Forms> = BTreeMap::new();
    for l in lines {
        let text = l.text.map_err(|e| format!("line {}: {e}", l.number))?;
        all.entry(l.key).or_default().push((l.form.unwrap_or_default(), text));
    }
    // The order of two forms in the file says nothing.
    all.values_mut().for_each(|f| f.sort());
    Ok(all)
}

/// What the program or the installer puts in a text. An error if a sign is alone.
fn places(resource: Resource, text: &str) -> Result<BTreeSet<String>, &'static str> {
    let (mut all, mut rest) = (BTreeSet::new(), text);
    match resource {
        Resource::App => {
            while let Some(i) = rest.find(['{', '}']) {
                const WRONG: &str = "a brace is alone, or a name is not made of small letters";
                let (name, after) = rest[i..].strip_prefix('{').and_then(|r| r.split_once('}')).ok_or(WRONG)?;
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                    return Err(WRONG);
                }
                all.insert(format!("{{{name}}}"));
                rest = after;
            }
        }
        Resource::Installer => {
            while let Some((_, after)) = rest.split_once('%') {
                match after.chars().next() {
                    Some('%') => {}
                    Some(c) if c == 'n' || c.is_ascii_digit() => _ = all.insert(format!("%{c}")),
                    _ => return Err("after % only n, a digit and % have a meaning"),
                }
                rest = &after[1..];
            }
        }
    }
    Ok(all)
}

/// Names of the forms a language needs, each with whether it is for one number only: "one window" needs no `{n}`.
fn forms(plural: Plural) -> Vec<(String, bool)> {
    let one = |f| (0..200).filter(|&n| plural.form(n) == f).count() == 1;
    plural.forms().iter().map(|&f| (format!("{f:?}").to_lowercase(), one(f))).collect()
}

/// The status of one message, and why.
fn judge(
    resource: Resource,
    english: Option<&Forms>,
    lines: &[&Line],
    recorded: Option<&str>,
    forms: &[(String, bool)],
) -> (Status, Vec<String>) {
    if lines.is_empty() {
        return (Status::Missing, Vec::new());
    }
    let mut wrong = Vec::new();
    let mut seen = BTreeSet::new();
    for l in lines {
        let mut say = |what: &str| wrong.push(format!("line {}: {what}", l.number));
        if !seen.insert(&l.form) {
            say("this key is there twice");
        }
        match &l.text {
            Err(why) => say(why),
            Ok(t) if t.trim().is_empty() => say("the text is empty"),
            Ok(t) => _ = places(resource, t).map_err(say),
        }
    }
    let Some(english) = english else {
        if !wrong.is_empty() {
            return (Status::Invalid, wrong);
        }
        return match recorded {
            Some(_) => (Status::Obsolete, vec!["the English text was removed: remove this one too".into()]),
            None => (Status::Invalid, vec!["no English text has this key".into()]),
        };
    };
    let counted = !english[0].0.is_empty();
    for l in lines {
        if let Some(f) = l.form.as_ref().filter(|f| counted && !forms.iter().any(|k| k.0 == **f)) {
            let all: Vec<&str> = forms.iter().map(|f| f.0.as_str()).collect();
            wrong.push(format!("line {}: [{f}] is not a form of this language: {}", l.number, all.join(", ")));
        }
    }
    if !wrong.is_empty() {
        return (Status::Invalid, wrong);
    }

    // From here, a difference may come from a change of the English text: then it waits for a review, as the rest.
    let mut differs = Vec::new();
    let reference = english.iter().find(|f| f.0 == "other").unwrap_or(&english[0]);
    let known = places(resource, &reference.1).unwrap_or_default();
    for l in lines {
        let mut say = |what: String| differs.push(format!("line {}: {what}", l.number));
        match (&l.form, counted) {
            (None, true) => say("the English text depends on a number: one line for each form".into()),
            (Some(_), false) => say("the English text does not depend on a number".into()),
            _ => {}
        }
        let given = l.text.as_ref().ok().and_then(|t| places(resource, t).ok()).unwrap_or_default();
        let free = |p: &str| p == "{n}" && l.form.as_ref().is_some_and(|f| forms.iter().any(|k| k.0 == *f && k.1));
        given.difference(&known).for_each(|p| say(format!("{p} is not given to this text")));
        known.difference(&given).filter(|p| !free(p)).for_each(|p| say(format!("{p} is missing")));
    }
    let changed = recorded.is_some_and(|r| r != fingerprint(english));
    if !differs.is_empty() {
        return (if changed { Status::Stale } else { Status::Invalid }, differs);
    }
    let absent: Vec<&str> =
        forms.iter().map(|f| f.0.as_str()).filter(|f| counted && !seen.contains(&Some((*f).to_owned()))).collect();
    if !absent.is_empty() {
        return (Status::Missing, vec![format!("forms without a text: {}", absent.join(", "))]);
    }
    let status = match recorded {
        None => Status::Untracked,
        Some(_) if changed => Status::Stale,
        Some(_) => Status::Current,
    };
    (status, Vec::new())
}

fn records(content: &str) -> (Records, Vec<String>) {
    let (mut all, mut wrong) = (Records::new(), Vec::new());
    for (i, line) in content.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let resource = Resource::ALL.into_iter().find(|r| Some(&r.name()) == parts.first());
        match (resource, &parts[..]) {
            (Some(r), [_, key, print]) if is_fingerprint(print) => {
                if all.insert((r, (*key).to_owned()), (*print).to_owned()).is_some() {
                    wrong.push(format!("line {}: {key} is there twice", i + 1));
                }
            }
            _ => wrong.push(format!("line {}: this is not `resource key fingerprint`", i + 1)),
        }
    }
    (all, wrong)
}

fn git(root: &Path, args: &[&str], given: Option<&str>) -> Option<String> {
    let mut git = Command::new("git");
    git.current_dir(root).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut git = git.spawn().ok()?;
    git.stdin.take()?.write_all(given.unwrap_or_default().as_bytes()).ok()?;
    let out = git.wait_with_output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The part of a document that a translator follows: all of it, without the line of links to the other languages.
fn followed(document: &str, text: String) -> String {
    let cut = text.split_once(LANGUAGES_START).filter(|_| document == "README.md");
    let cut = cut.and_then(|(before, rest)| Some(format!("{before}{}", rest.split_once(LANGUAGES_END)?.1)));
    cut.unwrap_or(text)
}

/// The line of the languages holds names of languages and nothing else: a sentence there would not be followed.
fn languages_line(readme: &str, names: &[String]) -> Result<(), String> {
    let Some((_, rest)) = readme.split_once(LANGUAGES_START) else { return Ok(()) };
    let (inside, _) = rest.split_once(LANGUAGES_END).ok_or("README.md: the part of the languages has no end")?;
    let (_, mut links) = inside.split_once("-->").ok_or("README.md: the part of the languages has no beginning")?;
    let mut plain = String::new();
    while let Some((text, tag)) = links.split_once('<') {
        plain += text;
        links = tag.split_once('>').ok_or("README.md: a tag has no end in the line of the languages")?.1;
    }
    plain += links;
    let other = |n: &&str| !n.is_empty() && *n != "English" && !names.iter().any(|k| k == n);
    match plain.split('·').map(str::trim).find(other) {
        Some(other) => Err(format!("README.md: “{other}” in the line of the languages is not the name of one")),
        None => Ok(()),
    }
}

/// The English document and the version that the first line of a translated page names.
fn origin(text: &str) -> Option<(&str, &str)> {
    let line = text.lines().next()?.strip_prefix("<!-- Translation of ")?;
    let (document, rest) = line.split_once(", version ")?;
    let version = rest.strip_suffix(". The English page prevails. -->")?;
    (version.len() >= 7 && version.chars().all(|c| c.is_ascii_hexdigit())).then_some((document, version))
}

/// Documents to translate, and whether a complete language has them, from the first table of the list.
fn documents(manifest: &str) -> Vec<(String, bool)> {
    let table = manifest.split("## Only in English").next().unwrap_or_default();
    let rows = table.lines().filter_map(|l| {
        let cells: Vec<&str> = l.split('|').map(str::trim).collect();
        let name = cells.get(1)?.strip_prefix('`')?.strip_suffix('`')?;
        name.ends_with(".md").then(|| (name.to_owned(), cells.get(3) == Some(&"first")))
    });
    rows.collect()
}

fn stems(folder: &Path, end: &str) -> Vec<String> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    let all = all.filter(|p| p.extension().is_some_and(|e| e == end));
    all.filter_map(|p| Some(p.file_stem()?.to_str()?.to_owned())).filter(|n| n != "en" && n != NOT_OURS).collect()
}

impl Project {
    pub fn load(root: &Path) -> Result<Self, String> {
        let mut texts = BTreeMap::new();
        for r in Resource::ALL {
            let file = r.file("en");
            let all = read(&root.join(&file)).and_then(|t| english(r, &t)).map_err(|e| format!("{file}: {e}"))?;
            texts.insert(r, all);
        }
        let manifest = read(&root.join("docs/i18n/MANIFEST.md")).map_err(|e| format!("docs/i18n/MANIFEST.md: {e}"))?;
        let mut all = Self {
            root: root.to_owned(),
            english: texts,
            documents: documents(&manifest),
            languages: Vec::new(),
            errors: Vec::new(),
            versions: BTreeMap::new(),
        };
        let mut codes: BTreeSet<String> = stems(&root.join("locales"), "lang").into_iter().collect();
        codes.extend(stems(&root.join("installer/languages"), "isl"));
        codes.extend(stems(&root.join(REVIEWED), "txt"));
        for e in fs::read_dir(root.join("docs/i18n")).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
            codes.insert(e.file_name().to_string_lossy().into_owned());
        }
        let readme = read(&root.join("README.md")).unwrap_or_default();
        let mut names = Vec::new();
        for code in codes {
            let (language, name) = all.language(code, &readme);
            names.extend(name);
            all.languages.push(language);
        }
        all.errors.extend(languages_line(&readme, &names).err());
        Ok(all)
    }

    fn language(&mut self, code: String, readme: &str) -> (Language, Option<String>) {
        let mut errors = Vec::new();
        let mut content: BTreeMap<Resource, String> = BTreeMap::new();
        for r in Resource::ALL.into_iter().filter(|r| self.root.join(r.file(&code)).exists()) {
            match read(&self.root.join(r.file(&code))) {
                Ok(text) => _ = content.insert(r, text),
                Err(why) => errors.push(format!("{}: {why}", r.file(&code))),
            }
        }
        let head: Option<Head> = match content.get(&Resource::App).map(|t| text::read(t, text::english())) {
            Some(Ok((catalog, _))) => Some(catalog.head),
            Some(Err(why)) => {
                errors.push(format!("{}: {why}", Resource::App.file(&code)));
                None
            }
            None => {
                errors.push(format!("{code}: there is no {}", Resource::App.file(&code)));
                None
            }
        };
        if let Some(h) = head.as_ref().filter(|h| h.code != code) {
            errors.push(format!("{}: it says `@code = {}`", Resource::App.file(&code), h.code));
        }
        let file = format!("{REVIEWED}/{code}.txt");
        let path = self.root.join(&file);
        let (records, wrong) = if path.exists() {
            read(&path).map_or_else(|e| (Records::new(), vec![e]), |t| records(&t))
        } else {
            Default::default()
        };
        errors.extend(wrong.iter().map(|w| format!("{file}: {w}")));

        let forms = forms(head.as_ref().map_or(Plural::One, |h| h.plural));
        let mut items = Vec::new();
        for r in Resource::ALL {
            let lines = match content.get(&r).map(|t| lines(r, t)) {
                Some(Ok((lines, wrong))) => {
                    errors.extend(wrong.iter().map(|w| format!("{}: {w}", r.file(&code))));
                    lines
                }
                Some(Err(why)) => {
                    errors.push(format!("{}: {why}", r.file(&code)));
                    Vec::new()
                }
                None => Vec::new(),
            };
            let mut keys: BTreeMap<&str, Vec<&Line>> =
                self.english[&r].keys().map(|k| (k.as_str(), Vec::new())).collect();
            lines.iter().for_each(|l| keys.entry(&l.key).or_default().push(l));
            for (key, lines) in keys {
                let english = self.english[&r].get(key);
                let recorded = records.get(&(r, key.to_owned()));
                let (status, notes) = judge(r, english, &lines, recorded.map(String::as_str), &forms);
                let said = |l: &&Line| (l.form.clone().unwrap_or_default(), l.text.clone().unwrap_or_default());
                items.push(Item {
                    resource: r,
                    key: key.to_owned(),
                    status,
                    notes,
                    english: english.cloned().unwrap_or_default(),
                    translation: lines.iter().map(said).collect(),
                    now: english.map(fingerprint),
                    recorded: recorded.cloned(),
                });
            }
        }
        let pages = self.documents.clone().into_iter().map(|(d, required)| self.page(&code, d, required)).collect();
        let language = Language {
            complete: head.as_ref().is_some_and(|h| h.complete),
            linked: readme.contains(&format!("docs/i18n/{code}/README.md")),
            installer: content.contains_key(&Resource::Installer),
            code,
            items,
            pages,
            errors,
        };
        (language, head.map(|h| h.name))
    }

    fn page(&mut self, code: &str, document: String, required: bool) -> Page {
        let path = page_of(code, &document);
        let (status, note) = match read(&self.root.join(&path)) {
            Err(_) if !self.root.join(&path).exists() => (Status::Missing, String::new()),
            Err(why) => (Status::Invalid, why),
            Ok(text) => match (origin(&text), self.version(&document)) {
                (Some((of, from)), Some(now)) if of == document => match now.starts_with(from) {
                    true => (Status::Current, String::new()),
                    false => (Status::Stale, format!("made from {from}, now {}", &now[..12])),
                },
                (Some((of, _)), None) if of == document => (Status::Stale, "git did not say its version".into()),
                _ => (Status::Invalid, format!("the first line must be {}", first_line(&document, "…"))),
            },
        };
        Page { document, path, required, status, note }
    }

    /// What git calls the followed part of a document, whatever the ends of its lines here.
    pub fn version(&mut self, document: &str) -> Option<String> {
        if let Some(known) = self.versions.get(document) {
            return known.clone();
        }
        let text = read(&self.root.join(document)).ok();
        let version = text.and_then(|t| git(&self.root, &["hash-object", "--stdin"], Some(&followed(document, t))));
        let version = version.map(|v| v.trim().to_owned()).filter(|v| v.len() >= 40);
        self.versions.insert(document.to_owned(), version.clone());
        version
    }

    /// How to see what changed in a document since a version.
    pub fn changes(&self, page: &Page) -> String {
        let document = &page.document;
        let text = read(&self.root.join(&page.path)).unwrap_or_default();
        let from = origin(&text).map(|o| o.1).unwrap_or_default();
        if document != "README.md" {
            return format!("git diff {from} HEAD:{document}");
        }
        // This version is the one of a part of the document: git does not know it.
        let commits = git(&self.root, &["log", "--format=%H", "--", document], None).unwrap_or_default();
        let same = |c: &&str| {
            let old = git(&self.root, &["show", &format!("{c}:{document}")], None);
            let old = old.and_then(|t| git(&self.root, &["hash-object", "--stdin"], Some(&followed(document, t))));
            old.is_some_and(|v| v.starts_with(from))
        };
        match commits.lines().find(same) {
            Some(commit) => format!("git diff {} -- {document}", &commit[..12]),
            None => format!("git log -p -- {document}"),
        }
    }

    /// Writes down that these messages were read against the English text of today. The others keep what they had.
    pub fn record(&self, code: &str, reviewed: &[(Resource, String)]) -> Result<(), String> {
        let language = self.languages.iter().find(|l| l.code == code).ok_or("no such language")?;
        let mut out = format!(
            "# The English texts that the translations of {code} were made from and read against: see TRANSLATING.md.\n\
             # Written by: cargo run --example i18n -- acknowledge --lang {code} …   Never by hand.\n"
        );
        for i in &language.items {
            let now = reviewed.iter().any(|(r, k)| *r == i.resource && *k == i.key);
            // What was removed on both sides is not an item any more, and leaves the file here.
            if let Some(print) = if now { &i.now } else { &i.recorded } {
                out += &format!("{} {} {print}\n", i.resource.name(), i.key);
            }
        }
        let folder = self.root.join(REVIEWED);
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        fs::write(folder.join(format!("{code}.txt")), out).map_err(|e| e.to_string())
    }

    /// Writes in the first line of a translated page that it follows the English document of today.
    pub fn record_page(&mut self, code: &str, document: &str) -> Result<(), String> {
        let path = self.root.join(page_of(code, document));
        let text = read(&path).map_err(|e| format!("{}: {e}", page_of(code, document)))?;
        let version = self.version(document).ok_or("git did not answer")?;
        let body = match text.split_once('\n') {
            Some((first, rest)) if first.starts_with("<!-- Translation of ") => rest,
            _ => &text,
        };
        fs::write(path, format!("{}\n{body}", first_line(document, &version[..12]))).map_err(|e| e.to_string())
    }
}

fn first_line(document: &str, version: &str) -> String {
    format!("<!-- Translation of {document}, version {version}. The English page prevails. -->")
}

fn page_of(code: &str, document: &str) -> String {
    format!("docs/i18n/{code}/{}", document.strip_prefix("docs/").unwrap_or(document))
}
