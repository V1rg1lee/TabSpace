//! Alt+Tab, when the user gave it to TabSpace: what becomes of each key, without any call to Windows.
//!
//! The rules are few. Alt itself always goes through, down and up, so that no program ever believes it is held. A key is
//! taken only while the switcher is there, and a key taken when it goes down is taken when it comes up. Everything else
//! goes through, and closes the switcher if it meant something else.

use crate::model::switcher::Go;

pub const TAB: u16 = 0x09;
const ENTER: u16 = 0x0d;
const ESCAPE: u16 = 0x1b;
const SPACE: u16 = 0x20;
/// Shift, Ctrl and Alt, then their left and right keys.
const ALTS: [u16; 3] = [0x12, 0xa4, 0xa5];
const SHIFTS: [u16; 3] = [0x10, 0xa0, 0xa1];

/// A key that goes down or up, with those held at that time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Press {
    pub key: u16,
    pub down: bool,
    pub alt: bool,
    pub shift: bool,
    /// Ctrl or Windows, which make another shortcut of it.
    pub other: bool,
}

/// What the switcher is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tell {
    /// Opens, on the place used before this one or on the last one.
    Open {
        back: bool,
    },
    Go(Go),
    /// Resolve physical arrows on the UI thread, outside the keyboard hook.
    Arrow(Arrow),
    /// Goes to this tab of the group, from 1.
    Tab(u8),
    /// The other Spaces too, or not.
    Everywhere,
    /// Goes to what is chosen.
    Accept,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Left,
    Right,
}

impl Arrow {
    pub(crate) fn go(self, dir: crate::model::text::Direction) -> Go {
        use crate::model::text::Direction::*;
        match (self, dir) {
            (Self::Right, Ltr) | (Self::Left, Rtl) => Go::Next,
            _ => Go::Previous,
        }
    }
}

/// What becomes of a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Fate {
    /// No other program sees it.
    pub taken: bool,
    pub tell: Option<Tell>,
}

/// Keys taken so far.
#[derive(Debug, Clone, Default)]
pub struct Watch {
    open: bool,
    /// Went down here: their way up belongs here too.
    taken: Vec<u16>,
}

/// What a key asks from the switcher, whoever reads it.
pub fn meaning(p: Press) -> Option<Tell> {
    Some(match p.key {
        TAB if p.shift => Tell::Go(Go::Previous),
        TAB => Tell::Go(Go::Next),
        0x25 | 0x27 => Tell::Arrow(if p.key == 0x27 { Arrow::Right } else { Arrow::Left }),
        0x26 => Tell::Go(Go::Up),
        0x28 => Tell::Go(Go::Down),
        0x24 => Tell::Go(Go::First),
        0x23 => Tell::Go(Go::Last),
        SPACE => Tell::Everywhere,
        ENTER => Tell::Accept,
        ESCAPE => Tell::Cancel,
        0x31..=0x39 => Tell::Tab((p.key - 0x30) as u8),
        0x61..=0x69 => Tell::Tab((p.key - 0x60) as u8),
        _ => return None,
    })
}

impl Watch {
    /// The switcher closed by itself: a click, or another window in front.
    pub fn closed(&mut self) {
        self.open = false;
    }

