//! Model of a group of tabs: order and active tab, without any call to Windows.

/// Direction of travel through the tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Next,
    Previous,
}

/// What comes after the last tab, and before the first one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ends {
    #[default]
    Wrap,
    Stop,
}

/// Non-empty sequence of tabs, exactly one of which is active.
///
/// The pinned tabs are the first `pinned` ones: a pinned tab after an ordinary one cannot exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tabs<T> {
    items: Vec<T>,
    active: usize,
    pinned: usize,
    /// Every tab, the one used last first. The active one is at its head, except during a walk.
    recent: Vec<T>,
    /// Place in `recent` while the user goes back through it: the order must not change under their feet.
    walk: Option<usize>,
}

impl<T: Copy + PartialEq> Tabs<T> {
    /// Creates a group; `None` if the list is empty. Duplicates are removed.
    pub fn new(items: &[T]) -> Option<Self> {
        let mut unique: Vec<T> = Vec::with_capacity(items.len());
        for &it in items {
            if !unique.contains(&it) {
                unique.push(it);
            }
        }
        (!unique.is_empty()).then(|| Self { recent: unique.clone(), items: unique, active: 0, pinned: 0, walk: None })
    }
    pub fn items(&self) -> &[T] {
        &self.items
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn active(&self) -> T {
        self.items[self.active]
    }
    pub fn active_index(&self) -> usize {
        self.active
    }
    pub fn position(&self, item: T) -> Option<usize> {
        self.items.iter().position(|&i| i == item)
    }
    /// Makes `item` active; true if the active tab changed.
    pub fn activate(&mut self, item: T) -> bool {
        match self.position(item) {
            Some(i) if i != self.active => {
                self.active = i;
                self.used();
                true
            }
            _ => false,
        }
    }
    /// Neighbouring tab. After the last one comes the first if `ends` says so, else nothing changes.
    pub fn neighbour(&self, step: Step, ends: Ends) -> T {
        let (n, last) = (self.items.len(), self.items.len() - 1);
        let i = match (step, ends) {
            (Step::Next, Ends::Stop) => (self.active + 1).min(last),
            (Step::Previous, Ends::Stop) => self.active.saturating_sub(1),
            (Step::Next, Ends::Wrap) => (self.active + 1) % n,
            (Step::Previous, Ends::Wrap) => (self.active + last) % n,
        };
        self.items[i]
    }
    /// Tab that becomes active if the active one disappears: right neighbour, else left.
    pub fn heir(&self) -> Option<T> {
        self.items.get(self.active + 1).or_else(|| self.items.get(self.active.checked_sub(1)?)).copied()
    }

    // --- Order of use ------------------------------------------------------------------------

    /// Tabs from the one used last to the one used first.
    pub fn recent(&self) -> &[T] {
        &self.recent
    }
    /// The active tab goes to the head of the order of use, unless the user is walking through it.
    fn used(&mut self) {
        if self.walk.is_none() {
            let now = self.active();
            self.recent.retain(|&o| o != now);
            self.recent.insert(0, now);
        }
    }
    /// One step back in the order of use, which stays as it is until [`Self::end_walk`]. After the oldest comes the
    /// newest.
    pub fn walk(&mut self) -> T {
        let i = (self.walk.unwrap_or(0) + 1) % self.recent.len();
        self.walk = Some(i);
        self.recent[i]
    }
    pub fn end_walk(&mut self) {
        if self.walk.take().is_some() {
            self.used();
        }
    }

    // --- Pinned tabs -------------------------------------------------------------------------

    /// Number of pinned tabs: they are the first ones.
    pub fn pinned(&self) -> usize {
        self.pinned
    }
    pub fn is_pinned(&self, item: T) -> bool {
        self.position(item).is_some_and(|i| i < self.pinned)
    }
    /// Pins `item` after the other pinned tabs, or lets it go in front of the ordinary ones.
    pub fn pin(&mut self, item: T, on: bool) -> bool {
        if self.position(item).is_none() || self.is_pinned(item) == on {
            return false;
        }
        let to = if on { self.pinned } else { self.pinned - 1 };
        self.rearrange(|items| {
            items.retain(|&i| i != item);
            items.insert(to, item);
        });
        self.pinned = if on { self.pinned + 1 } else { self.pinned - 1 };
        true
    }

    // --- Changes -----------------------------------------------------------------------------

    /// Changes the order, and only it: the active tab stays the same.
    fn rearrange(&mut self, change: impl FnOnce(&mut Vec<T>)) {
        let active = self.active();
        change(&mut self.items);
        self.active = self.position(active).unwrap_or(0);
    }
    /// Adds `item` at the end if it is missing.
    pub fn push(&mut self, item: T) {
        self.insert(item, usize::MAX);
    }
    /// Adds `item`, not pinned, at index `at` or at the nearest possible one, without changing the active tab.
    pub fn insert(&mut self, item: T, at: usize) {
        if self.position(item).is_none() {
            let at = at.clamp(self.pinned, self.items.len());
            self.items.insert(at, item);
            self.active += usize::from(at <= self.active);
            // Never used yet: last in the order of use.
            self.recent.push(item);
        }
    }
    /// Removes `item`. The active tab stays the same, or passes to the right neighbour, then to the left
    /// one.
    pub fn remove(&mut self, item: T) -> bool {
        let Some(i) = self.position(item) else { return false };
        self.walk = None;
        self.items.remove(i);
        self.recent.retain(|&o| o != item);
        self.pinned -= usize::from(i < self.pinned);
        if i < self.active || (self.active == self.items.len() && self.active > 0) {
            self.active -= 1;
        }
        if !self.items.is_empty() {
            self.used();
        }
        true
    }
    /// Moves `item` to index `to`, or to the nearest one among the tabs of its kind, pinned or not.
    pub fn reorder(&mut self, item: T, to: usize) -> bool {
        let Some(from) = self.position(item) else { return false };
        let to = if from < self.pinned { to.min(self.pinned - 1) } else { to.clamp(self.pinned, self.items.len() - 1) };
        if from != to {
            self.rearrange(|items| {
                items.remove(from);
                items.insert(to, item);
            });
        }
        from != to
    }
    /// Puts `chosen` together, in their present order, after the first `before` other tabs. Pinned or not, each stays
    /// among those of its kind.
    pub fn gather(&mut self, chosen: &[T], before: usize) -> bool {
        let (moved, mut order): (Vec<T>, Vec<T>) = self.items.iter().partition(|i| chosen.contains(i));
        order.splice(before.min(order.len())..before.min(order.len()), moved);
        self.set_order(&order)
    }
    /// Takes the order of `wanted`. Unknown tabs are ignored, forgotten ones stay behind the others, and the pinned ones
    /// stay in front.
    pub fn set_order(&mut self, wanted: &[T]) -> bool {
        let rank = |i: &T| wanted.iter().position(|w| w == i).unwrap_or(usize::MAX);
        let (before, pinned) = (self.items.clone(), self.pinned);
        self.rearrange(|items| {
            items[..pinned].sort_by_key(rank);
            items[pinned..].sort_by_key(rank);
        });
        self.items != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_are_dropped_and_empty_groups_refused() {
        assert_eq!(Tabs::new(&[1, 2, 1]).expect("not empty").items(), [1, 2]);
        assert!(Tabs::<i32>::new(&[]).is_none());
    }

    #[test]
    fn inserting_a_tab_anywhere_keeps_the_active_one() {
        for active in 1..=3 {
            for at in 0..=5 {
                let mut t = Tabs::new(&[1, 2, 3]).expect("not empty");
                t.activate(active);
                t.insert(9, at);
                assert_eq!((t.active(), t.position(9)), (active, Some(at.min(3))));
                t.insert(9, 0);
                assert_eq!(t.len(), 4);
            }
        }
    }

    #[test]
    fn removing_any_tab_keeps_a_valid_active_tab() {
        for active in 1..=4 {
            for gone in 1..=4 {
                let mut t = Tabs::new(&[1, 2, 3, 4]).expect("not empty");
                t.activate(active);
                assert!(t.remove(gone));
                assert!(t.position(t.active()).is_some());
                if active != gone {
                    assert_eq!(t.active(), active, "active {active}, removed {gone}");
                }
            }
        }
    }

    #[test]
    fn closing_the_active_tab_selects_its_right_neighbour_then_left() {
        let mut t = Tabs::new(&[1, 2, 3]).expect("not empty");
        t.activate(2);
        t.remove(2);
        assert_eq!(t.active(), 3);
        t.remove(3);
        assert_eq!(t.active(), 1);
    }

    #[test]
    fn the_heir_is_the_tab_that_removal_selects() {
        for active in 1..=3 {
            let mut t = Tabs::new(&[1, 2, 3]).expect("not empty");
            t.activate(active);
            let heir = t.heir();
            t.remove(active);
            assert_eq!(Some(t.active()), heir);
        }
        assert_eq!(Tabs::new(&[1]).expect("not empty").heir(), None);
    }

    #[test]
    fn stepping_wraps_and_returns() {
        let mut t = Tabs::new(&[1, 2, 3]).expect("not empty");
        assert_eq!(t.neighbour(Step::Previous, Ends::Wrap), 3);
        assert_eq!(t.neighbour(Step::Previous, Ends::Stop), 1);
        for _ in 0..3 {
            t.activate(t.neighbour(Step::Next, Ends::Wrap));
        }
        assert_eq!(t.active(), 1);
        for _ in 0..5 {
            t.activate(t.neighbour(Step::Next, Ends::Stop));
        }
        assert_eq!(t.active(), 3, "stops at the last tab");
    }

    #[test]
    fn reordering_never_changes_the_active_tab_or_the_set() {
        for item in 1..=4 {
            for to in 0..6 {
                let mut t = Tabs::new(&[1, 2, 3, 4]).expect("not empty");
                t.activate(3);
                t.reorder(item, to);
                assert_eq!(t.active(), 3);
                let mut s = t.items().to_vec();
                s.sort_unstable();
                assert_eq!(s, [1, 2, 3, 4]);
            }
        }
    }

    #[test]
    fn pinned_tabs_always_come_first() {
        let mut t = Tabs::new(&[1, 2, 3, 4, 5]).expect("not empty");
        t.activate(4);
        assert!(t.pin(3, true) && t.pin(5, true) && !t.pin(5, true));
        assert_eq!((t.items(), t.pinned(), t.active()), (&[3, 5, 1, 2, 4][..], 2, 4));
        t.insert(9, 0);
        assert_eq!(t.items(), [3, 5, 9, 1, 2, 4], "a new tab is not pinned");
        assert!(t.reorder(3, 5) && t.reorder(4, 0));
        assert_eq!(t.items(), [5, 3, 4, 9, 1, 2], "each stays among its kind");
        assert!(t.pin(5, false));
        assert_eq!((t.items(), t.pinned()), (&[3, 5, 4, 9, 1, 2][..], 1), "first of the ordinary ones");
        t.remove(3);
        assert_eq!((t.pinned(), t.active()), (0, 4));
    }

    #[test]
    fn several_tabs_move_together_in_their_order() {
        let mut t = Tabs::new(&[1, 2, 3, 4, 5, 6]).expect("not empty");
        t.activate(3);
        assert!(t.gather(&[5, 2], 0));
        assert_eq!((t.items(), t.active()), (&[2, 5, 1, 3, 4, 6][..], 3));
        t.gather(&[2, 5], 3);
        assert_eq!(t.items(), [1, 3, 4, 2, 5, 6]);
        t.gather(&[1, 6], 99);
        assert_eq!(t.items(), [3, 4, 2, 5, 1, 6]);
        t.pin(5, true);
        t.gather(&[5, 1], 2);
        assert_eq!((t.items(), t.pinned()), (&[5, 3, 4, 1, 2, 6][..], 1), "a pinned one stays pinned");
        assert!(t.set_order(&[6, 42, 2]));
        assert_eq!(t.items(), [5, 6, 2, 3, 4, 1], "unknown ones ignored, the others behind");
        assert!(!t.set_order(&[6, 2]));
    }

    #[test]
    fn the_order_of_use_follows_the_active_tab() {
        let mut t = Tabs::new(&[1, 2, 3, 4]).expect("not empty");
        for i in [3, 2, 4] {
            t.activate(i);
        }
        assert_eq!(t.recent(), [4, 2, 3, 1]);
        t.insert(5, 0);
        assert_eq!(t.recent(), [4, 2, 3, 1, 5]);
        t.remove(2);
        assert_eq!(t.recent(), [4, 3, 1, 5]);
        t.remove(4);
        assert_eq!((t.active(), t.recent()), (3, &[3, 1, 5][..]), "the tab that takes over is the one in use");
    }

    #[test]
    fn walking_back_does_not_change_the_order_until_the_end() {
        let mut t = Tabs::new(&[1, 2, 3]).expect("not empty");
        t.activate(2);
        t.activate(3);
        // One step then the end: the two last tabs swap, again and again.
        for want in [2, 3, 2] {
            let to = t.walk();
            t.activate(to);
            t.end_walk();
            assert_eq!((to, t.recent()[0]), (want, want));
        }
        let seen: Vec<i32> = (0..3)
            .map(|_| {
                let to = t.walk();
                t.activate(to);
                to
            })
            .collect();
        assert_eq!(seen, [3, 1, 2], "then round again");
        t.remove(1);
        assert_eq!(t.recent(), [2, 3], "a closed tab ends the walk");
    }
}
