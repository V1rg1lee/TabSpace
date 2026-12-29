//! The texts of the interface, in one language file each.
//!
//! English is part of the program (`locales/en.lang`) and is the reference: its lines say which texts exist and what they
//! are given. Another language is a file read while the program runs. What it does not say, or says wrongly, stays in
//! English, so that no file can leave the interface without words. See `TRANSLATING.md`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::{self, Display, Write as _};
use std::sync::RwLock;

/// The reference, checked by `tests/locales.rs`.
pub const ENGLISH: &str = include_str!("../../locales/en.lang");
/// Version of the format of the files.
const FORMAT: &str = "1";
/// Longest file. The reference has less than a sixth of it.
pub const LARGEST: usize = 512 * 1024;
const LONGEST_NAME: usize = 40;

/// Which form of a text goes with a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl Form {
    const NAMES: [(&str, Self); 6] = [
        ("zero", Self::Zero),
        ("one", Self::One),
        ("two", Self::Two),
        ("few", Self::Few),
        ("many", Self::Many),
        ("other", Self::Other),
    ];
    fn name(self) -> &'static str {
        Self::NAMES[self as usize].0
    }
}

/// How a language counts. The names are those of the files, the rules those of the Unicode CLDR for whole numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plural {
    /// One form: Japanese, Chinese, Korean, Vietnamese, Thai, Indonesian.
    Same,
    /// 1, then the others: English, German, Dutch, Italian, Spanish, Swedish, Greek, Turkish.
    One,
    /// 0 and 1, then the others: French, Portuguese of Brazil.
    ZeroOne,
    /// Russian, Ukrainian, Belarusian, Serbian, Croatian.
    Slavic,
    Polish,
    /// Czech, Slovak.
    Czech,
    Slovenian,
    Romanian,
    Lithuanian,
    /// 1, 2, then the others: Hebrew.
    Dual,
    Arabic,
}

impl Plural {
    pub const ALL: [(&str, Self); 11] = [
        ("same", Self::Same),
        ("one", Self::One),
        ("zero-one", Self::ZeroOne),
        ("slavic", Self::Slavic),
        ("polish", Self::Polish),
        ("czech", Self::Czech),
        ("slovenian", Self::Slovenian),
        ("romanian", Self::Romanian),
        ("lithuanian", Self::Lithuanian),
        ("dual", Self::Dual),
        ("arabic", Self::Arabic),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL[self as usize].0
    }

    /// The forms that a file must give for each counted text.
    pub fn forms(self) -> &'static [Form] {
        use Form::*;
        match self {
            Self::Same => &[Other],
            Self::One | Self::ZeroOne => &[One, Other],
            Self::Slavic | Self::Polish => &[One, Few, Many],
            Self::Czech | Self::Romanian | Self::Lithuanian => &[One, Few, Other],
            Self::Slovenian => &[One, Two, Few, Other],
            Self::Dual => &[One, Two, Other],
            Self::Arabic => &[Zero, One, Two, Few, Many, Other],
        }
    }

    pub fn form(self, n: usize) -> Form {
        use Form::*;
        let (ten, hundred) = (n % 10, n % 100);
        let teen = (11..=19).contains(&hundred);
        match self {
            Self::Same => Other,
            Self::One => [Other, One][usize::from(n == 1)],
            Self::ZeroOne => [Other, One][usize::from(n < 2)],
            Self::Slavic => match ten {
                1 if hundred != 11 => One,
                2..=4 if !(12..=14).contains(&hundred) => Few,
                _ => Many,
            },
            Self::Polish => match ten {
                _ if n == 1 => One,
                2..=4 if !(12..=14).contains(&hundred) => Few,
                _ => Many,
            },
            Self::Czech => match n {
                1 => One,
                2..=4 => Few,
                _ => Other,
            },
            Self::Slovenian => match hundred {
                1 => One,
                2 => Two,
                3 | 4 => Few,
                _ => Other,
            },
            Self::Romanian => match n {
                1 => One,
                0 => Few,
                _ if (1..=19).contains(&hundred) => Few,
                _ => Other,
            },
            Self::Lithuanian => match ten {
                1 if !teen => One,
                2..=9 if !teen => Few,
                _ => Other,
            },
            Self::Dual => match n {
                1 => One,
                2 => Two,
                _ => Other,
            },
            Self::Arabic => match n {
                0 => Zero,
                1 => One,
                2 => Two,
                _ if (3..=10).contains(&hundred) => Few,
                _ if hundred >= 11 => Many,
                _ => Other,
            },
        }
    }
}

