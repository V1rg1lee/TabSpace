//! One window taken to another place in Mission Control: into a group, beside another window, or alone on a Space.
//!
//! On the same Space, the ordinary operations are enough. Between two Spaces, the window travels first, and the groups
//! change only once it is there. Until then it stays in its group and in the journal: wherever TabSpace stops, or if
//! Windows refuses, the window comes back.

#![forbid(unsafe_code)]

use super::*;
use crate::spaces;
use space::{Destination, Reply, Travel, precise};

/// What to do with the window once it is on the right Space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Goal {
    /// At the end of this group.
    Group(u32),
    /// A new group with this window, which keeps its place.
    With(Win),
    Alone,
}

/// Window on its way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Errand {
    win: Win,
    /// Group it was taken from. Marked as travelling, so that nothing else moves it meanwhile.
    gid: Option<u32>,
    from: u128,
    to: u128,
    /// Created for the occasion: removed if the move fails.
    fresh: bool,
    goal: Goal,
}

impl Errand {
    /// Desktop created for this errand.
    pub fn made(&self) -> Option<u128> {
        (self.fresh && self.to != 0).then_some(self.to)
    }
}

fn place_of(w: Win) -> Option<u128> {
    Helper::locate(&[w])?.first().copied()
}

impl App {
    /// Takes `w`, now on Space `on`, to `to`, then does what `goal` says there.
    pub(super) fn bring(&mut self, w: Win, on: u128, to: Destination, goal: Goal) {
        let g = self.group_of(w);
        if g.is_some_and(|g| self.is_busy(g)) || !w.exists() {
            return;
        }
        if to == Destination::Known(on) {
            return self.set_down(w, goal);
        }
        if !self.spaces_ok {
            return self.say_why(tr!("spaces.no-answer-nothing-moved"));
        }
        self.come_out(w);
        let gid = g.map(|g| self.groups[g].id);
        match g {
            Some(g) => self.groups[g].travel = Some(Travel::default()),
            // The journal learns about a window before anything happens to it.
            None if !self.admit(w) => return,
            None => {}
        }
        self.ask(move || {
            let from = place_of(w).unwrap_or(0);
            let (to, fresh) = match to {
                Destination::Known(d) => (Some(d), false),
                Destination::New(name) if precise(from) => (Helper::create(&name), true),
                Destination::New(_) => (None, false),
            };
            Reply::Lifted(Errand { win: w, gid, from, to: to.unwrap_or(0), fresh, goal })
        });
    }

    /// Everything is known: writes it down, then moves the window.
    pub(super) fn start_errand(&mut self, e: Errand) {
        let known = self.reg.get(e.win).is_some();
        let written = known && precise(e.from) && e.to != 0 && {
            if let Some(entry) = self.journal.entries.iter_mut().find(|j| j.win == e.win && j.desktop == 0) {
                entry.desktop = e.from;
            }
            if e.fresh {
                self.journal.desktops.push(e.to);
            }
            self.journal.save(&journal_path()).is_ok()
        };
        if !written {
            if e.fresh && e.to != 0 {
                std::thread::spawn(move || Helper::remove(&[e.to], 0));
            }
            self.forget_errand(&e);
            if known {
                self.say_it_stays();
            }
            return self.give_up(&e);
        }
        self.ask(move || {
            // A second try: Explorer may be busy.
            let there = (0..2).any(|_| {
                Helper::send(&[(e.win, e.to)]);
                place_of(e.win) == Some(e.to)
            });
            Reply::Landed(e, there)
        });
    }

    pub(super) fn end_errand(&mut self, e: Errand, there: bool) {
        if there || !e.win.exists() {
            self.forget_errand(&e);
            if self.reg.get(e.win).is_some() {
                self.diary.note(&format!("window {} moved to another desktop", e.win.0));
                self.set_down(e.win, e.goal);
                self.named_by_rule(e.win);
            }
            return self.watch_spaces();
        }
        self.diary.note(&format!("window {}: the move to another desktop failed, coming back", e.win.0));
        self.ask(move || {
            // Often, it never left.
            let mut ok = place_of(e.win) == Some(e.from) || Helper::send(&[(e.win, e.from)]);
            if e.fresh {
                ok &= Helper::remove(&[e.to], e.from);
            }
            Reply::Returned(e, ok)
        });
    }

    /// The window of a failed errand is back, or not.
    pub(super) fn close_errand(&mut self, e: Errand, back: bool) {
        if back {
            self.forget_errand(&e);
            self.give_up(&e);
        } else if let Some(g) = e.gid.and_then(|gid| self.index(gid)) {
            // The journal keeps what is needed to try again at the end.
            self.groups[g].travel = None;
        }
        self.watch_spaces();
        self.say_it_stays();
    }

    fn say_it_stays(&mut self) {
        self.say_why(if spaces::without_explorer() { tr!("spaces.no-explorer") } else { tr!("spaces.window-stays") });
    }

    /// The journal has nothing left to undo about this errand, and its group may move again.
    fn forget_errand(&mut self, e: &Errand) {
        if let Some(g) = e.gid.and_then(|gid| self.index(gid)) {
            self.groups[g].travel = None;
        }
        self.journal.entries.iter_mut().filter(|j| j.win == e.win).for_each(|j| j.desktop = 0);
        self.journal.desktops.retain(|&d| d != e.to);
        self.save_journal();
    }

    /// A window that was known only for the errand is let go.
    fn give_up(&mut self, e: &Errand) {
        if e.gid.is_none() && self.group_of(e.win).is_none() {
            self.release(e.win);
        }
    }

    /// The window is on the right Space: does what was asked. If the group or the other window is gone, it stays alone.
    fn set_down(&mut self, w: Win, goal: Goal) {
        let grouped = self.group_of(w);
        match goal {
            Goal::Group(gid) if self.index(gid).is_some() => match grouped {
                Some(_) => self.transfer(w, gid, usize::MAX),
                None => {
                    if let Some(g) = self.index(gid).filter(|_| self.known_or_admitted(w)) {
                        self.take_in(g, w, usize::MAX);
                        self.save_session();
                    }
                }
            },
            Goal::With(host) if host != w && host.exists() && self.group_of(host).is_none() => {
                let frame = host.visible_rect().filter(|_| !host.zoomed() && !host.minimized());
                self.regroup(&[host, w], Some(host), groups::InitialFrame::New(frame), Look::default());
            }
            _ if grouped.is_some() => self.part(w, Why::Detached),
            _ if self.reg.get(w).is_some() => self.release(w),
            _ => {}
        }
    }
}
