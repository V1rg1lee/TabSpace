//! Paint-only tab motion. Hit testing and insertion always use the real layout.

#![forbid(unsafe_code)]

use super::*;

const DURATION: Duration = Duration::from_millis(145);

#[derive(Debug, Clone, Copy)]
struct Slot {
    win: Win,
    index: usize,
    from: Rect,
    to: Rect,
}

impl Slot {
    fn at(&self, remaining: f32) -> Rect {
        let edge = |a: i32, b: i32| b + ((a - b) as f32 * remaining).round() as i32;
        let (a, b) = (self.from, self.to);
        Rect::new(edge(a.l, b.l), edge(a.t, b.t), edge(a.r, b.r), edge(a.b, b.b))
    }
}

#[derive(Debug)]
pub(super) struct Slide {
    gid: u32,
    slots: Vec<Slot>,
    start: Instant,
    // Only a single dragged tab tracks the mouse. A selection slides together on reorder.
    grip: Option<(Win, i32)>,
    vertical: bool,
    pinned: usize,
    pub(super) releasing: bool,
}

impl Slide {
    fn axis(&self, r: Rect) -> (i32, i32) {
        if self.vertical { (r.t, r.b) } else { (r.l, r.r) }
    }

    fn remaining(&self, now: Instant) -> f32 {
        (1.0 - now.duration_since(self.start).as_secs_f32() / DURATION.as_secs_f32()).max(0.0).powi(3)
    }

    fn retarget(&mut self, layout: &BarLayout, wins: &[Win], now: Instant) {
        let remaining = self.remaining(now);
        self.slots = layout
            .tabs
            .iter()
            .map(|&(index, to)| {
                let win = wins[index];
                let from = self.slots.iter().find(|s| s.win == win).map_or(to, |s| s.at(remaining));
                Slot { win, index, from, to }
            })
            .collect();
        self.start = now;
    }

    fn follow(&mut self, pointer: i32) {
        let Some((win, offset)) = self.grip else { return };
        let Some(i) = self.slots.iter().position(|s| s.win == win) else { return };
        let held = self.slots[i];
        let (start, end) = self.axis(held.to);
        let (mut lo, mut hi) = (start, end);
        for slot in &self.slots {
            if (slot.index < self.pinned) == (held.index < self.pinned) {
                let (l, r) = self.axis(slot.to);
                lo = lo.min(l);
                hi = hi.max(r);
            }
        }
        let delta = (pointer - offset).clamp(lo, hi - (end - start)) - start;
        let r = if self.vertical { held.to.offset(0, delta) } else { held.to.offset(delta, 0) };
        self.slots[i].from = r;
    }

    fn position(&self, s: &Slot, remaining: f32) -> Rect {
        if !self.releasing && self.grip.is_some_and(|(w, _)| w == s.win) { s.from } else { s.at(remaining) }
    }

    pub(super) fn frame(&self, gid: u32, layout: &BarLayout, wins: &[Win]) -> Option<Vec<(usize, Rect)>> {
        if gid != self.gid
            || self.slots.len() != layout.tabs.len()
            || self.slots.iter().zip(&layout.tabs).any(|(s, &(i, r))| s.index != i || s.to != r || s.win != wins[i])
        {
            return None;
        }
        let remaining = self.remaining(Instant::now());
        let mut frame = Vec::with_capacity(self.slots.len());
        let mut front = None;
        for s in &self.slots {
            let item = (s.index, self.position(s, remaining));
            if self.grip.is_some_and(|(w, _)| w == s.win) { front = Some(item) } else { frame.push(item) }
        }
        frame.extend(front);
        Some(frame)
    }
}

impl App {
    pub(super) fn clear_slide(&mut self) {
        if let Some(slide) = self.slide.take()
            && let Some(g) = self.index(slide.gid)
        {
            self.render(g);
        }
    }

    pub(super) fn release_slide(&mut self) {
        let Some(slide) = &mut self.slide else { return };
        let now = Instant::now();
        let remaining = slide.remaining(now);
        for i in 0..slide.slots.len() {
            slide.slots[i].from = slide.position(&slide.slots[i], remaining);
        }
        slide.releasing = true;
        slide.start = now;
        self.arm_shared(Shared::Slide, 16);
    }

