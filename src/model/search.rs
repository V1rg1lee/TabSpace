//! Finding something with a few letters: shared by the palette and by Mission Control.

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
        ALL.iter().map(|c| Entry::new(c.title(), &format!("{} {}", &c.words(), c.category.title()))).collect()
    }
    fn first(query: &str) -> &'static str {
        find(query, &commands()).first().map_or("", |&i| ALL[i].name)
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
