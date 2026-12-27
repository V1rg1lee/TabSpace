//! Commands that the palette shows first: those the user pinned, the last ones, and the most used.
//!
//! Only names of commands and how many times they ran. What they were given is never kept: it could say something about the
//! user.

use super::command::{self, Id};

/// Commands kept, apart from the pinned ones.
const KEPT: usize = 12;
/// The last ones come first; the others by how much they are used.
const LAST: usize = 4;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recent {
    pinned: Vec<Id>,
    /// The last one first.
    used: Vec<(Id, u32)>,
}

impl Recent {
    /// Reads the file. A line that means nothing is skipped: another version may have written it.
    pub fn parse(text: &str) -> Self {
        let mut r = Self::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let (what, name) = (words.next(), words.next().and_then(command::find).map(|c| c.id));
            let Some(id) = name else { continue };
            match what {
                Some("pin") if !r.is_pinned(id) => r.pinned.push(id),
                Some("used") if r.used.len() < KEPT && !r.used.iter().any(|u| u.0 == id) => {
                    r.used.push((id, words.next().and_then(|n| n.parse().ok()).unwrap_or(1)));
                }
                _ => {}
            }
        }
        r
    }

    pub fn to_text(&self) -> String {
        let pins = self.pinned.iter().map(|id| format!("pin {id}\n"));
        pins.chain(self.used.iter().map(|(id, n)| format!("used {id} {n}\n"))).collect()
    }

    /// A command just ran.
    pub fn ran(&mut self, id: Id) {
        let at = self.used.iter().position(|u| u.0 == id);
        let before = at.map_or(0, |i| self.used.remove(i).1);
        self.used.insert(0, (id, before.saturating_add(1)));
        self.used.truncate(KEPT);
    }

    pub fn is_pinned(&self, id: Id) -> bool {
        self.pinned.contains(&id)
    }
    pub fn pin(&mut self, id: Id, on: bool) {
        self.pinned.retain(|p| *p != id);
        if on {
            self.pinned.push(id);
        }
    }
    /// Forgets what was used. What the user pinned stays.
    pub fn forget(&mut self) {
        self.used.clear();
    }

    /// The commands to show first.
    pub fn first(&self) -> Vec<Id> {
        let (last, rest) = self.used.split_at(self.used.len().min(LAST));
        let mut rest = rest.to_vec();
        rest.sort_by_key(|u| std::cmp::Reverse(u.1));
        let used = last.iter().chain(&rest).map(|u| u.0).filter(|id| !self.is_pinned(*id));
        self.pinned.iter().copied().chain(used).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_ones_come_first_then_the_most_used() {
        let mut r = Recent::default();
        for id in [Id::Rules, Id::NewGroup, Id::NewGroup, Id::NewGroup, Id::Workspaces] {
            r.ran(id);
        }
        for id in [Id::NextTab, Id::PinTab, Id::Dissolve, Id::Reform] {
            r.ran(id);
        }
        let last = [Id::Reform, Id::Dissolve, Id::PinTab, Id::NextTab];
        assert_eq!(r.first(), [&last[..], &[Id::NewGroup, Id::Workspaces, Id::Rules]].concat());
        r.pin(Id::Rules, true);
        assert_eq!((r.first()[0], r.first().len()), (Id::Rules, 7), "pinned, and only once");
        r.forget();
        assert_eq!(r.first(), [Id::Rules]);
        r.pin(Id::Rules, false);
        assert!(r.first().is_empty() && r.to_text().is_empty());
    }

    #[test]
    fn it_is_bounded_and_read_back() {
        let mut r = Recent::default();
        r.pin(Id::Palette, true);
        for c in command::ALL {
            r.ran(c.id);
        }
        assert_eq!(r.first().len(), KEPT + 1);
        assert_eq!(Recent::parse(&r.to_text()), r);
    }

    #[test]
    fn a_damaged_file_loses_only_its_bad_lines() {
        let r =
            Recent::parse("used tabs.next x\nused\nused tabs.fly 3\npin tabs.next\npin tabs.next\nwhat tabs.pin 1\n");
        assert_eq!(r.to_text(), "pin tabs.next\nused tabs.next 1\n");
    }

    #[test]
    fn nothing_but_names_and_numbers_is_written() {
        let mut r = Recent::default();
        r.ran(Id::SwitchSpace);
        r.pin(Id::ActivateGroup, true);
        assert!(r.to_text().lines().all(|l| l.split(' ').count() <= 3));
        assert_eq!(r.to_text(), "pin groups.activate\nused spaces.switch 1\n");
    }
}
