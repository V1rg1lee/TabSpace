//! Independent Spaces: several sets of windows for each screen, inside one desktop of Windows.
//!
//! The only authority on who belongs to which of these Spaces, and on which one each screen shows. Pure data: what it
//! decides is applied by `app/local.rs`. These Spaces are those of TabSpace. Windows knows nothing about them, and its own
//! virtual desktops, which change on every screen at once, are elsewhere (`spaces`).

use std::mem;

/// Number of a Space. Never given twice, never 0.
pub type SpaceId = u32;

/// Longest name of a Space.
const LONGEST: usize = 60;
/// More than this on one screen is a mistake, or a damaged file.
pub const MOST: usize = 24;

/// Screen as Windows describes it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// The same after a restart, a new resolution or another cable order.
    pub key: String,
    /// For the user.
    pub name: String,
    pub primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub id: SpaceId,
    /// Given by the user, empty if none.
    pub name: String,
    /// Screen that went away with this Space, and the place it had there.
    pub home: Option<(String, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Display {
    pub key: String,
    pub name: String,
    /// False once the screen is gone. It is remembered for its return, and has no Space meanwhile.
    pub present: bool,
    pub spaces: Vec<Space>,
    pub shown: SpaceId,
}

/// Why a Space stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Unknown,
    /// A screen always has one.
    Last,
    NotEmpty,
}

/// `M` is what a Space holds: a group, or a window outside any group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board<M> {
    displays: Vec<Display>,
    members: Vec<(M, SpaceId)>,
    /// What was in use last in each Space.
    used: Vec<(SpaceId, M)>,
    next: SpaceId,
    /// Switching one screen switches the others to the Space of the same place.
    pub linked: bool,
}

impl<M> Default for Board<M> {
    fn default() -> Self {
        Self { displays: Vec::new(), members: Vec::new(), used: Vec::new(), next: 1, linked: false }
    }
}

/// Name as it is kept: one line, without anything that would break the file.
fn tidy(name: &str) -> String {
    let one: String = name.chars().filter(|c| !c.is_control()).take(LONGEST).collect();
    one.trim().to_owned()
}

/// Model in the key of a screen, such as `SAM1047`.
fn model_of(key: &str) -> Option<&str> {
    key.split('#').nth(1).filter(|m| !m.is_empty())
}

impl<M: Copy + PartialEq> Board<M> {
    fn fresh(&mut self) -> Space {
        let id = self.next;
        self.next += 1;
        Space { id, name: String::new(), home: None }
    }

    /// Screens that are there.
    pub fn displays(&self) -> impl Iterator<Item = &Display> {
        self.displays.iter().filter(|d| d.present)
    }
    pub fn display(&self, key: &str) -> Option<&Display> {
        self.displays().find(|d| d.key == key)
    }
    pub fn display_of(&self, space: SpaceId) -> Option<&Display> {
        self.displays().find(|d| d.spaces.iter().any(|s| s.id == space))
    }
    pub fn space(&self, id: SpaceId) -> Option<&Space> {
        self.displays.iter().flat_map(|d| &d.spaces).find(|s| s.id == id)
    }
    fn space_mut(&mut self, id: SpaceId) -> Option<&mut Space> {
        self.displays.iter_mut().flat_map(|d| &mut d.spaces).find(|s| s.id == id)
    }
    /// Name for the user: its own, or its place on its screen.
    pub fn label(&self, id: SpaceId) -> String {
        let Some(s) = self.space(id) else { return String::new() };
        if !s.name.is_empty() {
            return s.name.clone();
        }
        let at = self.displays.iter().find_map(|d| d.spaces.iter().position(|s| s.id == id)).unwrap_or(0);
        tr!("spaces.numbered", number = at + 1)
    }