/// First lines of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    /// `fr`, `pt-BR`: also the name of the file.
    pub code: String,
    /// Name of the language in itself.
    pub name: String,
    pub plural: Plural,
    /// `@state = complete`: every text is there and was read again by someone. Anything else is a draft.
    pub complete: bool,
}

/// What is wrong with a line. It never prevents the others from being used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flaw {
    /// From 1, or 0 for a text that is missing.
    pub line: usize,
    pub what: String,
}

impl Display for Flaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 { f.write_str(&self.what) } else { write!(f, "line {}: {}", self.line, self.what) }
    }
}

/// A file that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    pub head: Head,
    /// Sorted by key. A counted text has one entry per form: `menu.close-many[other]`.
    texts: Vec<(Box<str>, Box<str>)>,
}

impl Catalog {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.texts.binary_search_by(|t| (*t.0).cmp(key)).ok().map(|i| &*self.texts[i].1)
    }
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.texts.iter().map(|t| (&*t.0, &*t.1))
    }
}

/// Result of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Lines that are wrong: the program shows English in their place.
    pub wrong: Vec<Flaw>,
    /// Keys that the file does not have.
    pub missing: Vec<String>,
    pub done: usize,
    pub all: usize,
}

impl Report {
    pub fn percent(&self) -> usize {
        // 100 only when nothing is missing.
        self.done * 100 / self.all.max(1)
    }
}

/// `menu.close-many[other]` gives `menu.close-many` and `other`.
fn form_of(key: &str) -> (&str, Option<&str>) {
    key.strip_suffix(']').and_then(|k| k.split_once('[')).map_or((key, None), |(k, f)| (k, Some(f)))
}

/// Names between braces, in order. `None` if a brace is alone.
fn placeholders(text: &str) -> Option<Vec<&str>> {
    let (mut all, mut rest) = (Vec::new(), text);
    while let Some(i) = rest.find(['{', '}']) {
        let inside = rest[i..].strip_prefix('{')?;
        let end = inside.find('}')?;
        let name = &inside[..end];
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            return None;
        }
        all.push(name);
        rest = &inside[end + 1..];
    }
    all.sort_unstable();
    all.dedup();
    Some(all)
}

fn unescaped(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut all = text.chars();
    while let Some(c) = all.next() {
        match c {
            '\\' => out.push(match all.next()? {
                'n' => '\n',
                '\\' => '\\',
                's' => ' ',
                _ => return None,
            }),
            c if c.is_control() => return None,
            c => out.push(c),
        }
    }
    Some(out)
}

/// Whether a code can be the name of a file, and nothing else.
pub fn is_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let first = parts.next().unwrap_or("");
    (2..=3).contains(&first.len())
        && first.chars().all(|c| c.is_ascii_lowercase())
        && parts.all(|p| (2..=8).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
        && code.len() <= 20
}

struct Line<'a> {
    number: usize,
    key: &'a str,
    value: &'a str,
}

/// Lines `key = value`. Empty ones and those that start with `#` say nothing.
fn lines<'a>(text: &'a str, wrong: &mut Vec<Flaw>) -> Vec<Line<'a>> {
    let mut all = Vec::new();
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once('=') {
            Some((key, value)) => all.push(Line { number: i + 1, key: key.trim(), value: value.trim() }),
            None => wrong.push(Flaw { line: i + 1, what: "this is not `key = text`".into() }),
        }
    }
    all
}

