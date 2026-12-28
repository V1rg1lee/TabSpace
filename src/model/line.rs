//! The command line: `tabspace-cli tabs next`, `tabspace-cli spaces switch Work`, `tabspace-cli groups list --json`.
//!
//! A noun, then a verb: together, the name of a command of [`super::command`]. The program that asks and the one that
//! answers read the words with this same module: neither trusts the other.

use super::command::{self, ALL, Arg, Care, Category, Command, Id, Needs, Takes};
use super::text;

/// Result given to the shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Done = 0,
    /// The command exists, but could not run.
    Refused = 1,
    /// The words mean nothing.
    Usage = 2,
    NotRunning = 3,
    NoAnswer = 4,
    /// `--yes` is missing.
    Unconfirmed = 5,
}

impl Code {
    pub const fn from_number(n: u8) -> Option<Self> {
        Some(match n {
            0 => Self::Done,
            1 => Self::Refused,
            2 => Self::Usage,
            3 => Self::NotRunning,
            4 => Self::NoAnswer,
            5 => Self::Unconfirmed,
            _ => return None,
        })
    }
}

/// Lists that change nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    Tabs,
    Groups,
    Spaces,
    Workspaces,
}

/// What is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    Usage,
    Version,
    /// Every command, or those of a category.
    Commands(Option<Category>),
    Help(Id),
    List(List),
    /// Whether a command could run now.
    Check(Id, Option<String>),
    Run(Id, Option<String>),
    /// Languages of the interface that were found.
    Languages,
    /// What is wrong in a language file.
    CheckLanguage(String),
    /// Writes a file to translate: code, way of counting, name.
    NewLanguage(String, String, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub what: What,
    pub json: bool,
    /// Titles of the windows: they may say what the user works on.
    pub titles: bool,
    pub yes: bool,
    /// Group to act on, instead of the one in use.
    pub group: Option<String>,
}

/// Separates the words between the two programs. No shell gives it.
pub const SPLIT: char = '\u{1f}';
/// Longest request, in bytes.
pub const LONGEST: usize = 4096;

const NOUNS: [(&str, Category); 4] = [
    ("tab", Category::Tabs),
    ("group", Category::Groups),
    ("space", Category::Spaces),
    ("workspace", Category::Workspaces),
];

/// Words of the examples, with the key of what they do. An empty one leaves a line.
const USAGE: [(&str, &str); 18] = [
    ("command list", "cli.usage.command-list"),
    ("command help NAME", "cli.usage.command-help"),
    ("command check NAME", "cli.usage.command-check"),
    ("command run NAME [TARGET]", "cli.usage.command-run"),
    ("", ""),
    ("tabs list", "cli.usage.tabs-list"),
    ("groups list", "cli.usage.groups-list"),
    ("spaces list", "cli.usage.spaces-list"),
    ("workspaces list", "cli.usage.workspaces-list"),
    ("", ""),
    ("tabs next", "tabs.next"),
    ("spaces switch Work", "spaces.switch Work"),
    ("mission-control", "mission-control.open"),
    ("palette", "palette.open"),
    ("", ""),
    ("language list", "cli.usage.language-list"),
    ("language check FILE", "cli.usage.language-check"),
    ("language new CODE FORMS NAME", "cli.usage.language-new"),
];
const OPTIONS: [(&str, &str); 4] = [
    ("--json", "cli.usage.json"),
    ("--titles", "cli.usage.titles"),
    ("--group NAME", "cli.usage.group"),
    ("--yes", "cli.usage.yes"),
];

/// What `--help` prints.
pub fn usage() -> String {
    let mut out = format!("{}\n\n", tr!("cli.usage", example = "tabspace-cli <what> <verb> [target] [options]"));
    for (words, key) in USAGE {
        // The short forms say the command they stand for.
        let what = match key {
            "" => String::new(),
            k if k.starts_with("cli.") => text::text(k).to_owned(),
            command => tr!("cli.usage.short-for", command = format!("command run {command}")),
        };
        out += format!("  {words:<30}{what}").trim_end();
        out.push('\n');
    }
    out += &format!("\n{}\n\n{}\n", tr!("cli.usage.target"), tr!("cli.usage.options"));
    for (words, key) in OPTIONS {
        out += &format!("  {words:<14}{}\n", text::text(key));
    }
    out + "\n" + tr!("cli.usage.results") + "\n" + tr!("cli.usage.never-starts")
}