    pub fn is_shown(&self, space: SpaceId) -> bool {
        self.displays().any(|d| d.shown == space)
    }
    pub fn space_of(&self, m: M) -> Option<SpaceId> {
        self.members.iter().find(|x| x.0 == m).map(|x| x.1)
    }
    /// False only if it belongs to a Space that no screen shows.
    pub fn shows(&self, m: M) -> bool {
        self.space_of(m).is_none_or(|s| self.is_shown(s))
    }
    pub fn members(&self) -> &[(M, SpaceId)] {
        &self.members
    }
    pub fn members_of(&self, space: SpaceId) -> impl Iterator<Item = M> {
        self.members.iter().filter(move |x| x.1 == space).map(|x| x.0)
    }

    /// Follows the screens that Windows describes. True if one appeared or went away.
    ///
    /// The Spaces of a lost screen go to the end of the main one. They remember where they come from, and go back when
    /// asked ([`Board::send_home`]).
    pub fn sync(&mut self, seen: &[Seen]) -> bool {
        let Some(main) = seen.iter().find(|s| s.primary).or(seen.first()) else { return false };
        self.recognize(seen);
        let mut changed = false;
        for s in seen {
            if let Some(d) = self.displays.iter_mut().find(|d| d.key == s.key) {
                changed |= !mem::replace(&mut d.present, true);
                d.name.clone_from(&s.name);
                continue;
            }
            changed = true;
            let d = Display { key: s.key.clone(), name: s.name.clone(), present: true, spaces: Vec::new(), shown: 0 };
            self.displays.push(d);
        }
        let mut lost = Vec::new();
        for d in self.displays.iter_mut().filter(|d| d.present && seen.iter().all(|s| s.key != d.key)) {
            changed = true;
            d.present = false;
            for (i, mut s) in mem::take(&mut d.spaces).into_iter().enumerate() {
                // Lost twice in a row: its real home is the first one.
                s.home.get_or_insert_with(|| (d.key.clone(), i));
                lost.push(s);
            }
            d.shown = 0;
        }
        if let Some(d) = self.displays.iter_mut().find(|d| d.key == main.key) {
            d.spaces.append(&mut lost);
        }
        self.mend();
        changed
    }

    /// A screen plugged into another socket has another key. It is the same one if no other screen of its model came or
    /// went: with two of them, nothing says which is which, and each new key is a new screen.
    fn recognize(&mut self, seen: &[Seen]) {
        let new: Vec<&Seen> = seen.iter().filter(|s| self.displays.iter().all(|d| d.key != s.key)).collect();
        for s in &new {
            let Some(model) = model_of(&s.key) else { continue };
            let gone = |d: &Display| model_of(&d.key) == Some(model) && seen.iter().all(|s| s.key != d.key);
            let old: Vec<String> = self.displays.iter().filter(|d| gone(d)).map(|d| d.key.clone()).collect();
            let [old] = &old[..] else { continue };
            if new.iter().filter(|o| model_of(&o.key) == Some(model)).count() > 1 {
                continue;
            }
            for d in &mut self.displays {
                if d.key == *old {
                    d.key.clone_from(&s.key);
                }
                for h in d.spaces.iter_mut().filter_map(|s| s.home.as_mut()).filter(|h| h.0 == *old) {
                    h.0.clone_from(&s.key);
                }
            }
        }
    }

    /// Spaces that wait for this screen on another one.
    pub fn exiles(&self, key: &str) -> Vec<SpaceId> {
        let of = |s: &&Space| s.home.as_ref().is_some_and(|h| h.0 == key);
        self.displays().filter(|d| d.key != key).flat_map(|d| &d.spaces).filter(of).map(|s| s.id).collect()
    }

