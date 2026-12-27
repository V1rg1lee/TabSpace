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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tabs<T> {
    items: Vec<T>,
    active: usize,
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
        (!unique.is_empty()).then_some(Self { items: unique, active: 0 })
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
    /// Adds `item` at the end if it is missing.
    pub fn push(&mut self, item: T) {
        if self.position(item).is_none() {
            self.items.push(item);
        }
    }
    /// Adds `item` at index `at`, or at the end, without changing the active tab.
    pub fn insert(&mut self, item: T, at: usize) {
        if self.position(item).is_none() {
            let at = at.min(self.items.len());
            self.items.insert(at, item);
            self.active += usize::from(at <= self.active);
        }
    }
    /// Removes `item`. The active tab stays the same, or passes to the right neighbour, then to the left
    /// one.
    pub fn remove(&mut self, item: T) -> bool {
        let Some(i) = self.position(item) else { return false };
        self.items.remove(i);
        if i < self.active || (self.active == self.items.len() && self.active > 0) {
            self.active -= 1;
        }
        true
    }
    /// Moves `item` to index `to` without changing the active tab.
    pub fn reorder(&mut self, item: T, to: usize) -> bool {
        let Some(from) = self.position(item) else { return false };
        let to = to.min(self.items.len() - 1);
        if from == to {
            return false;
        }
        let active = self.active();
        let it = self.items.remove(from);
        self.items.insert(to, it);
        self.active = self.position(active).unwrap_or(0);
        true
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
}
