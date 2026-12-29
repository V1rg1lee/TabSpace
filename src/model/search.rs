//! Finding something with a few letters: shared by the palette and by Mission Control.

use super::text::Direction;

/// Keep the existing byte limit for LTR input. For Arabic, count Unicode scalars
/// so a letter does not consume two positions just because it takes two UTF-8 bytes.
pub(crate) fn append(query: &str, c: char, limit: usize, direction: Direction) -> Option<String> {
    let used = match direction {
        Direction::Ltr => query.len(),
        Direction::Rtl => query.chars().count(),
    };
    (used < limit && !c.is_control()).then(|| format!("{query}{c}"))
}

/// The palette and Mission Control only edit the end. In Arabic, remove the final
/// base and its vowel signs together. This covers Arabic vocalization, not general
/// grapheme segmentation. Other languages keep their single-scalar backspace.
pub(crate) fn backspace(query: &str, direction: Direction) -> Option<String> {
    let mut chars = query.char_indices().rev();
    let (mut cut, mut c) = chars.next()?;
    if direction == Direction::Rtl {
        while matches!(c, '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6dc}'
            | '\u{6df}'..='\u{6e4}' | '\u{6e7}'..='\u{6e8}' | '\u{6ea}'..='\u{6ed}')
        {
            let Some(previous) = chars.next() else { break };
            (cut, c) = previous;
        }
    }
    Some(query[..cut].to_owned())
}

/// Lower case, without the accents of the Latin alphabet: "Éditeur" is found by "editeur".
pub fn plain(text: &str) -> String {
    let base = |c: char| match c {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c => c,
    };
    text.chars().flat_map(char::to_lowercase).map(base).collect()
}

fn parts(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

/// True if a word of `text` starts with `word`. Both are plain.
pub fn starts_a_word(text: &str, word: &str) -> bool {
    text.starts_with(word) || parts(text).any(|w| w.starts_with(word))
}

/// How something was found. The best first: a doubtful match never goes before a sure one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    Whole,
    Start,
    /// Start of a word.
    Word,
    /// First letters of the words: `mtr` for "Move the tab right".
    Initials,
    Inside,
    /// Letters in the right order, with others between them.
    Scattered,
}

/// Something that can be found, made plain once for many searches.
#[derive(Debug, Clone, Default)]
pub struct Entry {
    name: String,
    initials: String,
    /// Other words that mean the same.
    others: String,
}

/// Words that nobody counts when they shorten a name.
const SMALL: [&str; 10] = ["a", "the", "to", "of", "or", "and", "into", "it", "with", "in"];
/// Letters scattered in a name mean something only if there are enough of them.
const SCATTERED: usize = 3;

impl Entry {
    pub fn new(name: &str, others: &str) -> Self {
        let name = plain(name);
        let initials = parts(&name).filter(|w| !SMALL.contains(w)).filter_map(|w| w.chars().next()).collect();
        Self { initials, name, others: plain(others) }
    }

    fn fit(&self, word: &str) -> Option<Fit> {
        let n = &self.name;
        if n == word {
            Some(Fit::Whole)
        } else if n.starts_with(word) {
            Some(Fit::Start)
        } else if starts_a_word(n, word) {
            Some(Fit::Word)
        } else if word.len() > 1 && self.initials.starts_with(word) {
            Some(Fit::Initials)
        } else if n.contains(word) {
            Some(Fit::Inside)
        } else {
            (word.chars().count() >= SCATTERED && scattered(n, word)).then_some(Fit::Scattered)
        }
    }

    /// Smaller is better. Every word must be found, in the name or in the other words.
    fn score(&self, query: &str) -> Option<u32> {
        // The query taken as a whole first: "next tab" is the start of a name, not two words found somewhere.
        if let Some(fit) = self.fit(query).filter(|f| *f <= Fit::Word) {
            return Some(fit as u32);
        }
        let of = |word: &str| {
            let own = self.fit(word).map(|f| 4 * f as u32 + 4);
            let other = starts_a_word(&self.others, word).then_some(4 * Fit::Initials as u32 + 5);
            own.into_iter().chain(other).min()
        };
        let mut worst = 0;
        let mut sum = 0;
        for word in query.split_whitespace() {
            let s = of(word)?;
            worst = worst.max(s);
            sum += s;
        }
        // One doubtful word makes the whole doubtful, whatever the others say.
        Some(worst * 100 + sum)
    }
}

/// The letters of `word` are in `text` in this order, the first one at the start of a word, and close enough together.
fn scattered(text: &str, word: &str) -> bool {
    let letters: Vec<char> = word.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let starts = |i: usize| i == 0 || !text[i - 1].is_alphanumeric();
    let from = |start: usize| {
        let mut left = letters.iter().peekable();
        for (used, c) in text[start..].iter().enumerate() {
            if used > letters.len() * 4 {
                return false;
            }
            if left.peek() == Some(&c) {
                left.next();
            }
            if left.peek().is_none() {
                return true;
            }
        }
        false
    };
    (0..text.len()).any(|i| starts(i) && text[i] == letters[0] && from(i))
}

