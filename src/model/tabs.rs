//! Model of a group of tabs: order, active tab, pinned tabs and stacks, without any call to Windows.

use crate::model::stack::Stack;
use std::ops::Range;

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
/// The pinned tabs are the first `pinned` ones: a pinned tab after an ordinary one cannot exist. The tabs of a stack are
/// ordinary ones and stand side by side: [`Tabs::tidy`] ends every change of order, so nothing else has to care.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tabs<T> {
    items: Vec<T>,
    active: usize,
    pinned: usize,
    /// Every tab, the one used last first. The active one is at its head, except during a walk.
    recent: Vec<T>,
    /// Place in `recent` while the user goes back through it: the order must not change under their feet.
    walk: Option<usize>,
    /// In the order of the bar. None is empty.
    stacks: Vec<Stack>,
    /// Tabs that are in a stack, and which one.
    stacked: Vec<(T, u32)>,
    /// Highest number given to a stack: none is used twice, as an awaited window may still have it.
    made: u32,
}

/// Stack that tabs go to when they are moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goes {
    /// They stay in theirs, or in none.
    Same,
    /// Out of any stack. One that moves as a whole stays what it is.
    Out,
    In(u32),
}

/// What a bar shows after its pinned tabs, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Tab(usize),
    /// Head of a stack, by its place among the stacks.
    Head(usize),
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
        (!unique.is_empty()).then(|| Self {
            recent: unique.clone(),
            items: unique,
            active: 0,
            pinned: 0,
            walk: None,
            stacks: Vec::new(),
            stacked: Vec::new(),
            made: 0,
        })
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
        self.tidy();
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
    /// Adds `item`, not pinned, at index `at` or at the nearest possible one, without changing the active tab. Between two
    /// tabs of a stack, it is in that stack.
    pub fn insert(&mut self, item: T, at: usize) {
        if self.position(item).is_none() {
            let at = at.clamp(self.pinned, self.items.len());
            if let Some(id) = self.around(at) {
                self.stacked.push((item, id));
            }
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
        self.tidy();
        if !self.items.is_empty() {
            self.used();
        }
        true
    }
    /// Moves `item` to index `to`, or to the nearest one among the tabs of its kind, pinned or not. It enters a stack
    /// between two of its tabs, and leaves its own once it is beside none of them.
    pub fn reorder(&mut self, item: T, to: usize) -> bool {
        let Some(from) = self.position(item) else { return false };
        let to = if from < self.pinned { to.min(self.pinned - 1) } else { to.clamp(self.pinned, self.items.len() - 1) };
        if from != to {
            self.rearrange(|items| {
                items.remove(from);
                items.insert(to, item);
            });
            let beside = [to.checked_sub(1), Some(to + 1)].map(|i| self.id_at(i?));
            let now = self.id_of(item);
            let alone = now.is_some_and(|id| self.stacked.iter().filter(|s| s.1 == id).count() == 1);
            let id = match beside {
                // The last tab of a stack takes it along.
                [None, None] if alone => now,
                [a, b] if a == b => a,
                [a, b] if a == now || b == now || alone => now,
                _ => None,
            };
            self.stacked.retain(|s| s.0 != item);
            self.stacked.extend(id.filter(|_| to >= self.pinned).map(|id| (item, id)));
            self.tidy();
        }
        from != to
    }
    /// Takes `item` one step further, as the keyboard does. At the end of its stack, or at the edge of another one, a step
    /// only leaves the one or enters the other. A folded stack is passed in one step.
    pub fn nudge(&mut self, item: T, step: Step) -> bool {
        let Some(at) = self.position(item) else { return false };
        let (own, pinned) = (self.id_of(item), at < self.pinned);
        let alone = own.is_some_and(|id| self.members(id).len() == 1);
        let next = if step == Step::Next { Some(at + 1) } else { at.checked_sub(1) };
        let next = next.filter(|n| *n < self.len() && (*n < self.pinned) == pinned);
        let other = next.and_then(|n| self.id_at(n));
        if own.is_some() && own != other && !alone {
            return self.take_out(&[item]);
        }
        let Some(next) = next else { return false };
        match other.filter(|id| own != Some(*id)) {
            Some(id) if own.is_none() && self.stack(id).is_some_and(|s| !s.folded) => {
                self.stacked.push((item, id));
                self.tidy();
                true
            }
            Some(id) => {
                let all = self.range(id);
                self.reorder(item, if step == Step::Next { all.end - 1 } else { all.start })
            }
            None => self.reorder(item, next),
        }
    }
    /// Takes a whole stack past the tab or the stack beside it.
    pub fn nudge_stack(&mut self, id: u32, step: Step) -> bool {
        let own = self.range(id);
        let next = if step == Step::Next { Some(own.end) } else { own.start.checked_sub(1) };
        let Some(next) = next.filter(|n| !own.is_empty() && (self.pinned..self.len()).contains(n)) else {
            return false;
        };
        let n = self.id_at(next).map_or(1, |o| self.range(o).len());
        let before = if step == Step::Next { own.start + n } else { own.start - n };
        let all = self.members(id).to_vec();
        self.gather(&all, before, Goes::Out)
    }
    /// Puts `chosen` together, in their present order, after the first `before` other tabs, and in the stack that `into`
    /// says. Pinned or not, each stays among those of its kind. True if anything changed.
    pub fn gather(&mut self, chosen: &[T], before: usize, into: Goes) -> bool {
        let was = self.stacked.clone();
        let whole: Vec<u32> = self.packs(chosen).iter().map(|p| p.0.id).collect();
        let (moved, mut order): (Vec<T>, Vec<T>) = self.items.iter().partition(|i| chosen.contains(i));
        let mut before = before.min(order.len());
        match into {
            Goes::In(id) => self.assign(chosen, id),
            Goes::Out => self.stacked.retain(|s| !chosen.contains(&s.0) || whole.contains(&s.1)),
            Goes::Same => {}
        }
        if !matches!(into, Goes::In(_)) && !whole.is_empty() {
            // A stack never goes inside another one: it stops at the nearest end.
            let id = |i: usize| order.get(i).and_then(|&w| self.id_of(w));
            if before > 0 && id(before).is_some() && id(before - 1) == id(before) {
                let own = id(before);
                let start = (0..before).rev().take_while(|&i| id(i) == own).last().unwrap_or(before);
                let end = (before..order.len()).take_while(|&i| id(i) == own).last().map_or(before, |i| i + 1);
                before = if before - start < end - before { start } else { end };
            }
        }
        order.splice(before..before, moved);
        self.set_order(&order) || self.stacked.len() != was.len() || was.iter().any(|s| !self.stacked.contains(s))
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
        self.tidy();
        self.items != before
    }

    // --- Stacks ------------------------------------------------------------------------------

    /// Brings the tabs of each stack side by side, where the first of them is, and forgets the stacks that are empty.
    fn tidy(&mut self) {
        if self.stacks.is_empty() && self.stacked.is_empty() {
            return;
        }
        let (items, stacks, pinned) = (&self.items, &self.stacks, self.pinned);
        let mut stacked = std::mem::take(&mut self.stacked);
        stacked.retain(|(w, id)| {
            items.iter().position(|i| i == w).is_some_and(|i| i >= pinned) && stacks.iter().any(|s| s.id == *id)
        });
        self.stacked = stacked;
        let mut order = self.items[..pinned].to_vec();
        for &w in &self.items[pinned..] {
            match self.id_of(w) {
                _ if order.contains(&w) => {}
                None => order.push(w),
                Some(id) => order.extend(self.items[pinned..].iter().filter(|o| self.id_of(**o) == Some(id))),
            }
        }
        self.rearrange(|items| *items = order);
        let first = |s: &Stack| self.items.iter().position(|&w| self.id_of(w) == Some(s.id));
        let mut kept: Vec<(usize, Stack)> = self.stacks.iter().filter_map(|s| Some((first(s)?, s.clone()))).collect();
        kept.sort_by_key(|s| s.0);
        self.stacks = kept.into_iter().map(|s| s.1).collect();
    }
    fn id_of(&self, item: T) -> Option<u32> {
        self.stacked.iter().find(|s| s.0 == item).map(|s| s.1)
    }
    fn id_at(&self, i: usize) -> Option<u32> {
        self.items.get(i).and_then(|&w| self.id_of(w))
    }
    /// Stack that has a tab on each side of gap `at`.
    fn around(&self, at: usize) -> Option<u32> {
        self.id_at(at.checked_sub(1)?).filter(|id| self.id_at(at) == Some(*id))
    }
    fn assign(&mut self, wins: &[T], id: u32) {
        self.stacked.retain(|s| !wins.contains(&s.0));
        self.stacked.extend(wins.iter().filter(|w| self.items.contains(w)).map(|&w| (w, id)));
    }
    /// The stacks, in the order of the bar.
    pub fn stacks(&self) -> &[Stack] {
        &self.stacks
    }
    pub fn stack(&self, id: u32) -> Option<&Stack> {
        self.stacks.iter().find(|s| s.id == id)
    }
    pub fn stack_mut(&mut self, id: u32) -> Option<&mut Stack> {
        self.stacks.iter_mut().find(|s| s.id == id)
    }
    pub fn stack_of(&self, item: T) -> Option<&Stack> {
        self.stack(self.id_of(item)?)
    }
    /// Places of the tabs of a stack. Empty if there is no such stack.
    pub fn range(&self, id: u32) -> Range<usize> {
        let mut all = (0..self.items.len()).filter(|&i| self.id_at(i) == Some(id));
        let first = all.next();
        first.map_or(0..0, |f| f..all.next_back().unwrap_or(f) + 1)
    }
    pub fn members(&self, id: u32) -> &[T] {
        &self.items[self.range(id)]
    }
    /// Gap `at`, or the end of the stack it is in.
    pub fn outside(&self, at: usize) -> usize {
        self.around(at).map_or(at, |id| self.range(id).end)
    }
    fn add_stack(&mut self, s: Stack) -> u32 {
        let id = if s.id != 0 && self.stack(s.id).is_none() { s.id } else { self.made.saturating_add(1) };
        self.made = self.made.max(id);
        self.stacks.push(Stack { id, ..s });
        id
    }
    /// Says that the numbers up to this one are taken: windows that are awaited have them.
    pub fn reserve(&mut self, id: u32) {
        self.made = self.made.max(id);
    }
    /// Makes a stack of these tabs, where the first one is. The pinned ones are left out. `None` if nothing is left.
    pub fn stack_up(&mut self, wins: &[T]) -> Option<u32> {
        let wins: Vec<T> = self.items[self.pinned..].iter().copied().filter(|w| wins.contains(w)).collect();
        if wins.is_empty() {
            return None;
        }
        let id = self.add_stack(Stack::default());
        self.assign(&wins, id);
        self.tidy();
        Some(id)
    }
    /// Puts these tabs at the end of a stack, in their order.
    pub fn put_in(&mut self, wins: &[T], id: u32) -> bool {
        let end = self.range(id).end;
        let before = self.items[..end].iter().filter(|w| !wins.contains(w)).count();
        self.stack(id).is_some() && self.gather(wins, before, Goes::In(id))
    }
    /// Says that these tabs, already beside it, are in this stack.
    pub fn enlist(&mut self, wins: &[T], id: u32) {
        if self.stack(id).is_some() {
            self.assign(wins, id);
            self.tidy();
        }
    }
    /// Takes these tabs out of their stack. They stay beside it.
    pub fn take_out(&mut self, wins: &[T]) -> bool {
        let n = self.stacked.len();
        self.stacked.retain(|s| !wins.contains(&s.0));
        let changed = self.stacked.len() != n;
        self.tidy();
        changed
    }
    /// The tabs of a stack stay, and the stack goes.
    pub fn unstack(&mut self, id: u32) {
        self.stacks.retain(|s| s.id != id);
        self.tidy();
    }
    /// Stacks whose tabs are all among `wins`, to give back with [`Self::repack`] in another group.
    pub fn packs(&self, wins: &[T]) -> Vec<(Stack, Vec<T>)> {
        let all = self.stacks.iter().map(|s| (s.clone(), self.members(s.id).to_vec()));
        all.filter(|p| p.1.iter().all(|w| wins.contains(w))).collect()
    }
    /// Makes these stacks again with those of their tabs that are here. Each keeps its number if it is free.
    pub fn repack(&mut self, packs: &[(Stack, Vec<T>)]) {
        for (stack, wins) in packs {
            let here: Vec<T> = self.items[self.pinned..].iter().copied().filter(|w| wins.contains(w)).collect();
            if here.is_empty() {
                continue;
            }
            let id = self.add_stack(stack.clone());
            self.assign(&here, id);
            self.tidy();
        }
    }
    /// Takes the order and the stacks of `was`, an earlier state of the same group. Tabs that came since stay behind.
    pub fn arrange_as(&mut self, was: &Self) -> bool {
        let before = self.clone();
        self.stacks.clone_from(&was.stacks);
        self.stacked.clone_from(&was.stacked);
        self.set_order(&was.items);
        *self != before
    }
    /// What the bar shows after the pinned tabs, if there is any stack. `seen`: tabs on the screen, which no stack hides.
    pub fn pieces(&self, seen: impl Fn(T) -> bool) -> Vec<Piece> {
        let mut out = Vec::new();
        if self.stacks.is_empty() {
            return out;
        }
        let mut last = None;
        for i in self.pinned..self.items.len() {
            let id = self.id_at(i);
            let k = id.and_then(|id| self.stacks.iter().position(|s| s.id == id));
            out.extend(k.filter(|_| id != last).map(Piece::Head));
            if k.is_none_or(|k| !self.stacks[k].folded) || i == self.active || seen(self.items[i]) {
                out.push(Piece::Tab(i));
            }
            last = id;
        }
        out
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
        assert!(t.gather(&[5, 2], 0, Goes::Same));
        assert_eq!((t.items(), t.active()), (&[2, 5, 1, 3, 4, 6][..], 3));
        t.gather(&[2, 5], 3, Goes::Same);
        assert_eq!(t.items(), [1, 3, 4, 2, 5, 6]);
        t.gather(&[1, 6], 99, Goes::Same);
        assert_eq!(t.items(), [3, 4, 2, 5, 1, 6]);
        t.pin(5, true);
        t.gather(&[5, 1], 2, Goes::Same);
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

    fn stacked() -> Tabs<i32> {
        let mut t = Tabs::new(&[1, 2, 3, 4, 5, 6]).expect("not empty");
        assert_eq!(t.stack_up(&[4, 2]), Some(1));
        t
    }
    /// Everything that must hold whatever is done.
    fn sound(t: &Tabs<i32>) {
        let mut all = t.items().to_vec();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), t.len(), "a tab is there twice: {t:?}");
        assert!(t.position(t.active()).is_some());
        let mut last = t.pinned();
        for s in t.stacks() {
            let r = t.range(s.id);
            assert!(!r.is_empty() && r.start >= last, "{t:?}");
            assert!(t.items()[r.clone()].iter().all(|&w| t.stack_of(w) == Some(s)));
            last = r.end;
        }
        assert_eq!(t.stacked.len(), t.stacks().iter().map(|s| t.members(s.id).len()).sum::<usize>());
        let mut ids: Vec<u32> = t.stacks().iter().map(|s| s.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), t.stacks().len());
    }

    #[test]
    fn a_stack_brings_its_tabs_together_where_the_first_one_is() {
        let mut t = stacked();
        assert_eq!(t.items(), [1, 2, 4, 3, 5, 6]);
        assert_eq!((t.members(1), t.active()), (&[2, 4][..], 1));
        assert!(t.put_in(&[6, 1], 1));
        assert_eq!((t.items(), t.members(1)), (&[2, 4, 1, 6, 3, 5][..], &[2, 4, 1, 6][..]));
        assert_eq!(t.stack_up(&[4]), Some(2), "out of the middle of the other one");
        assert_eq!((t.items(), t.members(1), t.members(2)), (&[2, 1, 6, 4, 3, 5][..], &[2, 1, 6][..], &[4][..]));
        assert!(t.take_out(&[1]));
        assert_eq!((t.items(), t.members(1)), (&[2, 6, 1, 4, 3, 5][..], &[2, 6][..]));
        t.unstack(1);
        assert_eq!((t.items(), t.stacks().len()), (&[2, 6, 1, 4, 3, 5][..], 1));
        assert!(t.remove(4) && t.stacks().is_empty(), "nothing is left in it");
    }

    #[test]
    fn a_pinned_tab_is_in_no_stack() {
        let mut t = stacked();
        t.pin(4, true);
        assert_eq!((t.items(), t.members(1)), (&[4, 1, 2, 3, 5, 6][..], &[2][..]));
        assert_eq!(t.stack_up(&[4]), None);
        t.pin(2, true);
        assert!(t.stacks().is_empty());
        t.pin(2, false);
        assert!(t.stack_of(2).is_none());
        sound(&t);
    }

    #[test]
    fn a_tab_enters_a_stack_between_two_of_its_tabs_and_leaves_it_beyond() {
        let mut t = stacked();
        t.insert(9, 2);
        assert_eq!(t.members(1), [2, 9, 4]);
        t.insert(8, 1);
        assert!(t.stack_of(8).is_none(), "beside it is not in it");
        // 1 8 [2 9 4] 3 5 6
        assert!(t.reorder(8, 2));
        assert_eq!(t.members(1), [2, 8, 9, 4]);
        assert!(t.reorder(4, 5));
        assert_eq!((t.items(), t.members(1)), (&[1, 2, 8, 9, 3, 4, 5, 6][..], &[2, 8, 9][..]));
        assert!(t.reorder(9, 2));
        assert_eq!(t.members(1), [2, 9, 8], "it moves inside");
        t.stack_mut(1).expect("there").folded = true;
        assert!(t.nudge(1, Step::Next) && t.stack_of(1).is_none(), "one step over it");
        assert_eq!(t.items(), [2, 9, 8, 1, 3, 4, 5, 6]);
        assert!(t.nudge(1, Step::Previous) && !t.nudge(1, Step::Previous) && !t.nudge(6, Step::Next));
        assert_eq!(t.items(), [1, 2, 9, 8, 3, 4, 5, 6]);
    }

    #[test]
    fn a_step_enters_a_stack_or_leaves_it_before_going_further() {
        let mut t = stacked();
        // 1 [2 4] 3 5 6
        let mut go = |w, s, want: &[i32], inside: &[i32]| {
            assert!(t.nudge(w, s));
            assert_eq!((t.items(), t.members(1)), (want, inside));
        };
        go(1, Step::Next, &[1, 2, 4, 3, 5, 6], &[1, 2, 4]);
        go(1, Step::Next, &[2, 1, 4, 3, 5, 6], &[2, 1, 4]);
        go(1, Step::Next, &[2, 4, 1, 3, 5, 6], &[2, 4, 1]);
        go(1, Step::Next, &[2, 4, 1, 3, 5, 6], &[2, 4]);
        go(1, Step::Next, &[2, 4, 3, 1, 5, 6], &[2, 4]);
        go(4, Step::Next, &[2, 4, 3, 1, 5, 6], &[2]);
        // Alone in it, a tab takes its stack along, and no further stack is entered.
        go(2, Step::Next, &[4, 2, 3, 1, 5, 6], &[2]);
        t.stack_up(&[3, 1]);
        assert!(t.nudge(2, Step::Next));
        assert_eq!((t.items(), t.members(1), t.members(2)), (&[4, 3, 1, 2, 5, 6][..], &[2][..], &[3, 1][..]));
        assert!(t.nudge_stack(2, Step::Previous) && !t.nudge_stack(2, Step::Previous));
        assert!(t.nudge_stack(1, Step::Previous) && t.nudge_stack(1, Step::Previous));
        assert_eq!((t.items(), t.stacks().len()), (&[2, 3, 1, 4, 5, 6][..], 2));
        assert!(t.nudge_stack(1, Step::Next));
        assert_eq!(t.items(), [3, 1, 2, 4, 5, 6]);
    }

    #[test]
    fn a_stack_moves_as_a_whole_and_never_inside_another() {
        let mut t = stacked();
        t.stack_up(&[5, 6]);
        // 1 [2 4] 3 [5 6]
        assert!(t.gather(&[2, 4], 3, Goes::Out), "aimed between 5 and 6");
        assert_eq!((t.items(), t.members(1), t.members(2)), (&[1, 3, 5, 6, 2, 4][..], &[2, 4][..], &[5, 6][..]));
        assert!(t.gather(&[2], 3, Goes::In(2)));
        assert_eq!((t.items(), t.members(2)), (&[1, 3, 5, 2, 6, 4][..], &[5, 2, 6][..]));
        assert!(t.gather(&[6], 4, Goes::Out), "the order stays, the stack changes");
        assert_eq!((t.items(), t.members(2)), (&[1, 3, 5, 2, 6, 4][..], &[5, 2][..]));
        assert!(!t.gather(&[6], 4, Goes::Out) && !t.gather(&[6], 4, Goes::Same));
        assert!(t.gather(&[4], 0, Goes::Out));
        assert_eq!((t.items(), t.members(1)), (&[4, 1, 3, 5, 2, 6][..], &[4][..]), "the last tab takes it along");
    }

    #[test]
    fn stacks_follow_their_tabs_to_another_group() {
        let (t, mut other) = (stacked(), stacked());
        let packs = t.packs(&[2, 4, 5]);
        assert_eq!(packs.len(), 1);
        assert!(t.packs(&[2, 5]).is_empty(), "a part of a stack is no stack");
        for w in [12, 14] {
            other.insert(w, usize::MAX);
        }
        let packs: Vec<_> = packs.into_iter().map(|(s, w)| (s, w.iter().map(|w| w + 10).collect())).collect();
        other.repack(&packs);
        assert_eq!((other.members(1), other.members(2)), (&[2, 4][..], &[12, 14][..]));
        assert_eq!((other.outside(2), other.outside(3)), (3, 3));
        sound(&other);
    }

    #[test]
    fn a_folded_stack_shows_its_head_and_what_is_on_the_screen() {
        use Piece::{Head, Tab};
        let mut t = stacked();
        assert!(Tabs::new(&[1, 2]).expect("not empty").pieces(|_| false).is_empty(), "nothing to say without a stack");
        assert_eq!(t.pieces(|_| false), [Tab(0), Head(0), Tab(1), Tab(2), Tab(3), Tab(4), Tab(5)]);
        t.stack_mut(1).expect("there").folded = true;
        assert_eq!(t.pieces(|_| false), [Tab(0), Head(0), Tab(3), Tab(4), Tab(5)]);
        t.activate(4);
        assert_eq!(t.pieces(|_| false), [Tab(0), Head(0), Tab(2), Tab(3), Tab(4), Tab(5)]);
        assert_eq!(t.pieces(|w| w == 2)[1..4], [Head(0), Tab(1), Tab(2)]);
    }

    #[test]
    fn whatever_is_done_the_tabs_and_the_stacks_stay_sound() {
        let mut seed = 7u32;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (seed >> 16) as usize % n
        };
        let mut t = Tabs::new(&(0..8).collect::<Vec<_>>()).expect("not empty");
        let mut came = 8;
        for _ in 0..4000 {
            let w = t.items()[next(t.len())];
            let some: Vec<i32> = t.items().iter().copied().filter(|_| next(3) == 0).collect();
            let id = t.stacks().get(next(4)).map_or(0, |s| s.id);
            let was = t.clone();
            let mut set = t.items().to_vec();
            match next(12) {
                0 if t.len() < 14 => {
                    t.insert(came, next(16));
                    set.push(came);
                    came += 1;
                }
                1 if t.len() > 3 => {
                    t.remove(w);
                    set.retain(|o| *o != w);
                }
                2 => _ = t.pin(w, next(2) == 0),
                3 => _ = t.stack_up(&some),
                4 => _ = t.put_in(&some, id),
                5 => _ = t.take_out(&some),
                6 => t.unstack(id),
                7 if next(2) == 0 => _ = t.reorder(w, next(14)),
                7 => {
                    let step = if next(2) == 0 { Step::Next } else { Step::Previous };
                    t.nudge(w, step);
                    t.nudge_stack(id, step);
                }
                8 => {
                    let into = [Goes::Same, Goes::Out, Goes::In(id)][next(if id == 0 { 2 } else { 3 })];
                    t.gather(&some, next(14), into);
                }
                9 => _ = t.activate(w),
                10 => {
                    let packs = t.packs(&some);
                    packs.iter().for_each(|p| t.unstack(p.0.id));
                    t.repack(&packs);
                    assert_eq!((t.items(), t.stacks()), (was.items(), was.stacks()), "given back as they were");
                }
                _ => {
                    t.gather(&some, next(14), Goes::Out);
                    t.arrange_as(&was);
                    assert_eq!((t.items(), t.stacks()), (was.items(), was.stacks()));
                }
            }
            sound(&t);
            let mut now = t.items().to_vec();
            now.sort_unstable();
            set.sort_unstable();
            assert_eq!(now, set);
        }
    }
}