/// Reads the words. An error is a sentence for the user.
pub fn parse(args: &[String]) -> Result<Request, String> {
    let mut r = Request { what: What::Usage, json: false, titles: false, yes: false, group: None };
    let mut words: Vec<&str> = Vec::new();
    let mut all = args.iter().map(String::as_str);
    let mut help = args.is_empty();
    let mut version = false;
    while let Some(a) = all.next() {
        match a {
            "--" => words.extend(all.by_ref()),
            "--json" => r.json = true,
            "--titles" => r.titles = true,
            "--yes" => r.yes = true,
            "--help" | "-h" => help = true,
            "--version" => version = true,
            "--group" => r.group = Some(all.next().ok_or(tr!("cli.error.group-name"))?.to_owned()),
            _ if a.starts_with("--") => return Err(tr!("cli.error.no-option", option = a)),
            _ => words.push(a),
        }
    }
    if args.iter().any(|a| a.chars().any(char::is_control)) {
        return Err(tr!("cli.error.untypeable").into());
    }
    if help || version {
        r.what = if version { What::Version } else { What::Usage };
        return Ok(r);
    }
    r.what = what(&words)?;
    let listed = matches!(r.what, What::List(List::Tabs));
    if r.titles && !listed {
        return Err(tr!("cli.error.titles").into());
    }
    Ok(r)
}

fn what(words: &[&str]) -> Result<What, String> {
    let (noun, rest) = words.split_first().ok_or(tr!("cli.error.nothing"))?;
    let noun = NOUNS.iter().find(|n| n.0 == *noun).map_or_else(|| (*noun).to_owned(), |n| format!("{}s", n.0));
    let alone = |w: What| if rest.len() == 1 { Ok(w) } else { Err(tr!("cli.error.list-alone", noun = noun)) };
    match (noun.as_str(), rest) {
        ("command" | "commands", _) => about_commands(rest),
        ("tabs", ["list", ..]) => alone(What::List(List::Tabs)),
        ("groups", ["list", ..]) => alone(What::List(List::Groups)),
        ("spaces", ["list", ..]) => alone(What::List(List::Spaces)),
        ("workspaces", ["list", ..]) => alone(What::List(List::Workspaces)),
        ("language" | "languages", ["list"]) => Ok(What::Languages),
        ("language", ["check", path @ ..]) if !path.is_empty() => Ok(What::CheckLanguage(path.join(" "))),
        ("language", ["new", code, plural, name @ ..]) if !name.is_empty() => {
            Ok(What::NewLanguage((*code).to_owned(), (*plural).to_owned(), name.join(" ")))
        }
        ("language" | "languages", _) => Err(tr!("cli.error.language-verb").into()),
        ("mission-control" | "palette", []) => run(&format!("{noun}.open"), &[]),
        (_, []) if ALL.iter().any(|c| c.name.split('.').next() == Some(&noun)) => {
            let verbs = ALL.iter().filter_map(|c| c.name.split_once('.')).filter(|n| n.0 == noun).map(|n| n.1);
            let list = if NOUNS.iter().any(|n| noun.starts_with(n.0)) { "list, " } else { "" };
            Err(tr!(
                "cli.error.needs-verb",
                noun = noun,
                verbs = list.to_owned() + &verbs.collect::<Vec<_>>().join(", ")
            ))
        }
        (_, []) => run(&noun, &[]),
        (_, [verb, target @ ..]) => run(&format!("{noun}.{verb}"), target),
    }
}

fn about_commands(rest: &[&str]) -> Result<What, String> {
    match rest {
        ["list"] => Ok(What::Commands(None)),
        ["list", of] => {
            let c = Category::ALL.into_iter().find(|c| c.name().eq_ignore_ascii_case(of));
            c.map(|c| What::Commands(Some(c))).ok_or_else(|| {
                let all: Vec<String> = Category::ALL.iter().map(|c| c.name().to_owned()).collect();
                tr!("cli.error.no-category", of = of, name = all.join(", "))
            })
        }
        ["help", name] => known(name).map(|c| What::Help(c.id)),
        ["check", name, target @ ..] => match run(name, target)? {
            What::Run(id, target) => Ok(What::Check(id, target)),
            other => Ok(other),
        },
        ["run", name, target @ ..] => run(name, target),
        _ => Err(tr!("cli.error.command-verb").into()),
    }
}

