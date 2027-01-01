//! Spaces: the virtual desktops of Windows. A group lives on one of them, with all its windows.
//!
//! What is on screen comes from the registry ([`Layout`]) and from the cloaked state of the windows. Everything else is
//! asked to the helper process, **from another thread**: tabs keep working while Explorer is slow, or does not answer.
//!
//! Activating a window of another desktop makes Windows go there. So nothing here activates a cloaked window, unless the
//! user asked to go to it.

use super::*;
use crate::model::app_id::AppId;
use crate::platform::identity::Failure;
use crate::spaces;
use errand::Errand;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// The desktops changed.
pub(super) const CHANGED: u32 = WM_APP + 20;
/// The helper answered: see [`REPLIES`].
pub(super) const REPLY: u32 = WM_APP + 21;
/// Wait for the end of a burst of events: Windows moves the windows of a desktop one by one.
const BURST_MS: u32 = 250;

/// Answer of the helper process. `None`: it failed, crashed or took too long.
#[derive(Debug)]
pub(super) enum Reply {
    Located(Option<Vec<(Win, u128)>>),
    /// Everything is known to start moving a group: where its windows are, and the desktop to go to.
    Ready {
        gid: u32,
        at: Option<Vec<(Win, u128)>>,
        to: Option<u128>,
        fresh: bool,
    },
    /// Where the windows of a group are after the move to `to`.
    Moved {
        gid: u32,
        to: u128,
        at: Option<Vec<(Win, u128)>>,
    },
    Switched(u128, bool),
    /// New desktop, and whether it is now on screen.
    Created(Option<u128>, bool),
    Renamed(bool),
    /// The desktop itself is shown, or shows its windows again.
    Desktop(bool),
    /// New desktop, asked for in Mission Control: the user stays where they are.
    Added(Option<u128>),
    Removed(bool),
    /// Where the windows outside any group are.
    Placed(Option<Vec<(Win, u128)>>),
    /// One window is about to move, then is there or not, then is back or not.
    Lifted(Errand),
    Landed(Errand, bool),
    Returned(Errand, bool),
    /// The windows of a failed move were sent back to where they were: all of them, or not.
    Back(u32, Travel, bool),
    /// Where the windows outside any group are, to save or restore a workspace.
    Surveyed(profiles::Need, Option<Vec<(Win, u128)>>),
    /// Space created for a room of a workspace.
    Made(usize, Option<u128>),
    /// A group of a workspace misses this application, which was started, or not.
    Started(usize, usize, Result<(), Failure>),
    /// Program chosen by the user, to open in this group.
    Program(u32, Option<PathBuf>),
    /// Icon file chosen by the user for the group with this key, already copied, or why it cannot be used.
    Picture(u64, Option<Result<u64, &'static str>>),
    /// The application started for a group, and whether Windows accepted.
    Opened(AppId, Result<(), Failure>),
    /// Windows of the Space where a rule sends a new window, which joins a group of this name.
    Neighbours {
        win: Win,
        space: u128,
        near: Vec<Win>,
        name: String,
    },
    /// File chosen by the user, to export this workspace or to import one.
    Picked(Option<String>, Option<PathBuf>),
    Theme(themes::Transfer),
}

static REPLIES: Mutex<VecDeque<Reply>> = Mutex::new(VecDeque::new());
/// Requests whose answer is not in [`REPLIES`] yet.
static PENDING: AtomicUsize = AtomicUsize::new(0);
/// Longest wait for them at the end: a little more than one helper that does not answer.
const LAST_WAIT: Duration = Duration::from_secs(3);

pub(super) fn next_reply() -> Option<Reply> {
    REPLIES.lock().unwrap_or_else(PoisonError::into_inner).pop_front()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Destination {
    Known(u128),
    /// Created for the occasion, with this name, or none.
    New(String),
}

/// Group on its way to another desktop. The journal knows where each window was.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Travel {
    to: u128,
    /// Created for this move: removed if the move fails.
    fresh: bool,
    from: Vec<(Win, u128)>,
}

/// On a precise desktop, neither unknown nor shown on all of them.
pub(super) fn precise(d: u128) -> bool {
    d != 0 && !spaces::everywhere(d)
}

fn located(wins: Vec<Win>) -> Option<Vec<(Win, u128)>> {
    let at = Helper::locate(&wins)?;
    Some(wins.into_iter().zip(at).collect())
}

impl App {
    /// Runs `work` in another thread, then handles its answer here.
    pub(super) fn ask(&self, work: impl FnOnce() -> Reply + Send + 'static) {
        let to = self.control;
        PENDING.fetch_add(1, Ordering::AcqRel);
        std::thread::spawn(move || {
            let r = work();
            REPLIES.lock().unwrap_or_else(PoisonError::into_inner).push_back(r);
            PENDING.fetch_sub(1, Ordering::AcqRel);
            // SAFETY: message without pointer.
            unsafe { PostMessageW(to.hwnd(), REPLY, 0, 0) };
        });
    }