/// Reads the head. An error means that the file cannot be used at all.
fn head(lines: &[Line]) -> Result<Head, String> {
    let of = |name: &str| lines.iter().find(|l| l.key.strip_prefix('@') == Some(name)).map(|l| l.value);
    match of("format") {
        Some(FORMAT) => {}
        Some(other) => return Err(format!("format {other} is not known by this version")),
        None => return Err("there is no line `@format = 1`".into()),
    }
    let code = of("code").filter(|c| is_code(c)).ok_or("`@code` is missing or is not a code such as fr or pt-BR")?;
    let name = of("name").filter(|n| !n.is_empty() && n.chars().count() <= LONGEST_NAME);
    let name = name.ok_or("`@name`, the name of the language in itself, is missing or too long")?;
    let plural = of("plural").and_then(|p| Plural::ALL.iter().find(|a| a.0 == p)).map(|a| a.1);
    let plural = plural.ok_or_else(|| {
        let all: Vec<&str> = Plural::ALL.iter().map(|p| p.0).collect();
        format!("`@plural` is missing or is none of: {}", all.join(", "))
    })?;
    Ok(Head { code: code.into(), name: name.into(), plural, complete: of("state") == Some("complete") })
}

/// Reads a file against the reference. An error means that nothing of it can be used.
pub fn read(text: &str, reference: &Catalog) -> Result<(Catalog, Report), String> {
    let mut wrong = Vec::new();
    let lines = lines(text, &mut wrong);
    let head = head(&lines)?;
    let mut texts: HashMap<&str, String> = HashMap::new();
    for l in lines.iter().filter(|l| !l.key.starts_with('@')) {
        match entry(l, reference, head.plural) {
            _ if texts.contains_key(l.key) => {
                wrong.push(Flaw { line: l.number, what: format!("{} is there twice", l.key) });
            }
            Ok(text) => _ = texts.insert(l.key, text),
            Err(what) => wrong.push(Flaw { line: l.number, what: format!("{}: {what}", l.key) }),
        }
    }
    let wanted = wanted(reference, head.plural);
    let missing: Vec<String> = wanted.iter().filter(|k| !texts.contains_key(k.as_str())).cloned().collect();
    let report = Report { done: wanted.len() - missing.len(), all: wanted.len(), wrong, missing };
    let mut texts: Vec<(Box<str>, Box<str>)> = texts.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    texts.sort_unstable();
    Ok((Catalog { head, texts }, report))
}

/// Keys of a complete file, in the order of the reference once sorted.
fn wanted(reference: &Catalog, plural: Plural) -> Vec<String> {
    let mut all = Vec::new();
    for (key, _) in reference.entries() {
        match form_of(key) {
            (_, None) => all.push(key.to_owned()),
            (key, Some("other")) => all.extend(plural.forms().iter().map(|f| format!("{key}[{}]", f.name()))),
            _ => {}
        }
    }
    all
}

/// One text, checked against the English one.
fn entry(l: &Line, reference: &Catalog, plural: Plural) -> Result<String, String> {
    let (key, form) = form_of(l.key);
    let english = match form {
        None => reference.get(key),
        Some(_) => reference.get(&format!("{key}[other]")),
    };
    let english = english.ok_or("no text has this key")?;
    let form = match form.map(|f| plural.forms().iter().find(|k| k.name() == f)) {
        Some(None) => {
            let all: Vec<&str> = plural.forms().iter().map(|f| f.name()).collect();
            return Err(format!("this language has the forms {}", all.join(", ")));
        }
        Some(form) => form,
        None => None,
    };
    let text = unescaped(l.value).ok_or("after \\ only n, s and \\ have a meaning")?;
    if text.trim().is_empty() {
        return Err("the text is empty".into());
    }
    let given = placeholders(&text).ok_or("a brace is alone, or a name is not made of small letters")?;
    let known = placeholders(english).unwrap_or_default();
    if let Some(p) = given.iter().find(|p| !known.contains(p)) {
        return Err(format!("{{{p}}} is not given to this text"));
    }
    // "One window" needs no number, if this form is only for 1.
    let free = |p: &str| p == "n" && form.is_some_and(|&f| (0..200).filter(|&n| plural.form(n) == f).count() == 1);
    if let Some(p) = known.iter().find(|p| !given.contains(p) && !free(p)) {
        return Err(format!("{{{p}}} is missing"));
    }
    Ok(text)
}