    pub(super) fn advance_slide(&mut self) {
        let Some(slide) = &self.slide else { return };
        let Some(g) = self.index(slide.gid) else {
            self.slide = None;
            return;
        };
        if slide.start.elapsed() < DURATION {
            self.arm_shared(Shared::Slide, 16);
        } else if slide.releasing {
            self.slide = None;
        }
        self.render(g);
    }

    pub(super) fn reorder_drag(&mut self, g: usize, win: Win, held: &[Win], down: (i32, i32), at: (i32, i32)) {
        let gr = &mut self.groups[g];
        let layout = gr.layout();
        let places: Vec<_> = held.iter().filter_map(|&w| gr.tabs.position(w)).collect();
        let (before, goes, into) = layout.slot_for(at, &gr.folds(), &places);
        let goes = into.and_then(|k| gr.tabs.stacks().get(k)).map_or(goes, |s| Goes::In(s.id));
        let now = Instant::now();
        let axis = |(x, y)| if layout.vertical { y } else { x };
        if self.slide.is_none() && self.settings.animations && overview::windows_animates() {
            let mut slide = Slide {
                gid: gr.id,
                slots: Vec::new(),
                start: now,
                grip: None,
                vertical: layout.vertical,
                pinned: gr.tabs.pinned(),
                releasing: false,
            };
            slide.retarget(&layout, gr.tabs.items(), now);
            if held.len() == 1
                && let Some(r) = gr.tabs.position(win).and_then(|i| layout.tab(i))
            {
                slide.grip = Some((win, axis(down) - slide.axis(r).0));
            }
            self.slide = Some(slide);
        }
        let was = gr.tabs.clone();
        // From where they were at first: a stack that the tabs only pass over keeps nothing of them, and theirs is not lost.
        if goes != Goes::Same
            && let Some(first) = &self.order
        {
            gr.tabs.arrange_as(first);
        }
        gr.tabs.gather(held, before, goes);
        let changed = gr.tabs != was;
        if let Some(slide) = &mut self.slide {
            if changed {
                slide.retarget(&gr.layout(), gr.tabs.items(), now);
            }
            slide.follow(axis(at));
            if changed {
                self.arm_shared(Shared::Slide, 16);
            }
        }
        if changed || self.slide.as_ref().is_some_and(|s| s.grip.is_some()) {
            self.render(g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversal_starts_at_the_painted_position() {
        let a = Rect::new(0, 0, 100, 30);
        let b = a.offset(100, 0);
        let mut layout = BarLayout::default();
        layout.tabs = vec![(0, a), (1, b)];
        let now = Instant::now();
        let mut slide = Slide {
            gid: 1,
            slots: vec![],
            start: now,
            grip: Some((Win(1), 15)),
            vertical: false,
            pinned: 0,
            releasing: false,
        };
        slide.retarget(&layout, &[Win(1), Win(2)], now);
        slide.retarget(&layout, &[Win(2), Win(1)], now);
        slide.follow(95);
        assert_eq!(slide.position(&slide.slots[1], 0.0).l, 80);
        let mid = now + DURATION / 2;
        let x = slide.slots[0].at(slide.remaining(mid)).l;
        assert!(x > 0 && x < 50);
        slide.retarget(&layout, &[Win(1), Win(2)], mid);
        assert_eq!(slide.slots[1].from.l, x);
        assert_eq!(slide.slots[1].at(0.0), b);
        assert!(slide.frame(1, &layout, &[Win(2), Win(1)]).is_none());
    }

    #[test]
    fn pointer_stays_in_its_section_in_rtl_and_vertical_bars() {
        let mut layout = BarLayout::default();
        let a = Rect::new(0, 0, 100, 30);
        let now = Instant::now();
        for vertical in [false, true] {
            let mut slide = Slide {
                gid: 1,
                slots: vec![],
                start: now,
                grip: Some((Win(3), 5)),
                vertical,
                pinned: 1,
                releasing: false,
            };
            layout.tabs = (0..3)
                .map(|i| (i, if vertical { a.offset(0, i as i32 * 30) } else { a.offset(200 - i as i32 * 100, 0) }))
                .collect();
            slide.retarget(&layout, &[Win(1), Win(2), Win(3)], now);
            slide.follow(if vertical { -10 } else { 400 });
            assert_eq!(slide.slots[2].from, layout.tabs[1].1);
        }
    }
}