    /// Before the end: waits for the moves under way, so that none takes a window away after its return, and gives the
    /// journal the desktop that one of them may just have created.
    pub(super) fn end_moves(&mut self) {
        let began = Instant::now();
        while PENDING.load(Ordering::Acquire) > 0 && began.elapsed() < LAST_WAIT {
            std::thread::sleep(Duration::from_millis(5));
        }
        while let Some(r) = next_reply() {
            match r {
                Reply::Ready { to: Some(id), fresh: true, .. } => self.journal.desktops.push(id),
                Reply::Lifted(e) => self.journal.desktops.extend(e.made()),
                _ => {}
            }
        }
    }

    /// Desktop on screen, 0 if unknown.
    pub(super) fn here(&self) -> u128 {
        self.layout.as_ref().map_or(0, Layout::current)
    }

    /// True if both groups can be shown together. A doubt does not forbid anything: a mistake is repaired afterwards.
    pub(super) fn same_space(&self, a: usize, b: usize) -> bool {
        let (a, b) = (self.groups[a].space, self.groups[b].space);
        a == b || a == 0 || b == 0
    }

    pub(super) fn on_desktops(&mut self) {
        let label = |l: &Option<Layout>| l.as_ref().and_then(|l| l.label(l.current()));
        let before = label(&self.layout);
        self.layout = Layout::read();
        if label(&self.layout) != before {
            // The icon near the clock says where we are.
            self.tray(NIM_MODIFY);
        }
        self.watch_spaces();
    }

    /// Checks, once the present burst of events is over, that each group is where it should be.
    pub(super) fn watch_spaces(&self) {
        self.arm_shared(Shared::Space, BURST_MS);
    }

    pub(super) fn check_spaces(&mut self) {
        self.layout = Layout::read();
        let Some(l) = &self.layout else { return };
        let odd = |g: &&Group| {
            let here = g.space == l.current();
            l.position(g.space).is_none() || g.tabs.items().iter().any(|w| w.cloaked() == here)
        };
        let wins: Vec<Win> = self
            .groups
            .iter()
            .filter(|g| g.travel.is_none())
            .filter(odd)
            .flat_map(|g| g.tabs.items())
            .copied()
            .collect();
        if !wins.is_empty() {
            self.ask(move || Reply::Located(located(wins)));
        }
        // The name of a desktop may have changed.
        self.save_session();
        self.refresh_overview();
    }

    /// The windows were moved without TabSpace: from the Task View, by another program, or by the removal of a desktop.
    fn settle_spaces(&mut self, places: &HashMap<Win, u128>) {
        let mut strays = Vec::new();
        for gr in self.groups.iter_mut().filter(|g| g.travel.is_none()) {
            let Some(at) = gr.tabs.items().iter().map(|w| places.get(w).copied()).collect::<Option<Vec<u128>>>() else {
                continue;
            };
            let lead = at[gr.tabs.active_index()];
            let votes = |d: u128| at.iter().filter(|&&o| o == d).count();
            let home = if precise(gr.space) && at.contains(&gr.space) {
                // Those that stayed keep the group. The others were taken away from it.
                Some(gr.space)
            } else {
                at.iter().copied().filter(|&d| precise(d)).max_by_key(|&d| (votes(d), d == lead))
            };
            gr.space = home.unwrap_or(0);
            if let Some(home) = home {
                strays.extend(gr.tabs.items().iter().copied().zip(at).filter(|s| s.1 != 0 && s.1 != home).map(|s| s.0));
            }
        }
        for w in strays {
            self.part(w, Why::Elsewhere);
        }
        for g in 0..self.groups.len() {
            let gr = &self.groups[g];
            let shown = !gr.minimized && !gr.fullscreen && !gr.away && !gr.tabs.active().cloaked();
            if gr.bar_shown != shown {
                self.show_bar(g, shown);
            }
        }
        self.save_session();
    }

    // --- Moving a group -----------------------------------------------------------------------

    /// True while the group is being moved, on screen or between desktops.
    pub(super) fn is_busy(&self, g: usize) -> bool {
        let gr = &self.groups[g];
        gr.travel.is_some() || gr.interactive || gr.landing.is_some()
    }