    /// `free`: the switcher may open now. `heard`: it answered what it was told before.
    pub fn press(&mut self, p: Press, free: impl FnOnce() -> bool, heard: bool) -> Fate {
        const PASS: Fate = Fate { taken: false, tell: None };
        if !p.down && ALTS.contains(&p.key) {
            let tell = std::mem::take(&mut self.open).then_some(Tell::Accept);
            return Fate { taken: false, tell };
        }
        if !p.down {
            let ours = self.taken.iter().position(|k| *k == p.key);
            return Fate { taken: ours.map(|i| self.taken.swap_remove(i)).is_some(), tell: None };
        }
        if ALTS.contains(&p.key) || SHIFTS.contains(&p.key) {
            return PASS;
        }
        let tell = if self.open {
            if !p.alt || !heard {
                // Alt came up without being seen, or TabSpace is stuck: Windows takes over.
                self.open = false;
                self.taken.retain(|k| *k != p.key);
                return Fate { taken: false, tell: Some(Tell::Cancel) };
            }
            meaning(p).filter(|_| !p.other)
        } else {
            let wanted = p.key == TAB && p.alt && !p.other && heard;
            (wanted && free()).then_some(Tell::Open { back: p.shift })
        };
        let Some(tell) = tell else {
            self.taken.retain(|k| *k != p.key);
            let left = std::mem::take(&mut self.open).then_some(Tell::Cancel);
            return Fate { taken: false, tell: left };
        };
        self.open = !matches!(tell, Tell::Accept | Tell::Cancel | Tell::Tab(_));
        if !self.taken.contains(&p.key) {
            self.taken.push(p.key);
        }
        Fate { taken: true, tell: Some(tell) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALT: u16 = 0xa4;
    const F4: u16 = 0x73;

    fn down(key: u16) -> Press {
        Press { key, down: true, alt: true, ..Press::default() }
    }
    fn up(key: u16) -> Press {
        Press { key, alt: true, ..Press::default() }
    }
    fn shift(p: Press) -> Press {
        Press { shift: true, ..p }
    }

    /// Fates of these keys, with a switcher that may open and answers.
    fn play(keys: &[Press]) -> Vec<(bool, Option<Tell>)> {
        let mut w = Watch::default();
        keys.iter().map(|p| w.press(*p, || true, true)).map(|f| (f.taken, f.tell)).collect()
    }

    #[test]
    fn a_whole_alt_tab_takes_tab_and_leaves_alt() {
        let got = play(&[down(ALT), down(TAB), up(TAB), shift(down(TAB)), up(TAB), up(ALT)]);
        let want = [
            (false, None),
            (true, Some(Tell::Open { back: false })),
            (true, None),
            (true, Some(Tell::Go(Go::Previous))),
            (true, None),
            (false, Some(Tell::Accept)),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn a_key_taken_on_its_way_down_is_taken_on_its_way_up_even_after_the_end() {
        let got = play(&[down(TAB), up(ALT), Press { alt: false, ..up(TAB) }, up(TAB)]);
        assert_eq!(got[1..], [(false, Some(Tell::Accept)), (true, None), (false, None)]);
        let got = play(&[down(TAB), down(ESCAPE), up(ESCAPE), up(TAB), up(ALT)]);
        assert_eq!(got[1..], [(true, Some(Tell::Cancel)), (true, None), (true, None), (false, None)]);
    }

    #[test]
    fn other_shortcuts_are_left_alone() {
        let ctrl = Press { other: true, ..down(TAB) };
        let no_alt = Press { alt: false, ..down(TAB) };
        assert_eq!(play(&[ctrl, no_alt, down(F4), down(ESCAPE), down(SPACE)]), [(false, None); 5]);
        let mut w = Watch::default();
        assert_eq!(w.press(down(TAB), || false, true), Fate::default(), "a game is in front");
    }

    #[test]
    fn any_other_key_closes_the_switcher_and_goes_through() {
        let got = play(&[down(TAB), down(F4), up(F4), up(TAB), up(ALT)]);
        assert_eq!(got[1..], [(false, Some(Tell::Cancel)), (false, None), (true, None), (false, None)]);
        let ctrl = Press { other: true, ..down(TAB) };
        assert_eq!(play(&[down(TAB), ctrl])[1], (false, Some(Tell::Cancel)));
    }

    #[test]
    fn windows_takes_over_when_the_switcher_does_not_answer_or_alt_is_lost() {
        let mut w = Watch::default();
        assert!(w.press(down(TAB), || true, true).taken);
        assert_eq!(w.press(down(TAB), || true, false), Fate { taken: false, tell: Some(Tell::Cancel) });
        assert_eq!(w.press(down(TAB), || true, false), Fate::default(), "and it does not open again");
        assert!(!w.press(up(TAB), || true, true).taken, "what goes down for Windows comes up for Windows");
        // The computer was locked meanwhile: Alt came up on another desktop.
        let mut w = Watch::default();
        assert!(w.press(down(TAB), || true, true).taken);
        let typed = Press { alt: false, ..down(0x41) };
        assert_eq!(w.press(typed, || true, true), Fate { taken: false, tell: Some(Tell::Cancel) });
        assert_eq!(w.press(typed, || true, true), Fate::default());
    }

    #[test]
    fn a_click_on_the_switcher_ends_it() {
        let mut w = Watch::default();
        assert!(w.press(down(TAB), || true, true).taken);
        w.closed();
        assert_eq!(w.press(up(ALT), || true, true), Fate::default());
        assert!(w.press(up(TAB), || true, true).taken);
    }

    #[test]
    fn rtl_reverses_arrows_but_preserves_tab_and_number_order() {
        use crate::model::text::Direction::*;
        let resolve = |p, dir| match meaning(p).unwrap() {
            Tell::Arrow(a) => Tell::Go(a.go(dir)),
            other => other,
        };
        for (key, ltr, rtl) in [
            (0x25, Go::Previous, Go::Next),
            (0x27, Go::Next, Go::Previous),
            (TAB, Go::Next, Go::Next),
            (0x28, Go::Down, Go::Down),
        ] {
            let t = down(key);
            assert_eq!(resolve(t, Ltr), Tell::Go(ltr));
            assert_eq!(resolve(t, Rtl), Tell::Go(rtl));
        }
        assert_eq!(resolve(shift(down(TAB)), Rtl), Tell::Go(Go::Previous));
        assert_eq!(resolve(down(0x33), Rtl), Tell::Tab(3));
    }

    #[test]
    fn a_digit_goes_to_a_tab_and_arrows_move() {
        let got = play(&[down(TAB), down(0x28), down(0x27), down(0x33)]);
        let tells: Vec<Option<Tell>> = got.iter().map(|g| g.1).collect();
        let want = [Tell::Open { back: false }, Tell::Go(Go::Down), Tell::Arrow(Arrow::Right), Tell::Tab(3)];
        assert_eq!(tells, want.map(Some));
        assert!(got.iter().all(|g| g.0));
    }

    /// Whatever the keys, none stays taken for ever and Alt is never taken.
    #[test]
    fn no_sequence_ever_takes_alt_or_keeps_a_key() {
        let keys = [ALT, TAB, ESCAPE, F4, 0x28, 0x31, 0xa0];
        let mut seed = 7u32;
        let mut w = Watch::default();
        for _ in 0..20_000 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let bit = |n: u32| seed >> n & 1 == 1;
            let key = keys[(seed >> 16) as usize % keys.len()];
            let p = Press { key, down: bit(8), alt: bit(9), shift: bit(10), other: bit(11) && bit(12) };
            let f = w.press(p, || bit(13), bit(14) || bit(15));
            assert!(key != ALT || !f.taken, "Alt taken");
            assert!(w.taken.len() <= keys.len());
        }
        for k in keys {
            w.press(up(k), || true, true);
        }
        assert!(w.taken.is_empty() && !w.open, "everything was given back");
    }
}
