//! Mission Control without any call to Windows: where everything goes, and what a search finds.

use crate::model::geom::{Rect, scale};

/// Smallest and largest card, in logical pixels.
const CARD_MIN: (i32, i32) = (232, 188);
const CARD_MAX: (i32, i32) = (760, 560);
const GAP: i32 = 16;
/// Part of a card that is not its picture: title above, tabs below.
const AROUND: (i32, i32) = (20, 84);

/// Cards in rows. All of them if they fit, otherwise whole rows, never a part of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    area: Rect,
    card: (i32, i32),
    gap: i32,
    count: usize,
    pub cols: usize,
    /// Rows on screen at once.
    pub shown: usize,
}

impl Grid {
    /// The arrangement whose pictures are the largest.
    pub fn new(area: Rect, count: usize, dpi: u32) -> Self {
        let s = |v| scale(v, dpi);
        let gap = s(GAP);
        let share = |room: i32, n: usize| (room - gap * (n as i32 - 1)) / n as i32;
        let most = (((area.w() + gap) / (s(CARD_MIN.0) + gap)).max(1) as usize).min(count.max(1));
        let room = ((area.h() + gap) / (s(CARD_MIN.1) + gap)).max(1) as usize;
        let of = |cols: usize| {
            let rows = count.max(1).div_ceil(cols);
            let shown = rows.min(room);
            let card = (share(area.w(), cols).min(s(CARD_MAX.0)), share(area.h(), shown).min(s(CARD_MAX.1)));
            (Self { area, card, gap, count, cols, shown }, rows <= room)
        };
        // Pictures are about as wide as a screen: 16 for 10.
        let picture = |g: &Self| (g.card.0 - s(AROUND.0)).min((g.card.1 - s(AROUND.1)) * 8 / 5);
        let best = (1..=most).map(of).max_by_key(|(g, all)| (*all, if *all { picture(g) } else { g.cols as i32 }));
        best.map_or_else(|| of(1).0, |b| b.0)
    }
    pub fn rows(&self) -> usize {
        self.count.div_ceil(self.cols)
    }
    /// Place of card `i` when row `first` is at the top, if it is on screen.
    pub fn place(&self, i: usize, first: usize) -> Option<Rect> {
        let row = (i / self.cols).checked_sub(first).filter(|&r| r < self.shown && i < self.count)?;
        let used = self.count.min(self.cols) as i32;
        let left = self.area.l + (self.area.w() - used * self.card.0 - (used - 1) * self.gap) / 2;
        let l = left + (i % self.cols) as i32 * (self.card.0 + self.gap);
        let t = self.area.t + row as i32 * (self.card.1 + self.gap);
        Some(Rect::new(l, t, l + self.card.0, t + self.card.1))
    }
}

/// Places of `count` tiles in a row, in the middle of `area`: width and first one shown, so that `at` is among them.
pub fn strip(area: Rect, count: usize, at: usize, (min, max): (i32, i32), gap: i32) -> Vec<Option<Rect>> {
    let n = count.max(1) as i32;
    let w = ((area.w() - gap * (n - 1)) / n).clamp(min.min(area.w()), max);
    let shown = (((area.w() + gap) / (w + gap)).max(1) as usize).min(count.max(1));
    let first = (at + 1).saturating_sub(shown).min(count.saturating_sub(shown));
    let left = area.l + (area.w() - shown as i32 * w - (shown as i32 - 1) * gap) / 2;
    let place = |i: usize| {
        let k = i.checked_sub(first).filter(|&k| k < shown)? as i32;
        let l = left + k * (w + gap);
        Some(Rect::new(l, area.t, l + w, area.b))
    };
    (0..count).map(place).collect()
}

/// Largest rectangle of the proportions `size` in the middle of `into`, never larger than `size` itself.
pub fn fit((w, h): (i32, i32), into: Rect) -> Rect {
    let (w, h) = (f64::from(w.max(1)), f64::from(h.max(1)));
    let ratio = (f64::from(into.w()) / w).min(f64::from(into.h()) / h).min(1.0);
    let (w, h) = ((w * ratio) as i32, (h * ratio) as i32);
    let (l, t) = (into.l + (into.w() - w) / 2, into.t + (into.h() - h) / 2);
    Rect::new(l, t, l + w, t + h)
}

/// Place of a window at `r` on `screen`, in a small picture of that screen. `None` if nothing of it would show.
pub fn miniature(r: Rect, screen: Rect, into: Rect) -> Option<Rect> {
    let x = |v: i32| into.l + (i64::from(v - screen.l) * i64::from(into.w()) / i64::from(screen.w().max(1))) as i32;
    let y = |v: i32| into.t + (i64::from(v - screen.t) * i64::from(into.h()) / i64::from(screen.h().max(1))) as i32;
    let cut = Rect::new(x(r.l).max(into.l), y(r.t).max(into.t), x(r.r).min(into.r), y(r.b).min(into.b));
    (cut.w() > 2 && cut.h() > 2).then_some(cut)
}

/// What a search looks at. The fields that mean nothing for a kind of entry are empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    pub app: String,
    pub title: String,
    pub group: String,
    pub space: String,
}