    /// Moves a whole group to another desktop, without going there.
    ///
    /// Three steps, each with the windows in a known place: the journal learns where they are, they move, then where they
    /// ended is checked. If one of them did not follow, all come back.
    pub(super) fn send_to_space(&mut self, g: usize, to: Destination) {
        let gr = &self.groups[g];
        if self.is_busy(g) || !self.spaces_ok || matches!(to, Destination::Known(d) if d == gr.space) {
            return;
        }
        let (gid, wins) = (gr.id, gr.tabs.items().to_vec());
        self.come_out(wins[0]);
        self.groups[g].travel = Some(Travel { to: 0, fresh: false, from: Vec::new() });
        self.ask(move || {
            let at = located(wins);
            let movable = at.as_ref().is_some_and(|a| a.iter().any(|x| precise(x.1)));
            let (to, fresh) = match to {
                Destination::Known(d) => (Some(d), false),
                Destination::New(name) if movable => (Helper::create(&name), true),
                Destination::New(_) => (Some(0), false),
            };
            Reply::Ready { gid, at, to, fresh }
        });
    }

    fn start_travel(&mut self, gid: u32, at: Option<Vec<(Win, u128)>>, to: Option<u128>, fresh: bool) {
        let g = self.index(gid);
        if let Some(g) = g {
            self.groups[g].travel = None;
        }
        let (Some(from), Some(to)) = (at, to) else { return self.spaces_failed("preparing the move of a group") };
        let give_up = || {
            if fresh {
                std::thread::spawn(move || Helper::remove(&[to], 0));
            }
        };
        let Some(g) = g else { return give_up() };
        if !from.iter().any(|x| precise(x.1)) {
            return self.say_why(tr!("spaces.group-on-all"));
        }
        for &(w, d) in from.iter().filter(|x| precise(x.1)) {
            if let Some(e) = self.journal.entries.iter_mut().find(|e| e.win == w && e.desktop == 0) {
                e.desktop = d;
            }
        }
        if fresh {
            self.journal.desktops.push(to);
        }
        let travel = Travel { to, fresh, from };
        if travel.from.iter().all(|x| x.1 == to) {
            self.forget_travel(&travel);
            self.groups[g].space = to;
            return;
        }
        if self.journal.save(&journal_path()).is_err() {
            // Without the journal, nothing would guarantee the return of the windows.
            self.forget_travel(&travel);
            give_up();
            return self.say_why(tr!("recovery.journal-refused-group-stays"));
        }
        // Leaving, the visible window goes last: those behind it never show. Coming, it goes first, for the same reason.
        let shown = self.groups[g].shown();
        let coming = to == self.here();
        let mut moves: Vec<(Win, u128)> = travel.from.iter().filter(|x| precise(x.1)).map(|x| (x.0, to)).collect();
        moves.sort_by_key(|m| shown.contains(&m.0) != coming);
        self.groups[g].travel = Some(travel);
        self.ask(move || {
            let mut left = moves.clone();
            let mut at = None;
            // A second try: a window may be closing, or Explorer busy.
            for _ in 0..2 {
                Helper::send(&left);
                at = located(moves.iter().map(|m| m.0).collect());
                let Some(at) = &at else { break };
                left = at.iter().filter(|x| x.0.exists() && precise(x.1) && x.1 != to).map(|x| (x.0, to)).collect();
                if left.is_empty() {
                    break;
                }
            }
            Reply::Moved { gid, to, at }
        });
    }

    fn end_travel(&mut self, gid: u32, to: u128, at: Option<&[(Win, u128)]>) {
        let g = self.index(gid);
        let Some(t) = g.and_then(|g| self.groups[g].travel.take()) else {
            // The group was dissolved meanwhile: its windows live where they are.
            self.journal.desktops.retain(|&d| d != to);
            return self.save_journal();
        };
        let there = |&(w, d): &(Win, u128)| d == t.to || spaces::everywhere(d) || !w.visible();
        if at.is_some_and(|at| at.iter().all(there)) {
            self.forget_travel(&t);
            self.save_journal();
            if let Some(g) = g {
                self.groups[g].space = t.to;
                self.diary.note(&format!("group {gid} moved to another desktop"));
            }
            self.save_session();
            self.watch_spaces();
            // In Mission Control, the user is arranging: they go nowhere before they say so.
            if self.is_restoring() {
                return;
            }
            if self.settings.follow && t.to != self.here() && self.overview.is_none() {
                return self.go_to_space(t.to);
            }
            return self.refocus();
        }
        self.diary.note(&format!("group {gid}: the move to another desktop failed, coming back"));
        if at.is_none() {
            self.spaces_failed("moving a group");
        }
        if let Some(g) = g {
            // Still on its way, for whoever looks at where its windows are.
            self.groups[g].travel = Some(t.clone());
        }
        self.ask(move || {
            let back: Vec<(Win, u128)> = t.from.iter().copied().filter(|x| x.0.exists() && precise(x.1)).collect();
            let mut ok = Helper::send(&back);
            if t.fresh {
                // Windows brings back by itself whatever would still be there.
                ok &= Helper::remove(&[t.to], back.first().map_or(0, |b| b.1));
            }
            Reply::Back(gid, t, ok)
        });
    }