fn known(name: &str) -> Result<&'static Command, String> {
    command::find(name).ok_or_else(|| {
        command::closest(name).map_or_else(
            || tr!("cli.error.unknown", name = name),
            |c| tr!("cli.error.unknown-near", name = name, near = c),
        )
    })
}

/// `target`: words that the shell may have cut, `spaces switch My work`.
fn run(name: &str, target: &[&str]) -> Result<What, String> {
    let c = known(name)?;
    let target = Some(target.join(" ")).filter(|t| !t.trim().is_empty());
    match (c.takes, &target) {
        (Takes::Nothing, Some(t)) => return Err(tr!("cli.error.takes-nothing", command = c.name, given = t)),
        (Takes::Nothing, None) => {}
        (Takes::Word(all), t) if t.as_ref().is_none_or(|t| Arg::parse(c.takes, t).is_none()) => {
            let all: Vec<&str> = all.iter().map(|w| w.0).collect();
            return Err(tr!("cli.error.words", command = c.name, words = all.join(", ")));
        }
        (Takes::Place, Some(t)) if Arg::parse(c.takes, t).is_none() => {
            return Err(tr!("cli.error.number", command = c.name));
        }
        (takes, None) => {
            return Err(tr!("cli.error.needs", command = c.name, target = takes.title()));
        }
        _ => {}
    }
    Ok(What::Run(c.id, target))
}

/// Which one of a list a target names. `all`: names and identifiers, in the order of the list.
pub fn pick(target: &str, all: &[(String, String)]) -> Result<usize, String> {
    let target = target.trim();
    if let Some(id) = target.strip_prefix("id:") {
        return all
            .iter()
            .position(|a| a.1.eq_ignore_ascii_case(id))
            .ok_or_else(|| tr!("cli.error.no-identifier").into());
    }
    let plain = super::search::plain(target);
    let same: Vec<usize> = (0..all.len()).filter(|&i| super::search::plain(&all[i].0) == plain).collect();
    match same[..] {
        [one] => Ok(one),
        // A name that looks like a number goes first: the user gave it.
        [] => {
            let n = target.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|n| *n < all.len());
            n.ok_or_else(|| tr!("cli.error.not-named", given = target))
        }
        _ => Err(tr!("cli.error.several-named", count = same.len(), given = target)),
    }
}

/// A text for JSON, with its quotes.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            c if c.is_control() => out += &format!("\\u{:04x}", u32::from(c)),
            c => out.push(c),
        }
    }
    out + "\""
}

/// Value of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Text(String),
    Number(usize),
    Flag(bool),
}