/// Lower case, without the accents of the Latin alphabet: "Éditeur" is found by "editeur".
fn plain(text: &str) -> String {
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

/// How well `word` is found: 0 is the best. The start of a word is worth more than its middle.
fn rank(e: &Entry, word: &str) -> Option<usize> {
    let starts = |t: &str| t.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(word)) || t.starts_with(word);
    [&e.app, &e.title, &e.group, &e.space]
        .into_iter()
        .enumerate()
        .filter(|(_, t)| t.contains(word))
        .map(|(i, t)| 2 * i + usize::from(!starts(t)))
        .min()
}

/// Entries that contain every word of `query`, best first. Equal ones stay in the order given.
pub fn search(query: &str, entries: &[Entry]) -> Vec<usize> {
    let query = plain(query);
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(usize, usize)> = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let e = Entry { app: plain(&e.app), title: plain(&e.title), group: plain(&e.group), space: plain(&e.space) };
        if let Some(score) = words.iter().map(|w| rank(&e, w)).sum::<Option<usize>>() {
            found.push((score, i));
        }
    }
    found.sort_unstable();
    found.into_iter().map(|f| f.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::new(40, 300, 1880, 1030);

    #[test]
    fn cards_stay_inside_and_never_overlap() {
        for area in [AREA, Rect::new(0, 0, 1200, 400), Rect::new(0, 0, 3360, 900), Rect::new(0, 0, 200, 150)] {
            for count in 1..60 {
                let g = Grid::new(area, count, 96);
                assert!(g.shown <= g.rows() && g.cols >= 1, "{count} in {area:?}: {g:?}");
                let first = g.rows() - g.shown;
                let all: Vec<Rect> = (0..count).filter_map(|i| g.place(i, first)).collect();
                assert!(all.len() > count.saturating_sub(1) % g.cols, "the last row is not reachable: {g:?}");
                for (i, r) in all.iter().enumerate() {
                    assert!(area.covers(*r), "{count} in {area:?}: {r:?} outside");
                    let apart = |o: &Rect| o.r <= r.l || o.l >= r.r || o.b <= r.t || o.t >= r.b;
                    assert!(all[..i].iter().all(apart), "{count} in {area:?}: {r:?} covers another card");
                }
            }
        }
    }

    #[test]
    fn a_few_cards_are_large_and_many_are_still_readable() {
        let width = |n| Grid::new(AREA, n, 96).place(0, 0).map_or(0, Rect::w);
        assert_eq!(width(1), CARD_MAX.0);
        assert!(width(4) > width(12) && width(50) >= CARD_MIN.0);
        assert_eq!(Grid::new(AREA, 8, 96).rows(), Grid::new(AREA, 8, 96).shown, "eight cards need no scrolling");
    }

    #[test]
    fn the_strip_always_shows_the_selected_space() {
        let area = Rect::new(0, 0, 1000, 100);
        for count in 1..30 {
            for at in 0..count {
                let all = strip(area, count, at, (128, 208), 12);
                let r = all[at].unwrap_or_else(|| panic!("{at} of {count} is hidden"));
                assert!(r.l >= 0 && r.r <= 1000 && r.w() >= 128, "{at} of {count}: {r:?}");
            }
        }
        assert!(strip(area, 3, 0, (128, 208), 12).iter().all(Option::is_some));
    }

    #[test]
    fn pictures_keep_their_proportions() {
        assert_eq!(fit((800, 400), Rect::new(0, 0, 200, 200)), Rect::new(0, 50, 200, 150));
        assert_eq!(fit((100, 50), Rect::new(0, 0, 400, 400)), Rect::new(150, 175, 250, 225), "never enlarged");
        let (screen, tile) = (Rect::new(1920, 0, 3840, 1080), Rect::new(10, 10, 202, 118));
        assert_eq!(miniature(Rect::new(1920, 0, 2880, 1080), screen, tile), Some(Rect::new(10, 10, 106, 118)));
        assert_eq!(miniature(Rect::new(-32000, -32000, -31840, -31970), screen, tile), None);
    }

    fn entry(app: &str, title: &str, group: &str, space: &str) -> Entry {
        Entry { app: app.into(), title: title.into(), group: group.into(), space: space.into() }
    }

    #[test]
    fn a_search_finds_apps_titles_groups_and_spaces_in_that_order() {
        let all = [
            entry("notes", "Shopping", "", "Fire"),
            entry("code", "campfire.rs", "Work", "Development"),
            entry("firefox", "Documentation", "Work", "Development"),
            entry("code", "Fire alarm", "", "Home"),
            entry("mail", "Inbox", "Fire brigade", "Home"),
        ];
        assert_eq!(search("FIRE", &all), [2, 3, 1, 4, 0]);
        assert_eq!(search("dev fire", &all), [2, 1], "every word must be found");
        assert!(search("  ", &all).is_empty() && search("firefoxes", &all).is_empty());
    }

    #[test]
    fn accents_and_case_do_not_matter() {
        let all = [entry("Éditeur", "Reçu à payer", "", "")];
        assert_eq!((search("editeur recu", &all), search("REÇU", &all)), (vec![0], vec![0]));
    }
}