/// Reads the reference. Its flaws are found by the tests.
fn read_english(text: &str) -> Catalog {
    let lines = lines(text, &mut Vec::new());
    let head =
        head(&lines).unwrap_or(Head { code: "en".into(), name: "English".into(), plural: Plural::One, complete: true });
    let mut texts: Vec<(Box<str>, Box<str>)> = lines
        .iter()
        .filter(|l| !l.key.starts_with('@'))
        .map(|l| (l.key.into(), unescaped(l.value).unwrap_or_default().into()))
        .collect();
    texts.sort_unstable();
    Catalog { head, texts }
}

/// The reference, read once.
pub fn english() -> &'static Catalog {
    static ONCE: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
    ONCE.get_or_init(|| read_english(ENGLISH))
}

/// Flaws that only the reference can have.
pub fn check_english(text: &str) -> Vec<Flaw> {
    let c = read_english(text);
    let mut wrong = Vec::new();
    lines(text, &mut wrong);
    match read(text, &c) {
        Ok((_, report)) => {
            wrong = report.wrong;
            wrong.extend(report.missing.into_iter().map(|k| Flaw { line: 0, what: format!("{k} is missing") }));
        }
        Err(what) => wrong.push(Flaw { line: 0, what }),
    }
    wrong
}

/// Language in use, or `None` for English.
///
/// A language that was read is kept until the end of the program: its texts can then be used like those of the program
/// itself. It is about 100 KB, once per change of language.
static CURRENT: RwLock<Option<&'static Catalog>> = RwLock::new(None);

/// Changes the language of what is shown from now on. `None`: English.
pub fn speak(catalog: Option<Catalog>) {
    let new = catalog.map(|c| &*Box::leak(Box::new(c)));
    *CURRENT.write().expect("nothing panics while it holds this lock") = new;
}

fn current() -> Option<&'static Catalog> {
    *CURRENT.read().expect("nothing panics while it holds this lock")
}

/// Reading order of the interface. Physical screen coordinates never depend on this.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Direction {
    Ltr,
    Rtl,
}

impl Direction {
    pub(crate) fn of(code: &str) -> Self {
        match code.split('-').next() {
            Some("ar") => Self::Rtl,
            _ => Self::Ltr,
        }
    }

    pub(crate) fn current() -> Self {
        Self::of(code())
    }
}

/// Code of the language in use.
pub fn code() -> &'static str {
    current().map_or("en", |c| &c.head.code)
}

thread_local! {
    /// What was said since [`record`], with its English.
    static SAID: RefCell<Option<HashMap<String, String>>> = const { RefCell::new(None) };
}

/// Remembers what is said from now on, or forgets it. See [`english_of`].
pub fn record(on: bool) {
    SAID.with(|s| *s.borrow_mut() = on.then(HashMap::new));
}

/// The English of a sentence said since [`record`]: an answer for a program does not change with the language.
pub fn english_of(text: &str) -> String {
    SAID.with(|s| s.borrow().as_ref().and_then(|said| said.get(text).cloned())).unwrap_or_else(|| text.to_owned())
}

fn remember(text: &str, english: impl FnOnce(&HashMap<String, String>) -> String) {
    SAID.with(|s| {
        if let Some(said) = s.borrow_mut().as_mut() {
            let english = english(said);
            said.insert(text.to_owned(), english);
        }
    });
}

/// The English text of a key, whatever the language in use.
pub fn in_english(key: &str) -> &'static str {
    english().get(key).unwrap_or_default()
}

/// The text of a key. A key that does not exist gives nothing: the tests look for them.
pub fn text(key: &str) -> &'static str {
    let Some(text) = current().and_then(|c| c.get(key)) else { return in_english(key) };
    remember(text, |_| in_english(key).to_owned());
    text
}

