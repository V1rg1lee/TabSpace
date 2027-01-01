//! Conditions of a rule, about what is known of a window when it opens.
//!
//! The title is compared in memory and forgotten: only what the user wrote in the condition is ever kept.

use super::rules::Facts;
use std::fmt;

/// A rule with more of them could not be read by anyone.
pub const MOST: usize = 8;
/// Longest text of a condition, in characters.
const LONGEST: usize = 120;

/// What a condition looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Subject {
    #[default]
    Title,
    /// File name of the program.
    Program,
    /// Identifier of the application in Windows (AppUserModelID).
    App,
    Class,
    /// One of [`Kind::ALL`].
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Test {
    #[default]
    Contains,
    Is,
    Starts,
    Ends,
    /// With `*` for any text and `?` for one character.
    Like,
}

/// Kind of window, from facts that Windows documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Of an application installed as a package, as those of the Store are.
    Package,
    /// A site opened as an application by a browser.
    Web,
    Terminal,
    /// A folder in Explorer.
    Folder,
    /// It cannot be resized. Rules leave such a window alone unless one of them asks for it.
    Fixed,
}

/// Names in the files, and keys of the texts.
impl Subject {
    pub const ALL: [(&str, Self); 5] = [
        ("title", Self::Title),
        ("program", Self::Program),
        ("application", Self::App),
        ("class", Self::Class),
        ("kind", Self::Kind),
    ];
}

impl Test {
    pub const ALL: [(&str, Self); 5] = [
        ("contains", Self::Contains),
        ("is", Self::Is),
        ("starts", Self::Starts),
        ("ends", Self::Ends),
        ("like", Self::Like),
    ];
}

impl Kind {
    pub const ALL: [(&str, Self); 5] = [
        ("package", Self::Package),
        ("web", Self::Web),
        ("terminal", Self::Terminal),
        ("folder", Self::Folder),
        ("fixed", Self::Fixed),
    ];

    fn holds(self, w: &Facts) -> bool {
        let class = |all: &[&str]| all.iter().any(|c| w.id.class.eq_ignore_ascii_case(c));
        match self {
            Self::Package => w.id.is_packaged(),
            Self::Web => w.id.model.to_ascii_lowercase().contains("._crx_"),
            Self::Terminal => class(&["ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS", "mintty"]),
            Self::Folder => class(&["CabinetWClass"]),
            Self::Fixed => w.passing,
        }
    }
}