/// Places of the entries found by `query`, best first. Equal ones stay in the order given.
pub fn find<'a>(query: &str, entries: impl IntoIterator<Item = &'a Entry>) -> Vec<usize> {
    let query = plain(query);
    let query = query.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut found: Vec<(u32, usize)> = if query.is_empty() {
        Vec::new()
    } else {
        entries.into_iter().enumerate().filter_map(|(i, e)| Some((e.score(&query)?, i))).collect()
    };
    found.sort_unstable();
    found.into_iter().map(|f| f.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::command::ALL;

    fn commands() -> Vec<Entry> {
        ALL.iter().map(|c| Entry::new(c.title(), &format!("{} {}", c.words(), c.category.title()))).collect()
    }
    fn first(query: &str) -> &'static str {
        find(query, &commands()).first().map_or("", |&i| ALL[i].name)
    }

    #[test]
    fn mixed_queries_keep_logical_order_and_respect_the_limit() {
        let sample = r"ابحث في TabSpace عن C:\Apps\Tools ثم Ctrl+Alt+G";
        let mut query = String::new();
        let limit = sample.chars().count();
        for c in sample.chars() {
            query = append(&query, c, limit, Direction::Rtl).unwrap();
        }
        assert_eq!(query, sample);
        assert!(append(&query, 'س', limit, Direction::Rtl).is_none());
        assert!(append("é", 'a', 2, Direction::Ltr).is_none());
        assert!(append("ع", 'ب', 2, Direction::Rtl).is_some());
        assert!(append("", '\n', limit, Direction::Rtl).is_none());
        while let Some(shorter) = backspace(&query, Direction::Rtl) {
            assert!(sample.starts_with(&shorter));
            assert!(shorter.len() < query.len());
            query = shorter;
        }
        assert!(query.is_empty());
    }

    #[test]
    fn backspace_at_the_logical_end_of_a_query() {
        for (before, after) in [
            ("TabSpace بَّ", "TabSpace "),
            ("سَلَام", "سَلَا"),
            ("بحث 12", "بحث 1"),
            ("بحث A", "بحث "),
            ("لا", "ل"),
            ("ب", ""),
            ("َ", ""),
        ] {
            assert_eq!(backspace(before, Direction::Rtl).as_deref(), Some(after));
        }
        assert_eq!(backspace("", Direction::Rtl), None);
        for before in ["TabSpace", "čeština", "日本語", "हिन्दी", "ไทย", "بَّ", "🔎"] {
            let mut original = before.to_owned();
            original.pop();
            assert_eq!(backspace(before, Direction::Ltr), Some(original));
        }
    }

    #[test]
    fn a_few_letters_are_enough() {
        for (query, want) in [
            ("next tab", "tabs.next"),
            ("NEXT", "tabs.next"),
            ("nt", "tabs.next"),
            ("ns", "spaces.next"),
            ("mission", "mission-control.open"),
            ("mc", "mission-control.open"),
            ("shortcuts", "settings.shortcuts"),
            ("dissolve", "groups.dissolve"),
            ("ungroup", "tabs.detach"),
            ("group merge", "groups.merge"),
            ("dark", "appearance.theme"),
            ("quit", "application.quit"),
            ("vertical", "appearance.toggle-vertical-tabs"),
            ("mision", "mission-control.open"),
        ] {
            assert_eq!(first(query), want, "{query}");
        }
        assert!(find("", &commands()).is_empty() && find("zzz", &commands()).is_empty());
    }

    #[test]
    fn a_sure_match_goes_before_a_doubtful_one() {
        let all = ["scattered paper", "cap", "red cap", "decapod", "Capital", "came at past"];
        let all: Vec<Entry> = all.iter().map(|n| Entry::new(n, "")).collect();
        assert_eq!(find("cap", &all), [1, 4, 2, 5, 3], "whole, start, word, initials, inside");
        let all = [Entry::new("wide open road kept", ""), Entry::new("Other", "work"), Entry::new("Work", "")];
        assert_eq!(find("work", &all), [2, 0, 1], "another word that means the same comes after the names");
    }

    #[test]
    fn letters_too_far_apart_mean_nothing() {
        assert!(scattered("mission control", "msn") && scattered("the mission", "msn"));
        assert!(!scattered("mission control", "ison"), "it starts in the middle of a word");
        assert!(!scattered("a very long sentence about nothing at all, zebra", "avz"));
        assert!(find("nx", &[Entry::new("no index", "")]).is_empty(), "two letters are not enough");
    }

    #[test]
    fn accents_and_order_do_not_matter() {
        let all = [Entry::new("Éditeur de reçus", ""), Entry::new("Editor", "")];
        assert_eq!(find("RECUS editeur", &all), [0]);
        assert_eq!(find("  édit ", &all), [0, 1], "equal ones keep their order");
    }

    #[test]
    fn a_thousand_entries_are_searched_at_once() {
        let all: Vec<Entry> = (0..1000).map(|i| Entry::new(&format!("Window number {i} of a test"), "notes")).collect();
        let start = std::time::Instant::now();
        assert_eq!(find("number 999", &all).first(), Some(&999));
        // Without optimization, on a busy machine: a guard against a mistake, not a measurement.
        assert!(start.elapsed().as_millis() < 500);
    }
}