/// One of the texts that differ only by the end of their key: `choose.which.tab`, `choose.which.group`.
pub fn of(family: &str, member: &str) -> &'static str {
    text(&format!("{family}.{member}"))
}

/// "one, two, three", as the language writes a list.
pub fn list<T: AsRef<str>>(all: &[T]) -> String {
    let mut all = all.iter().map(AsRef::as_ref);
    let first = all.next().unwrap_or_default().to_owned();
    all.fold(first, |list, next| filled("common.list", &[("list", &list), ("next", &next)]))
}

/// Values given to a text, by name.
pub type Given<'a> = &'a [(&'a str, &'a dyn Display)];

/// Puts the values into a text. What they contain is not read again.
fn fill(text: &str, given: Given, of: impl Fn(String) -> String) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len() + 16), text);
    while let Some((before, after)) = rest.split_once('{') {
        out += before;
        let Some((name, after)) = after.split_once('}') else { break };
        if let Some(v) = given.iter().find(|g| g.0 == name) {
            out += &of(v.1.to_string());
        }
        rest = after;
    }
    out + rest
}

/// The text of a key, with its values.
pub fn filled(key: &str, given: Given) -> String {
    let Some(text) = current().and_then(|c| c.get(key)) else { return fill(in_english(key), given, |v| v) };
    let text = fill(text, given, |v| v);
    remember(&text, |said| fill(in_english(key), given, |v| said.get(&v).cloned().unwrap_or(v)));
    text
}

/// The text of a key for a number, given as `{n}`, with its other values.
pub fn counted(key: &str, n: usize, given: Given) -> String {
    counted_as(key, n, &n, given)
}

/// Choose the plural from the original number even when its visible form is isolated.
pub(crate) fn counted_as(key: &str, n: usize, shown: &dyn Display, given: Given) -> String {
    let mut all: Vec<(&str, &dyn Display)> = vec![("n", shown)];
    all.extend_from_slice(given);
    let of = |c: &'static Catalog| c.get(&format!("{key}[{}]", c.head.plural.form(n).name()));
    let english = || of(english()).unwrap_or_default();
    let Some(text) = current().and_then(of) else { return fill(english(), &all, |v| v) };
    let text = fill(text, &all, |v| v);
    remember(&text, |said| fill(english(), &all, |v| said.get(&v).cloned().unwrap_or(v)));
    text
}