pub fn word<T: Copy + PartialEq>(all: &[(&'static str, T)], it: T) -> &'static str {
    all.iter().find(|a| a.1 == it).map_or("", |a| a.0)
}

pub fn value<T: Copy>(all: &[(&'static str, T)], word: &str) -> Option<T> {
    all.iter().find(|a| a.0 == word).map(|a| a.1)
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Condition {
    pub subject: Subject,
    /// Without effect on a kind.
    pub test: Test,
    /// True when it does not hold.
    pub not: bool,
    pub text: String,
}

impl Condition {
    pub fn clean(text: &str) -> String {
        let flat: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(LONGEST).collect();
        flat.trim().to_owned()
    }

    pub fn is_usable(&self) -> bool {
        match self.subject {
            Subject::Kind => value(&Kind::ALL, &self.text).is_some(),
            // Any text at all would fit.
            _ => self.text.chars().any(|c| self.test != Test::Like || !matches!(c, '*' | '?' | ' ')),
        }
    }

    pub fn holds(&self, w: &Facts) -> bool {
        let of = match self.subject {
            Subject::Title => &w.title,
            Subject::Program => &w.id.program,
            Subject::App => &w.id.model,
            Subject::Class => &w.id.class,
            Subject::Kind => return value(&Kind::ALL, &self.text).is_some_and(|k| k.holds(w) != self.not),
        };
        let (of, text) = (of.to_lowercase(), self.text.to_lowercase());
        let yes = match self.test {
            Test::Contains => of.contains(&text),
            Test::Is => of.trim() == text,
            Test::Starts => of.trim_start().starts_with(&text),
            Test::Ends => of.trim_end().ends_with(&text),
            Test::Like => like(&of, &text),
        };
        yes != self.not
    }

    /// From a line such as `title contains Invoice` or `not kind web`. What it does not understand gives a condition that is
    /// not usable: a rule never applies to more windows because a part of it was lost.
    pub fn read(line: &str) -> Self {
        let (not, rest) = line.strip_prefix("not ").map_or((false, line), |r| (true, r));
        let mut words = rest.splitn(3, ' ');
        let none = Self { not, ..Self::default() };
        let Some(subject) = words.next().and_then(|w| value(&Subject::ALL, w)) else { return none };
        let Some(second) = words.next() else { return none };
        let rest = words.next().unwrap_or_default();
        if subject == Subject::Kind {
            return Self { subject, not, text: second.to_owned(), ..Self::default() };
        }
        let Some(test) = value(&Test::ALL, second) else { return none };
        Self { subject, test, not, text: Self::clean(rest) }
    }

    /// For the user.
    pub fn sentence(&self) -> String {
        let value = match self.subject {
            Subject::Kind => super::text::of("rules.kind", &self.text).to_owned(),
            _ => self.text.clone(),
        };
        let subject = super::text::of("rules.subject", word(&Subject::ALL, self.subject));
        let test = if self.subject == Subject::Kind { Test::Is } else { self.test };
        match (test, self.not) {
            (Test::Contains, false) => tr!("rules.test.contains", subject = subject, text = value),
            (Test::Contains, true) => tr!("rules.test-not.contains", subject = subject, text = value),
            (Test::Is, false) => tr!("rules.test.is", subject = subject, text = value),
            (Test::Is, true) => tr!("rules.test-not.is", subject = subject, text = value),
            (Test::Starts, false) => tr!("rules.test.starts", subject = subject, text = value),
            (Test::Starts, true) => tr!("rules.test-not.starts", subject = subject, text = value),
            (Test::Ends, false) => tr!("rules.test.ends", subject = subject, text = value),
            (Test::Ends, true) => tr!("rules.test-not.ends", subject = subject, text = value),
            (Test::Like, false) => tr!("rules.test.like", subject = subject, text = value),
            (Test::Like, true) => tr!("rules.test-not.like", subject = subject, text = value),
        }
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.not {
            f.write_str("not ")?;
        }
        f.write_str(word(&Subject::ALL, self.subject))?;
        if self.subject != Subject::Kind {
            write!(f, " {}", word(&Test::ALL, self.test))?;
        }
        write!(f, " {}", self.text)
    }
}

/// True if `text` is what `pattern` describes, from one end to the other. Its time never grows faster than the product of
/// their lengths: a title comes from anyone.
fn like(text: &str, pattern: &str) -> bool {
    let (t, p): (Vec<char>, Vec<char>) = (text.chars().collect(), pattern.chars().collect());
    let (mut i, mut j) = (0, 0);
    // Last star, and the first character it has not taken yet.
    let mut star: Option<(usize, usize)> = None;
    while i < t.len() {
        if j < p.len() && p[j] == '*' {
            star = Some((j, i));
            j += 1;
        } else if j < p.len() && (p[j] == '?' || p[j] == t[i]) {
            (i, j) = (i + 1, j + 1);
        } else if let Some((s, from)) = star {
            star = Some((s, from + 1));
            (i, j) = (from + 1, s + 1);
        } else {
            return false;
        }
    }
    p[j..].iter().all(|c| *c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::app_id::AppId;

    fn window(title: &str, class: &str, model: &str) -> Facts {
        let id = AppId { program: "App.exe".into(), model: model.into(), class: class.into() };
        Facts { id, title: title.into(), ..Facts::default() }
    }

    #[test]
    fn each_test_ignores_case_and_can_be_turned_round() {
        let w = window("Invoice 2026-11 - Writer", "Main", "");
        for (line, yes) in [
            ("title contains INVOICE", true),
            ("title is invoice", false),
            ("title is Invoice 2026-11 - Writer", true),
            ("title starts inv", true),
            ("title ends writer", true),
            ("title like invoice ????-?? - *", true),
            ("title like invoice", false),
            ("program is app.exe", true),
            ("class is main", true),
            ("application contains x", false),
        ] {
            let c = Condition::read(line);
            assert!(c.is_usable() && c.to_string() == line, "{line}: {c:?}");
            assert_eq!(c.holds(&w), yes, "{line}");
            assert_eq!(Condition::read(&format!("not {line}")).holds(&w), !yes, "not {line}");
        }
    }

    #[test]
    fn kinds_come_from_what_windows_says() {
        let of = |w: &Facts| -> Vec<&str> {
            Kind::ALL.iter().map(|k| k.0).filter(|k| Condition::read(&format!("kind {k}")).holds(w)).collect()
        };
        assert_eq!(
            of(&window("", "CASCADIA_HOSTING_WINDOW_CLASS", "Microsoft.Terminal_abc!App")),
            ["package", "terminal"]
        );
        assert_eq!(of(&window("", "Chrome_WidgetWin_", "MSEdge._crx_abc")), ["web"]);
        assert_eq!(of(&window("", "CabinetWClass", "")), ["folder"]);
        assert_eq!(of(&Facts { passing: true, ..window("", "Main", "") }), ["fixed"]);
        assert!(Condition::read("not kind web").holds(&window("", "Main", "")));
    }

    #[test]
    fn what_is_not_understood_never_holds_a_rule() {
        for line in [
            "",
            "title",
            "title contains",
            "colour is red",
            "title near x",
            "kind",
            "kind boat",
            "title like **",
            "not",
        ] {
            assert!(!Condition::read(line).is_usable(), "{line}");
        }
        assert_eq!(Condition::read(&format!("title is {}", "x".repeat(900))).text.len(), LONGEST);
    }

    #[test]
    fn a_pattern_answers_at_once_whatever_the_title() {
        assert!(like("", "") && like("", "*") && !like("", "?") && like("abc", "a*c") && !like("abc", "a*b"));
        assert!(like("aab", "*ab") && like("a*b", "a?b"));
        let start = std::time::Instant::now();
        assert!(!like(&"a".repeat(4000), &format!("{}b", "a*".repeat(50))));
        assert!(start.elapsed().as_secs() < 2);
    }
}