    /// Takes its Spaces back to a screen that returned. Gives those that moved.
    pub fn send_home(&mut self, key: &str) -> Vec<SpaceId> {
        let moved = self.exiles(key);
        if moved.is_empty() || self.display(key).is_none() {
            return Vec::new();
        }
        let mut back = Vec::new();
        for d in self.displays.iter_mut().filter(|d| d.key != key) {
            let (go, stay) = mem::take(&mut d.spaces).into_iter().partition(|s| moved.contains(&s.id));
            d.spaces = stay;
            back.extend::<Vec<Space>>(go);
        }
        back.sort_by_key(|s| s.home.as_ref().map_or(usize::MAX, |h| h.1));
        // The one made for its return, if nothing was done with it.
        let idle: Vec<SpaceId> = self
            .display(key)
            .iter()
            .flat_map(|d| &d.spaces)
            .filter(|s| s.name.is_empty() && self.members_of(s.id).next().is_none())
            .map(|s| s.id)
            .collect();
        if let Some(d) = self.displays.iter_mut().find(|d| d.key == key) {
            d.spaces.retain(|s| !idle.contains(&s.id));
            for mut s in back {
                let at = s.home.take().map_or(usize::MAX, |h| h.1).min(d.spaces.len());
                d.spaces.insert(at, s);
            }
        }
        self.mend();
        moved
    }

    /// Every screen has a Space, and shows one of its own.
    fn mend(&mut self) {
        for i in 0..self.displays.len() {
            if self.displays[i].present && self.displays[i].spaces.is_empty() {
                let s = self.fresh();
                self.displays[i].spaces.push(s);
            }
            let d = &mut self.displays[i];
            if d.present && d.spaces.iter().all(|s| s.id != d.shown) {
                d.shown = d.spaces[0].id;
            }
        }
    }

    /// Makes its screen show this Space, and the others with it if they are linked. Gives what each screen leaves.
    pub fn show(&mut self, space: SpaceId) -> Vec<SpaceId> {
        let Some(i) = self.displays.iter().position(|d| d.present && d.spaces.iter().any(|s| s.id == space)) else {
            return Vec::new();
        };
        let place = self.displays[i].spaces.iter().position(|s| s.id == space).unwrap_or(0);
        let mut left = Vec::new();
        for (j, d) in self.displays.iter_mut().enumerate().filter(|(_, d)| d.present) {
            let to = if j == i { Some(space) } else { d.spaces.get(place).map(|s| s.id).filter(|_| self.linked) };
            if let Some(to) = to.filter(|&to| to != d.shown) {
                left.push(mem::replace(&mut d.shown, to));
            }
        }
        left
    }

    /// Space beside the one that a screen shows. Goes round if `ends` says so.
    pub fn beside(&self, key: &str, forward: bool, ends: bool) -> Option<SpaceId> {
        let d = self.display(key)?;
        let (n, i) = (d.spaces.len(), d.spaces.iter().position(|s| s.id == d.shown)?);
        let to = match (forward, ends) {
            (true, true) => (i + 1) % n,
            (false, true) => (i + n - 1) % n,
            (true, false) => (i + 1).min(n - 1),
            (false, false) => i.saturating_sub(1),
        };
        (to != i).then(|| d.spaces[to].id)
    }