/// A file to translate: the reference with its remarks, each English text above an empty place.
pub fn template(code: &str, name: &str, plural: Plural) -> String {
    let mut out = String::new();
    let mut body = false;
    for line in ENGLISH.lines() {
        let line = line.trim_end();
        let Some((key, value)) = line.split_once('=').filter(|_| !line.starts_with('#')) else {
            if body {
                out += line;
                out.push('\n');
            }
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if key.starts_with('@') {
            if key == "@format" {
                let plural = plural.name();
                let _ = write!(
                    out,
                    "# {name}. How to translate: TRANSLATING.md\n@format = {FORMAT}\n@code = {code}\n@name = {name}\n\
                     @plural = {plural}\n# draft, then complete once every text is there and was read again\n@state = draft\n"
                );
                body = true;
            }
            continue;
        }
        match form_of(key) {
            (_, None) => _ = writeln!(out, "# {value}\n# {key} ="),
            (key, Some("other")) => {
                let _ = writeln!(out, "# {value}");
                for f in plural.forms() {
                    let _ = writeln!(out, "# {key}[{}] =", f.name());
                }
            }
            _ => _ = writeln!(out, "# {value}"),
        }
    }
    out
}

/// A language for the tests only: English made longer, with letters that English does not have. It shows the texts that
/// were left in the source, those that are cut, and the letters that a font lacks.
pub fn pseudo() -> String {
    let mut out =
        format!("@format = {FORMAT}\n@code = qps\n@name = [Þšéûðö ✓ 日本 Ω]\n@plural = one\n@state = complete\n");
    for (key, text) in english().entries() {
        let mut inside = false;
        let mut long = String::new();
        for c in text.chars() {
            inside = (inside || c == '{') && c != '}';
            long.push(match c {
                _ if inside => c,
                'a' => 'á',
                'e' => 'ë',
                'i' => 'ï',
                'o' => 'ø',
                'u' => 'ü',
                'A' => 'Å',
                'E' => 'É',
                'S' => 'Š',
                c => c,
            });
        }
        let more = "·".repeat(text.chars().count() / 3 + 1);
        let _ = writeln!(out, "{key} = [{} {more}Ж]", long.replace('\\', "\\\\").replace('\n', "\\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "@format = 1\n@code = xx\n@name = X\n@plural = one\n";

    #[test]
    fn reading_order_follows_the_selected_language() {
        for code in [
            "en", "fr", "zh-CN", "ja", "de", "es", "pt-BR", "ko", "nl", "zh-TW", "ru", "pl", "tr", "it", "vi", "id",
            "uk", "th", "hi", "cs", "qps", "arn", "xx",
        ] {
            assert_eq!(Direction::of(code), Direction::Ltr, "{code}");
        }
        for code in ["ar", "ar-EG", "ar-SA"] {
            assert_eq!(Direction::of(code), Direction::Rtl);
        }
    }

    fn small() -> Catalog {
        read_english(&format!(
            "{HEAD}a.close = Close\na.of = Tab {{place}} of {{name}}\na.many[one] = {{n}} tab\na.many[other] = {{n}} tabs\n"
        ))
    }
    fn flaws(lines: &str) -> Vec<String> {
        let (_, r) = read(&format!("{HEAD}{lines}"), &small()).expect("a good head");
        r.wrong.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_wrong_line_is_refused_alone() {
        let text = format!(
            "{HEAD}a.close = Fermer\na.of = Onglet {{place}}\na.x = ?\na.close = Clore\nword\na.many[few] = {{n}}\n"
        );
        let (c, r) = read(&text, &small()).expect("a good head");
        assert_eq!(c.get("a.close"), Some("Fermer"));
        assert_eq!(c.get("a.of"), None, "a text without its value is not used");
        assert_eq!(r.wrong.len(), 5, "{:?}", r.wrong);
        assert_eq!((r.done, r.all), (1, 4));
        assert_eq!(r.percent(), 25);
        assert_eq!(r.missing, ["a.many[one]", "a.many[other]", "a.of"]);
    }

    #[test]
    fn the_places_of_the_values_are_checked() {
        assert!(flaws("a.of = {name} : onglet {place}\na.many[one] = un onglet\n").is_empty());
        for bad in ["a.of = {name}", "a.of = {name} {place} {n}", "a.of = {name} {place", "a.of = {name} {place} }"] {
            assert_eq!(flaws(bad).len(), 1, "{bad}");
        }
        for bad in
            ["a.close =", "a.close = \\s", "a.close = a\\tb", "a.close = a\u{1}b", "a.many[other] = tabs", "a.many = x"]
        {
            assert_eq!(flaws(bad).len(), 1, "{bad:?}");
        }
    }

    #[test]
    fn a_file_with_a_wrong_head_is_refused_whole() {
        let ok = format!("{HEAD}a.close = x");
        assert!(read(&ok, &small()).is_ok());
        assert!(read(&format!("\u{feff}{}", ok.replace('\n', "\r\n")), &small()).is_ok(), "as Notepad writes it");
        for (a, b) in [
            ("@format = 1", "@format = 2"),
            ("@format = 1", ""),
            ("@code = xx", "@code = ../x"),
            ("@code = xx", ""),
            ("@name = X", "@name ="),
            ("@plural = one", "@plural = two"),
        ] {
            assert!(read(&ok.replace(a, b), &small()).is_err(), "{b:?}");
        }
        assert!(read("", &small()).is_err());
    }

    #[test]
    fn codes_are_names_and_never_paths() {
        assert!(["fr", "pt-BR", "zh-Hant", "qps"].iter().all(|c| is_code(c)));
        assert!(["", "f", "FR", "fr/", "..", "fr-", "fr-a", "c:fr", "fr.lang", "french"].iter().all(|c| !is_code(c)));
    }

    #[test]
    fn numbers_take_the_form_of_their_language() {
        use Form::*;
        let is =
            |p: Plural, all: &[(usize, Form)]| all.iter().for_each(|&(n, f)| assert_eq!(p.form(n), f, "{p:?} {n}"));
        is(Plural::Same, &[(1, Other)]);
        is(Plural::One, &[(0, Other), (1, One), (2, Other)]);
        is(Plural::ZeroOne, &[(0, One), (1, One), (2, Other)]);
        is(Plural::Slavic, &[(1, One), (3, Few), (5, Many), (11, Many), (12, Many), (21, One), (22, Few), (111, Many)]);
        is(Plural::Polish, &[(1, One), (4, Few), (12, Many), (21, Many), (22, Few)]);
        is(Plural::Czech, &[(1, One), (2, Few), (5, Other), (0, Other)]);
        is(Plural::Slovenian, &[(1, One), (2, Two), (3, Few), (5, Other), (101, One)]);
        is(Plural::Romanian, &[(1, One), (0, Few), (19, Few), (20, Other), (101, Few)]);
        is(Plural::Lithuanian, &[(1, One), (2, Few), (11, Other), (21, One), (30, Other)]);
        is(Plural::Dual, &[(1, One), (2, Two), (3, Other)]);
        is(Plural::Arabic, &[(0, Zero), (1, One), (2, Two), (3, Few), (11, Many), (100, Other), (103, Few)]);
        for (name, p) in Plural::ALL {
            assert_eq!(p.name(), name);
            assert!((0..300).all(|n| p.forms().contains(&p.form(n))), "{name} gives a form that it does not ask for");
        }
        assert!(Form::NAMES.iter().all(|(n, f)| f.name() == *n));
    }

    /// One test for all that changes the language: it is the same for the whole program.
    #[test]
    fn a_language_is_used_then_left() {
        let (c, r) = read(&pseudo(), english()).expect("the language of the tests");
        assert!(r.wrong.is_empty() && r.missing.is_empty(), "{:?} {:?}", r.wrong.first(), r.missing.first());
        speak(Some(c));
        record(true);
        let close = text("common.close");
        let group = filled("workspaces.group.named", &[("name", &"{x} é")]);
        let outer = filled("workspaces.is-restored", &[("content", &group)]);
        let tabs = counted("count.tabs", 1, &[]);
        let back: Vec<String> = [close, &group, &outer, &tabs, "other"].iter().map(|t| english_of(t)).collect();
        record(false);
        assert_eq!(english_of(close), close, "nothing is remembered any more");
        speak(None);
        assert!(close.starts_with('[') && close != "Close");
        assert!(group.contains("{x} é"), "a value is not read again");
        assert_eq!(
            back,
            [
                "Close",
                "Group \u{201c}{x} é\u{201d}",
                "Group \u{201c}{x} é\u{201d} \u{b7} being restored",
                "1 tab",
                "other"
            ]
        );
        // A language that says little.
        let (c, _) = read(&format!("{HEAD}common.close = Fermer\n"), english()).expect("a good head");
        speak(Some(c));
        let said = (text("common.close"), text("common.cancel"), counted("count.tabs", 3, &[]));
        speak(None);
        assert_eq!(said, ("Fermer", "Cancel", "3 tabs".into()));
        assert_eq!(text("common.close"), "Close");
    }

    #[test]
    fn a_new_file_only_waits_for_its_texts() {
        let t = template("fr", "Français", Plural::ZeroOne);
        let (c, r) = read(&t, english()).expect("the head is there");
        assert_eq!((c.head.code.as_str(), c.head.plural, c.head.complete), ("fr", Plural::ZeroOne, false));
        assert!(r.wrong.is_empty() && r.done == 0);
        // Written as it asks, it is complete.
        let filled: String = t
            .lines()
            .map(|l| {
                l.strip_prefix("# ").filter(|l| l.ends_with(" =")).map_or(String::new(), |l| l.to_owned() + " x\n")
            })
            .collect();
        assert_eq!(filled.lines().count(), r.all);
    }
}
