//! Order in which the groups and the other windows were last used.
//!
//! It lives in memory only, and holds numbers: no title, no application, no time.

/// Most places remembered.
const MOST: usize = 64;

/// A group as a whole, or a window outside any group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place<W> {
    Group(u32),
    Window(W),
}

/// Last used first, each place once.
#[derive(Debug, Clone)]
pub struct History<W>(Vec<Place<W>>);

impl<W> Default for History<W> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<W: Copy + PartialEq> History<W> {
    pub fn used(&mut self, p: Place<W>) {
        self.0.retain(|o| *o != p);
        self.0.insert(0, p);
        self.0.truncate(MOST);
    }
    /// The group `from` is now a part of `to`, which was used when either of them was.
    pub fn merged(&mut self, from: u32, to: u32) {
        for p in self.0.iter_mut().filter(|p| **p == Place::Group(from)) {
            *p = Place::Group(to);
        }
        let mut seen = false;
        self.0.retain(|p| *p != Place::Group(to) || !std::mem::replace(&mut seen, true));
    }
    /// Forgets what is gone.
    pub fn keep(&mut self, here: impl Fn(&Place<W>) -> bool) {
        self.0.retain(here);
    }
    /// 0 for the last one used. What was never used comes after everything else.
    pub fn rank(&self, p: Place<W>) -> usize {
        self.0.iter().position(|o| *o == p).unwrap_or(usize::MAX)
    }
    /// Last used group that `fits`.
    pub fn last_group(&self, fits: impl Fn(u32) -> bool) -> Option<u32> {
        self.0.iter().find_map(|p| if let Place::Group(g) = p { Some(*g).filter(|&g| fits(g)) } else { None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Place::{Group, Window};

    #[test]
    fn the_last_one_used_comes_first_and_only_once() {
        let mut h = History::default();
        for p in [Group(1), Window('a'), Group(2), Window('a'), Group(1)] {
            h.used(p);
        }
        assert_eq!(h.0, [Group(1), Window('a'), Group(2)]);
        assert_eq!((h.rank(Window('a')), h.rank(Window('b'))), (1, usize::MAX));
        assert_eq!((h.last_group(|g| g != 1), h.last_group(|g| g > 5)), (Some(2), None));
    }

    #[test]
    fn a_merged_group_keeps_the_best_rank_of_both() {
        let mut h = History::default();
        for p in [Group(2), Window('a'), Group(1)] {
            h.used(p);
        }
        h.merged(1, 2);
        assert_eq!(h.0, [Group(2), Window('a')]);
        h.merged(7, 8);
        assert_eq!(h.0, [Group(2), Window('a')], "unknown groups change nothing");
    }

    #[test]
    fn it_never_grows_and_forgets_what_is_gone() {
        let mut h: History<char> = History::default();
        (0..1000).for_each(|g| h.used(Group(g)));
        assert_eq!((h.0.len(), h.rank(Group(999)), h.rank(Group(0))), (MOST, 0, usize::MAX));
        h.keep(|p| *p == Group(990));
        assert_eq!(h.0, [Group(990)]);
    }
}