    /// New Space at the end of a screen. It is not shown.
    pub fn create(&mut self, key: &str, name: &str) -> Option<SpaceId> {
        self.display(key).filter(|d| d.spaces.len() < MOST)?;
        let s = Space { name: tidy(name), ..self.fresh() };
        let id = s.id;
        self.displays.iter_mut().find(|d| d.key == key)?.spaces.push(s);
        Some(id)
    }
    /// New Space just after the one that the screen shows.
    pub fn create_beside(&mut self, key: &str, name: &str) -> Option<SpaceId> {
        let id = self.create(key, name)?;
        let d = self.displays.iter_mut().find(|d| d.key == key)?;
        let at = d.spaces.iter().position(|s| s.id == d.shown)? + 1;
        let new = d.spaces.pop()?;
        d.spaces.insert(at, new);
        Some(id)
    }
    /// Same as [`Board::show`] for one screen, even if they are linked.
    pub fn show_alone(&mut self, space: SpaceId) {
        let linked = mem::replace(&mut self.linked, false);
        self.show(space);
        self.linked = linked;
    }
    pub fn rename(&mut self, id: SpaceId, name: &str) -> bool {
        self.space_mut(id).map(|s| s.name = tidy(name)).is_some()
    }
    /// Moves a Space by one place on its screen.
    pub fn shift(&mut self, id: SpaceId, forward: bool) -> bool {
        let Some(d) = self.displays.iter_mut().find(|d| d.spaces.iter().any(|s| s.id == id)) else { return false };
        let i = d.spaces.iter().position(|s| s.id == id).unwrap_or(0);
        let to = if forward { i + 1 } else { i.wrapping_sub(1) };
        let ok = to < d.spaces.len();
        if ok {
            d.spaces.swap(i, to);
        }
        ok
    }
    /// Removes an empty Space. A screen that showed it shows its neighbour.
    pub fn remove(&mut self, id: SpaceId) -> Result<(), Kept> {
        let empty = self.members_of(id).next().is_none();
        let Some(d) = self.displays.iter_mut().find(|d| d.spaces.iter().any(|s| s.id == id)) else {
            return Err(Kept::Unknown);
        };
        if d.spaces.len() < 2 {
            return Err(Kept::Last);
        }
        if !empty {
            return Err(Kept::NotEmpty);
        }
        let i = d.spaces.iter().position(|s| s.id == id).unwrap_or(0);
        d.spaces.remove(i);
        if d.shown == id {
            d.shown = d.spaces[i.saturating_sub(1)].id;
        }
        self.used.retain(|u| u.0 != id);
        Ok(())
    }

    /// Puts something in a Space, out of the one where it was.
    pub fn assign(&mut self, m: M, space: SpaceId) -> bool {
        if self.space(space).is_none() || self.space_of(m) == Some(space) {
            return false;
        }
        self.forget(m);
        self.members.push((m, space));
        true
    }
    /// It belongs to no Space any more: it is always visible.
    pub fn forget(&mut self, m: M) {
        self.members.retain(|x| x.0 != m);
        self.used.retain(|x| x.1 != m);
    }
    pub fn use_now(&mut self, m: M) {
        if let Some(s) = self.space_of(m) {
            self.used.retain(|u| u.0 != s);
            self.used.push((s, m));
        }
    }
    pub fn last_used(&self, space: SpaceId) -> Option<M> {
        self.used.iter().find(|u| u.0 == space).map(|u| u.1)
    }