    /// The windows of this move are where they must be: the journal has nothing left to undo.
    fn forget_travel(&mut self, t: &Travel) {
        for e in self.journal.entries.iter_mut().filter(|e| t.from.iter().any(|f| f.0 == e.win)) {
            e.desktop = 0;
        }
        self.journal.desktops.retain(|&d| d != t.to);
    }

    /// The keyboard does not stay with a window that is on another desktop.
    pub(super) fn refocus(&self) {
        let front = root_owner(win::foreground());
        if front.exists() && !front.cloaked() {
            return;
        }
        // Without any window left, the desktop itself, as when the last one is closed.
        let next =
            win::applications().into_iter().find(|w| !w.minimized() && isolation::may_touch(*w) && !self.is_away(*w));
        next.unwrap_or_else(win::shell).activate();
    }

    pub(super) fn on_reply(&mut self, r: Reply) {
        match r {
            Reply::Switched(id, ok) if self.arrive(id, ok) => {}
            Reply::Switched(id, _) if self.bound(id) => {}
            Reply::Desktop(true) => {}
            Reply::Desktop(false) => self.say_why(tr!("spaces.not-shown")),
            Reply::Added(id) => self.space_added(id),
            Reply::Surveyed(need, at) => self.surveyed(need, at),
            Reply::Picked(Some(stem), Some(path)) => self.export(&stem, &path),
            Reply::Picked(None, Some(path)) => self.import(&path),
            Reply::Picked(_, None) => {}
            Reply::Theme(t) => self.theme_transfer(t),
            Reply::Neighbours { win, space, near, name } => self.neighbours(win, space, &near, name),
            Reply::Made(room, id) => self.space_made(room, id),
            Reply::Started(job, place, done) => self.program_started(job, place, done),
            Reply::Program(gid, Some(path)) => self.program_chosen(gid, &path),
            Reply::Program(_, None) | Reply::Picture(_, None) => {}
            Reply::Picture(key, Some(chosen)) => self.picture_chosen(key, chosen),
            Reply::Opened(id, done) => self.program_opened(&id, done),
            Reply::Placed(at) => self.windows_placed(at.unwrap_or_default()),
            Reply::Removed(ok) => self.space_removed(ok),
            Reply::Lifted(e) => self.start_errand(e),
            Reply::Landed(e, there) => self.end_errand(e, there),
            Reply::Returned(e, back) => self.close_errand(e, back),
            Reply::Located(Some(at)) => self.settle_spaces(&at.into_iter().collect()),
            Reply::Located(None) => self.diary.note("virtual desktops: the place of the groups could not be checked"),
            Reply::Ready { gid, at, to, fresh } => self.start_travel(gid, at, to, fresh),
            Reply::Moved { gid, to, at } => self.end_travel(gid, to, at.as_deref()),
            Reply::Switched(_, true) | Reply::Created(Some(_), true) => self.refocus(),
            Reply::Switched(id, false) => self.go_by_a_window(id),
            Reply::Created(Some(_), false) => self.notify(tr!("spaces.new-not-shown")),
            Reply::Created(None, _) => self.spaces_failed("creating a desktop"),
            Reply::Renamed(true) => {}
            Reply::Renamed(false) => self.notify(tr!("spaces.not-renamed")),
            Reply::Back(gid, t, ok) => {
                if let Some(g) = self.index(gid) {
                    self.groups[g].travel = None;
                }
                if ok {
                    // Otherwise the journal keeps what is needed to try again at the end.
                    self.forget_travel(&t);
                    self.save_journal();
                }
                self.watch_spaces();
                self.say_why(tr!("spaces.group-not-moved"));
            }
        }
    }

    pub(super) fn spaces_failed(&mut self, step: &str) {
        self.spaces_ok = false;
        self.diary.note(&format!("virtual desktops: failure or timeout ({step}); feature disabled"));
        self.say_why(if spaces::without_explorer() {
            tr!("spaces.no-explorer")
        } else {
            tr!("spaces.no-answer-tabs-work")
        });
    }

    /// Says why nothing moved, where the user looks: Mission Control covers the screen, and Windows may show no
    /// notification at all.
    pub(super) fn say_why(&mut self, text: &str) {
        if self.overview.is_some() {
            self.overview_says(text.to_owned());
        } else if spaces::without_explorer() {
            self.say(text);
        } else {
            self.notify(text);
        }
    }
}
