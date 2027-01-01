//! Several windows chosen together, in a bar or in Mission Control.

/// What a click does to the chosen windows, by the keys held with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// Ctrl: adds this one, or takes it out.
    Toggle,
    /// Shift: from the last chosen one to this one, and nothing else.
    Range,
    /// Both: this range too.
    MoreRange,
}

impl Pick {
    /// `None` for an ordinary click.
    pub const fn of(ctrl: bool, shift: bool) -> Option<Self> {
        match (ctrl, shift) {
            (true, false) => Some(Self::Toggle),
            (false, true) => Some(Self::Range),
            (true, true) => Some(Self::MoreRange),
            (false, false) => None,
        }
    }
}

/// Chosen windows. The order in which they were chosen does not matter: they always act in the order of their tabs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection<T> {
    items: Vec<T>,
    /// Where a range starts.
    anchor: Option<T>,
}

impl<T> Default for Selection<T> {
    fn default() -> Self {
        Self { items: Vec::new(), anchor: None }
    }
}

impl<T: Copy + PartialEq> Selection<T> {
    pub fn items(&self) -> &[T] {
        &self.items
    }
    pub fn contains(&self, item: T) -> bool {
        self.items.contains(&item)
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    /// Forgets everything. True if there was something.
    pub fn clear(&mut self) -> bool {
        self.anchor = None;
        !std::mem::take(&mut self.items).is_empty()
    }
    /// Applies a click on `item` in `order`, where `active` is the item in use.
    pub fn pick(&mut self, pick: Pick, order: &[T], active: T, item: T) {
        match pick {
            Pick::Toggle => {
                // The one in use is what the user sees as chosen already.
                if self.items.is_empty() && item != active {
                    self.toggle(active);
                }
                self.toggle(item);
            }
            Pick::Range => self.extend(order, active, item, false),
            Pick::MoreRange => self.extend(order, active, item, true),
        }
    }
    /// Adds `item`, or takes it out.
    /// Chooses these, and nothing else.
    pub fn set(&mut self, items: &[T]) {
        self.clear();
        items.iter().for_each(|&i| self.toggle(i));
    }
    pub fn toggle(&mut self, item: T) {
        let n = self.items.len();
        self.items.retain(|&i| i != item);
        if self.items.len() == n {
            self.items.push(item);
        }
        self.anchor = Some(item);
    }
    /// Everything between the last chosen item, or `from` without one, and `to`, in `order`. Replaces the rest, unless
    /// `keep`.
    pub fn extend(&mut self, order: &[T], from: T, to: T, keep: bool) {
        let at = |i: T| order.iter().position(|&o| o == i);
        let start = self.anchor.filter(|&a| at(a).is_some()).unwrap_or(from);
        let (Some(a), Some(b)) = (at(start), at(to)) else { return };
        if !keep {
            self.items.clear();
        }
        for &i in &order[a.min(b)..=a.max(b)] {
            if !self.items.contains(&i) {
                self.items.push(i);
            }
        }
        // The next range starts from the same place.
        self.anchor = Some(start);
    }
    /// Forgets those that are gone. True if one was.
    pub fn retain(&mut self, keep: impl Fn(T) -> bool) -> bool {
        let n = self.items.len();
        self.items.retain(|&i| keep(i));
        self.anchor = self.anchor.filter(|&a| keep(a));
        self.items.len() != n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_with_a_key_starts_from_the_tab_in_use() {
        let mut s = Selection::default();
        s.pick(Pick::Toggle, &ORDER, 2, 5);
        assert_eq!(s.items(), [2, 5]);
        s.pick(Pick::Toggle, &ORDER, 2, 2);
        assert_eq!(s.items(), [5]);
        s.clear();
        s.pick(Pick::Range, &ORDER, 2, 4);
        assert_eq!(s.items(), [2, 3, 4]);
        s.clear();
        s.pick(Pick::Toggle, &ORDER, 2, 2);
        assert_eq!(s.items(), [2], "the tab in use alone");
    }

    const ORDER: [i32; 6] = [1, 2, 3, 4, 5, 6];

    #[test]
    fn a_second_click_takes_out_what_the_first_one_added() {
        let mut s = Selection::default();
        s.toggle(3);
        s.toggle(5);
        s.toggle(3);
        assert_eq!(s.items(), [5]);
        assert!(s.clear() && !s.clear() && s.is_empty());
    }

    #[test]
    fn a_range_starts_from_the_same_place_until_another_click() {
        let mut s = Selection::default();
        s.extend(&ORDER, 2, 4, false);
        assert_eq!(s.items(), [2, 3, 4], "from the active tab");
        s.extend(&ORDER, 6, 1, false);
        assert_eq!(s.items(), [1, 2], "the other way, from the same tab");
        s.toggle(5);
        s.extend(&ORDER, 1, 6, true);
        assert_eq!(s.items(), [1, 2, 5, 6], "added to the rest");
        s.extend(&ORDER, 1, 42, false);
        assert_eq!(s.len(), 4, "unknown: nothing changes");
    }

    #[test]
    fn what_is_gone_is_forgotten_even_as_a_start() {
        let mut s = Selection::default();
        s.toggle(2);
        s.toggle(4);
        assert!(s.retain(|i| i != 4) && !s.retain(|_| true));
        s.extend(&[1, 2, 3], 1, 2, false);
        assert_eq!(s.items(), [1, 2]);
    }
}