    /// The screens and their Spaces, without their members, which only the caller knows how to write.
    pub fn to_text(&self) -> String {
        let mut out = format!("tabspace-spaces 1\nlinked {}\n", self.linked);
        for d in &self.displays {
            out += &format!("screen\t{}\t{}\t{}\n", d.key, d.shown, tidy(&d.name));
            for s in &d.spaces {
                let (home, at) = s.home.as_ref().map_or(("-", 0), |h| (h.0.as_str(), h.1));
                out += &format!("space\t{}\t{home}\t{at}\t{}\n", s.id, s.name);
            }
        }
        out
    }
    /// Reads it back. No screen is there until [`Board::sync`]. A damaged line is left out.
    pub fn parse(text: &str) -> Self {
        let mut b = Self::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                ["linked true"] => b.linked = true,
                ["screen", key, shown, name] if !key.is_empty() && b.displays.iter().all(|d| d.key != *key) => {
                    let shown = shown.parse().unwrap_or(0);
                    let (key, name) = ((*key).to_owned(), tidy(name));
                    b.displays.push(Display { key, name, present: true, spaces: Vec::new(), shown });
                }
                ["space", id, home, at, name] => {
                    let Some(id) = id.parse().ok().filter(|&id| id != 0 && b.space(id).is_none()) else { continue };
                    let home = (*home != "-").then(|| ((*home).to_owned(), at.parse().unwrap_or(0)));
                    if let Some(d) = b.displays.last_mut().filter(|d| d.spaces.len() < MOST) {
                        d.spaces.push(Space { id, name: tidy(name), home });
                        b.next = b.next.max(id.saturating_add(1));
                    }
                }
                _ => {}
            }
        }
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(keys: &[&str]) -> Vec<Seen> {
        let one = |(i, k): (usize, &&str)| Seen { key: (*k).into(), name: format!("Screen {k}"), primary: i == 0 };
        keys.iter().enumerate().map(one).collect()
    }
    /// Screens A and B, two Spaces each: 1 and 3 on A, 2 and 4 on B.
    fn board() -> Board<char> {
        let mut b = Board::default();
        assert!(b.sync(&seen(&["A", "B"])));
        assert_eq!((b.create("A", ""), b.create("B", "")), (Some(3), Some(4)));
        b
    }
    fn shown(b: &Board<char>) -> Vec<SpaceId> {
        b.displays().map(|d| d.shown).collect()
    }

    #[test]
    fn a_space_made_beside_is_shown_alone_even_if_the_screens_are_linked() {
        let mut b = board();
        b.linked = true;
        let new = b.create_beside("A", "Film").expect("room");
        assert_eq!(b.display("A").map(|d| d.spaces.iter().map(|s| s.id).collect::<Vec<_>>()), Some(vec![1, new, 3]));
        b.show_alone(new);
        assert_eq!(shown(&b), [new, 2]);
        assert!(b.linked);
    }

    #[test]
    fn a_screen_plugged_elsewhere_is_recognized_only_without_any_doubt() {
        let mut b: Board<char> = Board::default();
        b.sync(&seen(&["x#AAA#1", "x#BBB#1"]));
        b.create("x#BBB#1", "Mail");
        b.assign('m', 3);
        assert!(!b.sync(&seen(&["x#AAA#1", "x#BBB#7"])), "the same screens");
        assert_eq!(b.display_of(3).map(|d| d.key.as_str()), Some("x#BBB#7"));
        // Two new ones of this model: nobody knows which one it is.
        assert!(b.sync(&seen(&["x#AAA#1", "x#BBB#8", "x#BBB#9"])));
        assert_eq!(b.display_of(3).map(|d| d.key.as_str()), Some("x#AAA#1"));
        assert_eq!(b.space_of('m'), Some(3), "nothing is lost");
    }

    #[test]
    fn a_screen_changes_alone() {
        let mut b = board();
        b.assign('x', 1);
        b.assign('y', 2);
        assert_eq!(b.show(3), [1]);
        assert_eq!(shown(&b), [3, 2]);
        assert!(!b.shows('x') && b.shows('y') && b.shows('z'));
        assert_eq!(b.show(3), []);
        assert_eq!(b.show(99), []);
    }

    #[test]
    fn linked_screens_change_together() {
        let mut b = board();
        b.linked = true;
        assert_eq!(b.show(4), [1, 2]);
        assert_eq!(shown(&b), [3, 4]);
        let five = b.create("A", "").unwrap();
        // The other screen has no third Space: it stays.
        assert_eq!(b.show(five), [3]);
        assert_eq!(shown(&b), [five, 4]);
    }

    #[test]
    fn the_neighbour_goes_round_only_if_asked() {
        let mut b = board();
        assert_eq!(b.beside("A", true, false), Some(3));
        assert_eq!(b.beside("A", false, false), None);
        assert_eq!(b.beside("A", false, true), Some(3));
        b.show(3);
        assert_eq!((b.beside("A", true, false), b.beside("A", true, true)), (None, Some(1)));
        assert_eq!(b.beside("nowhere", true, true), None);
    }

    #[test]
    fn a_member_is_in_one_space() {
        let mut b = board();
        assert!(b.assign('x', 1) && b.assign('x', 4) && !b.assign('x', 4) && !b.assign('x', 99));
        assert_eq!(b.members(), [('x', 4)]);
        b.use_now('x');
        assert_eq!(b.last_used(4), Some('x'));
        b.assign('x', 1);
        assert_eq!((b.last_used(4), b.last_used(1)), (None, None));
        b.forget('x');
        assert!(b.shows('x') && b.members().is_empty());
    }

    #[test]
    fn only_an_empty_space_that_is_not_the_last_goes() {
        let mut b = board();
        b.assign('x', 3);
        assert_eq!(b.remove(3), Err(Kept::NotEmpty));
        b.show(3);
        b.assign('x', 1);
        assert_eq!(b.remove(3), Ok(()));
        assert_eq!(shown(&b), [1, 2]);
        assert_eq!((b.remove(1), b.remove(77)), (Err(Kept::Last), Err(Kept::Unknown)));
        // Its number is not given again.
        assert_eq!(b.create("A", ""), Some(5));
    }

    #[test]
    fn a_lost_screen_leaves_everything_reachable_and_takes_it_back() {
        let mut b = board();
        b.rename(4, "Music");
        b.assign('x', 2);
        b.assign('y', 4);
        b.show(4);
        assert!(b.sync(&seen(&["A"])));
        let ids: Vec<SpaceId> = b.display("A").unwrap().spaces.iter().map(|s| s.id).collect();
        assert_eq!(ids, [1, 3, 2, 4]);
        assert!(b.display("B").is_none() && b.display_of(4).is_some_and(|d| d.key == "A"));
        assert_eq!(shown(&b), [1]);
        assert_eq!(b.members(), [('x', 2), ('y', 4)]);
        // Back: it has something to show at once, and its own Spaces only when asked.
        assert!(b.sync(&seen(&["A", "B"])));
        assert_eq!(b.exiles("B"), [2, 4]);
        assert_eq!(b.display("B").unwrap().spaces.len(), 1);
        assert_eq!(b.send_home("B"), [2, 4]);
        let d = b.display("B").unwrap();
        assert_eq!(d.spaces.iter().map(|s| (s.id, s.name.as_str())).collect::<Vec<_>>(), [(2, ""), (4, "Music")]);
        assert!(d.spaces.iter().all(|s| s.home.is_none()) && d.shown == 2);
        assert_eq!(b.send_home("B"), []);
    }

    #[test]
    fn the_same_screens_change_nothing() {
        let mut b = board();
        let before = b.clone();
        assert!(!b.sync(&seen(&["A", "B"])) && !b.sync(&[]));
        assert_eq!(b, before);
    }

    #[test]
    fn a_place_is_exchanged_with_the_next() {
        let mut b = board();
        assert!(b.shift(1, true) && !b.shift(1, true) && b.shift(1, false) && !b.shift(1, false) && !b.shift(9, true));
        assert_eq!((b.label(1), b.label(3)), ("Space 1".into(), "Space 2".into()));
    }

    #[test]
    fn it_is_read_back() {
        let mut b = board();
        b.linked = true;
        b.rename(3, " Work\tand\nplay ");
        assert_eq!(b.label(3), "Workandplay");
        b.show(3);
        b.sync(&seen(&["A"]));
        let mut c: Board<char> = Board::parse(&b.to_text());
        c.sync(&seen(&["A"]));
        b.sync(&seen(&["A"]));
        assert_eq!(c.to_text(), b.to_text());
        assert_eq!(c.create("A", ""), Some(5));
        let bad =
            "space\t1\t-\t0\tlost\nscreen\tA\tx\tn\nspace\t0\t-\t0\t\nspace\t7\t-\t0\tok\nspace\t7\t-\t0\ttwice\nzzz";
        let d: Board<char> = Board::parse(bad);
        assert_eq!(d.displays[0].spaces.len(), 1);
        assert_eq!(d.next, 8);
    }
}