/// A list, for a person or for a program.
pub fn table(heads: &[&str], rows: &[Vec<Cell>], json: bool) -> String {
    if json {
        let value = |c: &Cell| match c {
            Cell::Text(t) => quoted(t),
            Cell::Number(n) => n.to_string(),
            Cell::Flag(f) => f.to_string(),
        };
        let object = |r: &Vec<Cell>| {
            let all: Vec<String> = heads.iter().zip(r).map(|(h, c)| format!("{}: {}", quoted(h), value(c))).collect();
            format!("  {{{}}}", all.join(", "))
        };
        let all: Vec<String> = rows.iter().map(object).collect();
        return if all.is_empty() { "[]".into() } else { format!("[\n{}\n]", all.join(",\n")) };
    }
    let text = |c: &Cell| match c {
        Cell::Text(t) => t.clone(),
        Cell::Number(n) => n.to_string(),
        Cell::Flag(f) => if *f { "yes" } else { "" }.to_owned(),
    };
    let mut lines: Vec<Vec<String>> = vec![heads.iter().map(|h| h.to_uppercase()).collect()];
    lines.extend(rows.iter().map(|r| r.iter().map(text).collect()));
    let width = |i: usize| lines.iter().map(|l| l[i].chars().count()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..heads.len()).map(width).collect();
    let line = |l: &Vec<String>| {
        let cells: Vec<String> = l.iter().zip(&widths).map(|(c, w)| format!("{c:<w$}")).collect();
        cells.join("  ").trim_end().to_owned()
    };
    lines.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// Answer to a command that ran, or did not.
pub fn result(json: bool, what: &str, text: &str) -> String {
    if json { format!("{{\"result\": {}, \"message\": {}}}", quoted(what), quoted(text)) } else { text.to_owned() }
}

/// A program reads the same words whatever the language.
fn said(key: &str, json: bool) -> String {
    if json { text::in_english(key) } else { text::text(key) }.to_owned()
}

/// List of the commands.
pub fn commands(of: Option<Category>, json: bool) -> String {
    let all = ALL.iter().filter(|c| of.is_none_or(|o| o == c.category));
    let say = |key: &str| said(key, json);
    let row = |c: &Command| {
        let mut cells =
            vec![Cell::Text(c.name.into()), Cell::Text(say(c.takes.key())), Cell::Text(say(&c.text_key("title")))];
        if json {
            cells.push(Cell::Text(say(c.category.key())));
            cells.push(Cell::Text(say(&c.text_key("about"))));
            cells.push(Cell::Flag(c.care == Care::Deliberate));
            cells.push(Cell::Flag(c.later));
        }
        cells
    };
    let heads = ["name", "target", "title", "category", "about", "confirmation", "continues"];
    table(if json { &heads } else { &heads[..3] }, &all.map(row).collect::<Vec<_>>(), json)
}

/// Everything about one command.
pub fn help(id: Id, json: bool) -> String {
    let c = id.get();
    let words = match c.takes {
        Takes::Word(all) => all.iter().map(|w| w.0).collect::<Vec<_>>().join(", "),
        _ => String::new(),
    };
    let needs = match c.needs {
        Needs::Nothing => "",
        Needs::Group => "cli.needs.group",
        Needs::ChosenTabs => "cli.needs.tabs",
        Needs::Spaces => "cli.needs.spaces",
        Needs::GroupAndSpaces => "cli.needs.group-and-spaces",
    };
    let (needs, target, category) = (said(needs, json), said(c.takes.key(), json), said(c.category.key(), json));
    let (title, about) = (said(&c.text_key("title"), json), said(&c.text_key("about"), json));
    let undo = c.undone_by.map_or("", |u| u.get().name);
    let rows = [
        ("name", c.name),
        ("title", &title),
        ("about", &about),
        ("category", &category),
        ("target", &target),
        ("choices", &words),
        ("needs", &needs),
        ("confirmation", if c.care == Care::Deliberate { "--yes" } else { "" }),
        ("undone by", undo),
        ("default shortcut", if c.shortcut == "none" { "" } else { c.shortcut }),
    ];
    if json {
        let all: Vec<String> = rows.iter().map(|r| format!("{}: {}", quoted(r.0), quoted(r.1))).collect();
        return format!("{{{}}}", all.join(", "));
    }
    let said = rows.iter().filter(|r| !r.1.is_empty());
    said.map(|r| format!("{:<17} {}", r.0, r.1)).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Request, String> {
        parse(&line.split(' ').filter(|w| !w.is_empty()).map(str::to_owned).collect::<Vec<_>>())
    }
    fn ran(line: &str) -> (&'static str, Option<String>) {
        match read(line).map(|r| r.what) {
            Ok(What::Run(id, target)) => (id.get().name, target),
            other => panic!("{line}: {other:?}"),
        }
    }

    #[test]
    fn a_noun_and_a_verb_name_a_command() {
        for (line, want) in [
            ("tabs next", "tabs.next"),
            ("tab last-used", "tabs.last-used"),
            ("command run tabs.next", "tabs.next"),
            ("tabs.next", "tabs.next"),
            ("mission-control", "mission-control.open"),
            ("palette", "palette.open"),
            ("workspace undo", "workspaces.undo"),
        ] {
            assert_eq!(ran(line), (want, None), "{line}");
        }
        assert_eq!(ran("spaces switch My work"), ("spaces.switch", Some("My work".into())));
        assert_eq!(ran("workspace restore Coding"), ("workspaces.restore", Some("Coding".into())));
        assert_eq!(ran("tabs go-to 3"), ("tabs.go-to", Some("3".into())));
        assert_eq!(ran("spaces switch -- --json"), ("spaces.switch", Some("--json".into())));
    }

    #[test]
    fn every_command_can_be_typed() {
        for c in ALL {
            let target = match c.takes {
                Takes::Nothing => "",
                Takes::Word(all) => all[0].0,
                _ => "1",
            };
            let line = format!("{} {target}", c.name.replace('.', " "));
            assert_eq!(ran(&line).0, c.name);
        }
    }

    #[test]
    fn options_go_anywhere() {
        let r = read("--json tabs list --titles").expect("list");
        assert!(r.json && r.titles && !r.yes && r.what == What::List(List::Tabs));
        let r = read("tabs close --yes --group Work").expect("close");
        assert!(r.yes && r.group.as_deref() == Some("Work"));
        assert_eq!(read("").map(|r| r.what), Ok(What::Usage));
        assert_eq!(read("tabs list --help").map(|r| r.what), Ok(What::Usage));
        assert_eq!(read("command list spaces").map(|r| r.what), Ok(What::Commands(Some(Category::Spaces))));
        assert_eq!(read("command check tabs.next").map(|r| r.what), Ok(What::Check(Id::NextTab, None)));
    }

    #[test]
    fn wrong_words_are_explained() {
        for (line, want) in [
            ("tabs nxt", "Did you mean tabs.next?"),
            ("tabs", "needs a verb: list, next"),
            ("format c:", "no command format.c:"),
            ("tabs next now", "takes nothing"),
            ("groups color octarine", "none, red"),
            ("groups color", "none, red"),
            ("spaces switch", "needs a Space"),
            ("tabs go-to zero", "takes a number"),
            ("groups list --titles", "goes with: tabs list"),
            ("groups list now", "takes nothing more"),
            ("tabs next --fast", "no option --fast"),
            ("tabs next --group", "--group needs"),
            ("command fly", "list, help NAME"),
            ("command list food", "no category food"),
        ] {
            let e = read(line).expect_err(line);
            assert!(e.contains(want), "{line}: {e}");
        }
        assert!(parse(&["spaces".into(), "switch".into(), "a\u{1f}b".into()]).is_err(), "a separator inside a word");
    }

    #[test]
    fn a_target_is_a_name_a_number_or_an_identifier() {
        let all = [("Work", "a1"), ("Été", "b2"), ("Work", "c3"), ("2", "d4")];
        let all = all.map(|(n, i)| (n.to_owned(), i.to_owned()));
        assert_eq!(pick("ete", &all), Ok(1));
        assert_eq!(pick("1", &all), Ok(0));
        assert_eq!(pick("2", &all), Ok(3), "a name before a number");
        assert_eq!(pick("id:C3", &all), Ok(2));
        assert!(pick("work", &all).is_err_and(|e| e.starts_with("2 things")));
        for bad in ["0", "5", "other", "id:zz", ""] {
            assert!(pick(bad, &all).is_err(), "{bad}");
        }
    }

    #[test]
    fn lists_are_read_by_people_and_programs() {
        let rows = [
            vec![Cell::Number(1), Cell::Text("A \"b\"\\\n".into()), Cell::Flag(true)],
            vec![Cell::Number(10), Cell::Text(String::new()), Cell::Flag(false)],
        ];
        let heads = ["n", "name", "on"];
        assert_eq!(
            table(&heads, &rows, true),
            "[\n  {\"n\": 1, \"name\": \"A \\\"b\\\"\\\\\\n\", \"on\": true},\n  {\"n\": 10, \"name\": \"\", \"on\": false}\n]"
        );
        assert!(table(&heads, &rows[1..], false).starts_with("N   NAME  ON\n10"));
        assert_eq!(table(&heads, &[], true), "[]");
        assert_eq!(quoted("\u{7}"), "\"\\u0007\"");
        assert_eq!(result(true, "done", "a\"b"), "{\"result\": \"done\", \"message\": \"a\\\"b\"}");
    }

    #[test]
    fn help_says_what_matters() {
        let text = help(Id::Dissolve, false);
        assert!(text.contains("groups.restore-dissolved") && !text.contains("choices"), "{text}");
        assert!(help(Id::CloseTab, false).contains("--yes") && help(Id::ColorTab, true).contains("teal"));
        assert_eq!(commands(None, false).lines().count(), ALL.len() + 1);
        assert!(commands(Some(Category::Spaces), true).contains("\"spaces.next\""));
    }

    #[test]
    fn the_codes_are_read_back() {
        for n in 0..=5 {
            assert_eq!(Code::from_number(n).map(|c| c as u8), Some(n));
        }
        assert_eq!(Code::from_number(6), None);
    }
}
