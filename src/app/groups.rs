//! Life of the groups: joining, leaving, dissolution, end of the program.

use super::*;
use crate::model::stack::Stack;
use crate::platform::window::Identity;
use crate::recovery::journal::{Entry, Show};
use registry::Presence;

/// A saved workspace, a session or an explicit drop already has a size.
#[derive(Clone, Copy)]
pub(super) enum InitialFrame {
    New(Option<Rect>),
    Placed(Rect, bool),
}
impl InitialFrame {
    fn rect(self) -> Option<Rect> {
        match self {
            Self::New(r) => r,
            Self::Placed(r, _) => Some(r),
        }
    }
    fn maximized(self, default: bool) -> bool {
        match self {
            Self::New(_) => default,
            Self::Placed(_, max) => max,
        }
    }
}

/// Keep native ownership separate from the size of the group. The restore
/// rectangle is always in visible screen pixels, without the bar.
pub(super) fn geometry(normal: Rect, edge: Edge, work: Rect, maximize: bool) -> (Rect, Option<Maximized>) {
    let before = edge.fit(normal, work);
    if maximize { (edge.inner(work), Some(Maximized { before, owner: None })) } else { (before, None) }
}

#[test]
fn saved_placement_overrides_defaults_and_round_trips_on_both_monitors() {
    let normal = Rect::new(100, 120, 810, 620);
    for default in [true, false] {
        for host in [None, Some(normal)] {
            assert_eq!(InitialFrame::New(host).maximized(default), default);
        }
        for saved in [true, false] {
            assert_eq!(InitialFrame::Placed(normal, saved).maximized(default), saved);
        }
    }
    for (work, dpi) in
        [(Rect::new(0, 0, 1920, 1080), 96), (Rect::new(0, 0, 1920, 1040), 96), (Rect::new(-2560, -240, 0, 1160), 144)]
    {
        for side in [Side::Top, Side::Bottom, Side::Left, Side::Right] {
            let edge = Stance { side, ..Default::default() }.edge(dpi);
            let original = normal.offset(work.l, work.t);
            let mut r = original;
            for _ in 0..5 {
                let (full, state) = geometry(r, edge, work, true);
                assert_eq!(edge.outer(full), work);
                let state = state.unwrap();
                assert!(state.owner.is_none());
                r = geometry(state.before, edge, work, false).0;
                assert_eq!(r, original);
            }
        }
    }
}

/// Brings together what has the same key, in the order of the first of each: nothing else moves.
fn side_by_side<T: Copy, K: PartialEq>(all: &[T], key: impl Fn(T) -> K) -> Vec<T> {
    let mut kinds: Vec<(K, Vec<T>)> = Vec::new();
    for &one in all {
        let k = key(one);
        match kinds.iter_mut().find(|o| o.0 == k) {
            Some(same) => same.1.push(one),
            None => kinds.push((k, vec![one])),
        }
    }
    kinds.into_iter().flat_map(|k| k.1).collect()
}

#[test]
fn the_windows_of_an_application_stand_side_by_side_without_any_other_change() {
    let by_letter = |all: &[&'static str]| side_by_side(all, |w| w.as_bytes()[0]);
    assert_eq!(by_letter(&["w1", "e1", "w2", "n1", "e2"]), ["w1", "w2", "e1", "e2", "n1"]);
    assert_eq!(by_letter(&["w2", "w1"]), ["w2", "w1"], "the choice of the user is kept inside an application");
    assert!(by_letter(&[]).is_empty());
}

/// Number of windows outside any group whose name is remembered.
const KEPT: usize = 64;

/// Why a window cannot join a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refusal {
    Gone,
    /// TabSpace window, or control inside another window.
    NotAWindow,
    AlreadyGrouped,
    Elevated,
    Excluded,
    /// Window of the user, in a test.
    NotForTests,
    /// The recovery journal could not be written: nothing may be changed.
    NoJournal,
}

impl Refusal {
    fn message(self) -> Option<&'static str> {
        match self {
            Self::Elevated => Some(tr!("windows.is-administrator")),
            Self::Excluded => Some(tr!("windows.is-excluded")),
            Self::NoJournal => Some(tr!("recovery.journal-refused-nothing-changed")),
            Self::Gone | Self::NotAWindow | Self::AlreadyGrouped | Self::NotForTests => None,
        }
    }
}

/// Why a window leaves its group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Why {
    Destroyed,
    /// Hidden by its application, often to the notification area.
    Hidden,
    Detached,
    Dissolved,
    Excluded,
    /// Taken to another virtual desktop than its group, or shown on all of them.
    Elsewhere,
}

impl App {
    /// Looks at a window that may join a group. It changes in nothing, but comes back if it was away with its Space.
    fn examine(&mut self, w: Win) -> Result<(Member, Entry), Refusal> {
        if self.reg.get(w).is_some() {
            return Err(Refusal::AlreadyGrouped);
        }
        if !w.is_top_level() || w.owner_ids().0 == std::process::id() {
            return Err(Refusal::NotAWindow);
        }
        if !isolation::may_touch(w) {
            return Err(Refusal::NotForTests);
        }
        let mut member = Member::read(Identity::of(w).ok_or(Refusal::Gone)?);
        if let Some(i) = self.kept.iter().position(|k| k.0 == member.id) {
            (member.name, member.tint) = self.kept.remove(i).map(|k| (k.1.name, k.1.tint)).unwrap_or_default();
        }
        if self.settings.excludes(&member.exe) {
            return Err(Refusal::Excluded);
        }
        if win::is_elevated(member.id.pid) {
            return Err(Refusal::Elevated);
        }
        // Away with its Space, it is not where it says.
        let entry = self.claim(w).or_else(|| w.snapshot()).ok_or(Refusal::Gone)?;
        Ok((member, entry))
    }

    /// Prepares windows to join a group. The journal is written before any change, once for all of them: it waits for the
    /// disk, and so does the user.
    fn adopt(&mut self, new: Vec<(Member, Entry)>) -> Result<(), Refusal> {
        if new.is_empty() {
            return Ok(());
        }
        let others = |j: &Journal| j.entries.iter().filter(|e| new.iter().all(|n| n.1.win != e.win)).copied().collect();
        self.journal.entries = others(&self.journal);
        self.journal.entries.extend(new.iter().map(|n| n.1));
        if let Err(e) = self.journal.save(&journal_path()) {
            self.journal.entries = others(&self.journal);
            self.diary.note(&format!("recovery journal cannot be written: {e}"));
            return Err(Refusal::NoJournal);
        }
        for (member, entry) in new {
            self.diary.note(&format!("joined: {} ({:?}, {:?})", member.label(), entry.show, entry.rect));
            self.reg.enter(member);
        }
        Ok(())
    }

    fn refuse(&self, w: Win, why: Refusal) {
        self.diary.note(&format!("refused: window {} ({why:?})", w.0));
        if let Some(text) = why.message() {
            self.notify(text);
        }
    }

    pub(super) fn admit(&mut self, w: Win) -> bool {
        let r = self.examine(w).and_then(|new| self.adopt(vec![new]));
        if let Err(why) = r {
            self.refuse(w, why);
        }
        r.is_ok()
    }

    /// True if a group may take this window, without trying.
    pub(super) fn welcomes(&self, w: Win) -> bool {
        let pid = w.owner_ids().0;
        isolation::may_touch(w)
            && win::process_path(pid).is_some_and(|exe| !self.settings.excludes(&exe))
            && !win::is_elevated(pid)
    }

    pub(super) fn known_or_admitted(&mut self, w: Win) -> bool {
        self.reg.get(w).is_some() || self.admit(w)
    }

    /// Those of these windows that are known, or may join a group and are prepared for it.
    fn all_known_or_admitted(&mut self, wins: &[Win]) -> Vec<Win> {
        let (mut taken, mut new): (Vec<Win>, Vec<(Member, Entry)>) = (Vec::new(), Vec::new());
        for &w in wins {
            if self.reg.get(w).is_some() {
                taken.push(w);
            } else if !taken.contains(&w) {
                match self.examine(w) {
                    Ok(one) => {
                        new.push(one);
                        taken.push(w);
                    }
                    Err(why) => self.refuse(w, why),
                }
            }
        }
        if let Err(why) = self.adopt(new) {
            taken.retain(|&w| self.reg.get(w).is_some());
            self.notify(why.message().unwrap_or_default());
        }
        taken
    }

    /// Number for a new group, that no other had: the time, and the count of the groups.
    fn new_key(&self) -> u64 {
        let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos() as u64);
        (now ^ u64::from(self.next_id)).max(1)
    }

    /// Name of a group for the user: its own, or that of its applications.
    pub(super) fn label(&self, g: usize) -> String {
        let gr = &self.groups[g];
        if !gr.name.is_empty() {
            return gr.name.clone();
        }
        let mut apps: Vec<&str> = Vec::new();
        for m in gr.tabs.items().iter().filter_map(|&w| self.reg.get(w)) {
            if !apps.contains(&stem(&m.exe)) {
                apps.push(stem(&m.exe));
            }
        }
        match apps.len() {
            0..=2 => apps.join(", "),
            n => tr!("groups.applications-and-more", applications = apps[..2].join(", "), count = n - 2),
        }
    }

    /// Forgets a window: hooks, icon and journal entry.
    pub(super) fn release(&mut self, w: Win) {
        if self.card.as_ref().is_some_and(|c| c.about() == w) {
            self.card = None;
        }
        self.auto.settle(w);
        self.lower(w);
        self.selected.retain(|o| o != w);
        // Taken into another group, it finds its name again.
        if let Some(m) = self.reg.remove(w)
            && !m.marks().is_plain()
        {
            if self.kept.len() == KEPT {
                self.kept.pop_front();
            }
            // It is back at the size it has by then.
            self.kept.push_back((m.id, Marks { size: None, ..m.marks() }));
        }
        self.journal.entries.retain(|e| e.win != w);
        self.save_journal();
    }

    /// Writes the files once at the end of `work`, which changes several windows: each writing waits for the disk.
    ///
    /// Only for windows that go away. Until the end, the journal still has them: after a crash, they would be put where
    /// they already are.
    pub(super) fn at_once(&mut self, work: impl FnOnce(&mut Self)) {
        self.late.depth += 1;
        work(self);
        self.late.depth -= 1;
        if self.late.depth > 0 {
            return;
        }
        // First the groups: it may write the journal too.
        if mem::take(&mut self.late.session) {
            self.save_session();
        }
        if self.late.journal.get() {
            self.save_journal();
        }
    }

    pub(super) fn save_journal(&self) {
        self.late.journal.set(self.late.depth > 0);
        if self.late.depth > 0 {
            return;
        }
        // A failure leaves entries in excess, without danger: they are checked before use.
        if let Err(e) = self.journal.save(&journal_path()) {
            self.diary.note(&format!("recovery journal cannot be updated: {e}"));
        }
    }

    pub(super) fn create(&mut self, wins: &[Win]) {
        let wins = if self.settings.sort_new {
            side_by_side(wins, |w| win::process_path(w.owner_ids().0).map(|p| p.to_lowercase()))
        } else {
            wins.to_vec()
        };
        if self.regroup(&wins, None, InitialFrame::New(None), Look::default()).is_some() {
            self.tell(Tip::Group);
        }
    }

    /// Creates a group of at least two windows. `frame`, `active` and `look` may come from a remembered group.
    pub(super) fn form(&mut self, wins: &[Win], active: Option<Win>, frame: InitialFrame, look: Look) -> Option<u32> {
        let taken = self.all_known_or_admitted(wins);
        let mut tabs = match Tabs::new(&taken) {
            Some(t) if t.len() > 1 => t,
            _ => {
                taken.iter().for_each(|&w| self.release(w));
                return None;
            }
        };
        if let Some(a) = active {
            tabs.activate(a);
        }
        let maximize = frame.maximized(self.settings.maximize_new);
        let placed = matches!(frame, InitialFrame::Placed(..));
        let frame = frame.rect().unwrap_or_else(|| {
            taken
                .iter()
                .find(|w| !w.minimized() && !w.zoomed() && !w.fullscreen())
                .and_then(|w| w.visible_rect())
                .unwrap_or_else(|| {
                    let m = Monitor::at_rect(tabs.active().rect().unwrap_or_default());
                    let (dx, dy) = (m.work.w() / 8, m.work.h() / 8);
                    Rect::new(m.work.l + dx, m.work.t + dy, m.work.r - dx, m.work.b - dy)
                })
        });
        let m = Monitor::at_rect(frame);
        let id = self.next_id;
        self.next_id += 1;
        let stance = self.settings.stance(&look);
        let (frame, maximized) = geometry(frame, stance.edge(m.dpi), m.work, maximize);
        let bar = create_window("TabSpaceBar", WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
        dropping::watch(bar);
        self.groups.push(Group {
            id,
            key: self.new_key(),
            name: String::new(),
            look,
            stance,
            group_close: self.settings.group_close,
            out: false,
            away: false,
            returning: false,
            space: if tabs.active().cloaked() { 0 } else { self.here() },
            travel: None,
            tabs,
            split: None,
            dividers: Vec::new(),
            grip: None,
            first: 0,
            bar,
            canvas: None,
            drawn: None,
            editing_width: None,
            editing_stack: None,
            frame,
            fitted: None,
            snapped: None,
            settled: frame,
            maximized,
            unzooming: None,
            settling: false,
            adapting: false,
            activation: None,
            zoom_focus: None,
            minimized: false,
            fullscreen: false,
            interactive: false,
            following: false,
            parked: None,
            landing: None,
            landed: None,
            docked: None,
            regains: None,
            froze: None,
            watch: None,
            bar_shown: false,
            tries: 0,
            hover: None,
            spoken: String::new(),
            mark: None,
        });
        let g = self.groups.len() - 1;
        if placed && self.settings.own_sizes {
            // Remembered with the tab that was shown in it.
            self.take_size(g, maximized.map_or(frame, |m| m.before));
        }
        self.diary.note(&format!("group {id} created with {} windows", self.groups[g].tabs.len()));
        let lead = self.groups[g].tabs.active();
        if !lead.cloaked() && self.overview.is_none() && !self.is_restoring() {
            lead.activate();
        }
        // The bar first: the inactive windows are stacked under it. Still hidden, it can be behind every other
        // application, and would take them there.
        self.show_bar(g, true);
        self.level(g);
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
        // Its windows may come from several desktops.
        self.watch_spaces();
        Some(id)
    }

    /// Adds a window at the end of a group.
    pub(super) fn join(&mut self, g: usize, w: Win) {
        self.join_at(g, w, usize::MAX);
    }

    pub(super) fn join_at(&mut self, g: usize, w: Win, at: usize) {
        if self.admit(w) {
            self.take_in(g, w, at);
            self.save_session();
        }
    }

    /// Gives a known window, in no group, the place `at` in a group, and shows it.
    pub(super) fn take_in(&mut self, g: usize, w: Win, at: usize) {
        self.groups[g].tabs.insert(w, at);
        self.level(g);
        self.settle_in(g, w);
    }

    /// Shows a window that has just been given a place in a group.
    fn settle_in(&mut self, g: usize, w: Win) {
        if w.zoomed() {
            // Its own maximized state does not decide for the group.
            self.groups[g].unzooming = Some(w);
        }
        // Mission Control keeps the keyboard, and activating a window of another Space would take the user there.
        // A restoration has its own order, and activates once.
        if self.overview.is_none() && !self.is_restoring() && !self.groups[g].tabs.active().cloaked() {
            self.select(g, w);
        }
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Moves a tab to another group, at gap `at`. Its original state stays in the journal all along: wherever TabSpace
    /// stops, the window comes back.
    pub(super) fn transfer(&mut self, w: Win, to: u32, at: usize) {
        self.transfer_all(&[w], to, at);
    }

    /// Moves these tabs to another group, together and in order. They stay pinned if they were. One that disappears on the
    /// way changes nothing for the others.
    /// A stack that comes as a whole stays one.
    pub(super) fn transfer_all(&mut self, wins: &[Win], to: u32, at: usize) {
        self.transfer_into(wins, to, at, None);
    }

    /// The same, into a stack of that group.
    pub(super) fn transfer_into(&mut self, wins: &[Win], to: u32, mut at: usize, stack: Option<u32>) {
        let packs = self.packs_of(wins, Some(to));
        if stack.is_none()
            && !packs.is_empty()
            && let Some(d) = self.index(to)
        {
            at = self.groups[d].tabs.outside(at);
        }
        let mut lead = None;
        for &w in wins {
            let Some(g) = self.group_of(w).filter(|&g| self.groups[g].id != to && self.index(to).is_some()) else {
                continue;
            };
            let (gid, tabs) = (self.groups[g].id, &self.groups[g].tabs);
            if tabs.len() > 1 && tabs.items().iter().all(|o| wins.contains(o)) {
                // One group may not lose all its tabs one by one: the last one would be let go.
                let n = tabs.len();
                self.merge(gid, to, at);
                at = at.saturating_add(n);
                continue;
            }
            let pinned = tabs.is_pinned(w);
            if lead.is_none() || tabs.active() == w {
                lead = Some(w);
            }
            self.diary.note(&format!("moved: window {} from group {gid} to group {to}", w.0));
            self.waiting.iter_mut().filter(|a| a.gid == Some(gid)).for_each(|a| a.remove(w.0));
            self.unlink(g, w, true);
            let Some(d) = self.index(to) else { continue };
            self.groups[d].tabs.insert(w, at);
            if pinned {
                self.groups[d].tabs.pin(w, true);
            }
            if w.zoomed() && wins.len() > 1 {
                self.reg.unzoom(w);
            }
            at = at.saturating_add(1);
        }
        if let Some(d) = self.index(to) {
            let tabs = &mut self.groups[d].tabs;
            match stack {
                Some(id) => tabs.enlist(wins, id),
                // Those of a group that came as a whole are there already.
                None => {
                    let new = |p: &&(Stack, Vec<Win>)| p.1.iter().all(|w| tabs.stack_of(*w).is_none());
                    let new: Vec<_> = packs.iter().filter(new).cloned().collect();
                    tabs.repack(&new);
                }
            }
            self.render(d);
        }
        if let Some((d, lead)) = self.index(to).zip(lead) {
            self.level(d);
            self.settle_in(d, lead);
        }
        self.save_session();
    }

    /// Stacks whose tabs are all among these windows, in any group but `to`.
    fn packs_of(&self, wins: &[Win], to: Option<u32>) -> Vec<(Stack, Vec<Win>)> {
        self.groups.iter().filter(|g| Some(g.id) != to).flat_map(|g| g.tabs.packs(wins)).collect()
    }

    /// Puts these windows, tabs of other groups or not, at the end of group `to`.
    pub(super) fn add_all(&mut self, wins: &[Win], to: u32) {
        self.transfer_all(wins, to, usize::MAX);
        for w in self.all_known_or_admitted(wins) {
            if self.group_of(w).is_none()
                && let Some(g) = self.index(to)
            {
                self.take_in(g, w, usize::MAX);
            }
        }
        self.save_session();
    }

    /// Forms a group with these tabs, `lead` in front, and `host`, a window outside any group, which keeps its place.
    pub(super) fn pair(&mut self, host: Win, tabs: &[Win], lead: Win) {
        // Refused, `host` changes nothing: the tabs stay in their group.
        if self.admit(host) {
            let frame = host.visible_rect().filter(|_| !host.zoomed());
            let all: Vec<Win> = [host].iter().chain(tabs).copied().collect();
            self.regroup(&all, Some(lead), InitialFrame::New(frame), Look::default());
        }
    }

    /// Forms a group with these windows, taken out of the groups they are in.
    pub(super) fn regroup(
        &mut self,
        wins: &[Win],
        active: Option<Win>,
        frame: InitialFrame,
        look: Look,
    ) -> Option<u32> {
        let fit = self.all_known_or_admitted(wins);
        if fit.len() < 2 {
            for w in fit.into_iter().filter(|&w| self.group_of(w).is_none()).collect::<Vec<_>>() {
                self.release(w);
            }
            return None;
        }
        // A group may not lose all its tabs one by one, as the last one would be let go: it stays, and takes the others.
        let whole = |g: &&Group| g.tabs.items().iter().all(|w| fit.contains(w));
        if let Some(gid) = self.groups.iter().find(whole).map(|g| g.id) {
            let others: Vec<Win> = fit.iter().copied().filter(|&w| self.group_of(w) != self.index(gid)).collect();
            self.add_all(&others, gid);
            let g = self.index(gid)?;
            self.groups[g].tabs.set_order(&fit);
            if let Some(f) = frame.rect() {
                self.put(g, f);
            }
            if let Some(w) = active.filter(|_| self.overview.is_none()) {
                self.select(g, w);
            }
            self.render(g);
            self.save_session();
            return Some(gid);
        }
        let (mut pinned, packs) = (Vec::new(), self.packs_of(&fit, None));
        for &w in &fit {
            if let Some(g) = self.group_of(w) {
                pinned.extend(Some(w).filter(|&w| self.groups[g].tabs.is_pinned(w)));
                let gid = self.groups[g].id;
                self.waiting.iter_mut().filter(|a| a.gid == Some(gid)).for_each(|a| a.remove(w.0));
                self.unlink(g, w, true);
            }
        }
        let gid = self.form(&fit, active, frame, look);
        if let Some(g) = gid.and_then(|gid| self.index(gid)) {
            for w in pinned {
                self.groups[g].tabs.pin(w, true);
            }
            self.groups[g].tabs.repack(&packs);
            self.render(g);
        }
        self.save_session();
        gid
    }

    /// Puts all the tabs of group `from` into group `to`, in order, at gap `at`. The tab that was in use stays so.
    pub(super) fn merge(&mut self, from: u32, to: u32, at: usize) {
        let (Some(s), Some(_)) = (self.index(from), self.index(to).filter(|_| from != to)) else { return };
        self.history.merged(from, to);
        self.diary.note(&format!("group {from} merged into group {to}"));
        let old = self.groups.remove(s);
        hovering::end_bar(old.bar);
        self.steer = None;
        self.carry.take_if(|c| c.gid == from);
        let Some(d) = self.index(to) else { return };
        let gr = &mut self.groups[d];
        if gr.name.is_empty() {
            gr.name = old.name;
        }
        // In Mission Control, which keeps the keyboard, the group keeps its tab in front.
        let quiet = self.overview.is_some();
        let (frame, floor) = (gr.frame, gr.floor());
        let active = if quiet { gr.tabs.active() } else { old.tabs.active() };
        let at = gr.tabs.outside(at);
        for (i, &w) in old.tabs.items().iter().enumerate() {
            gr.tabs.insert(w, at.saturating_add(i));
            if old.tabs.is_pinned(w) {
                gr.tabs.pin(w, true);
            }
        }
        gr.tabs.repack(&old.tabs.packs(old.tabs.items()));
        for &w in old.tabs.items() {
            if w.zoomed() {
                self.reg.unzoom(w);
            } else if w.minimized() {
                self.reg.unminimize(w);
            }
            // Those that waited off-screen must come back, even if their move away is still in their queue.
            // The active one stays on top: it has the keyboard already, so nothing would raise it again.
            w.place(frame, if w == active { ZOrder::Keep } else { ZOrder::Below(floor) });
            self.reg.set_home(w, None);
        }
        self.level(d);
        if active.zoomed() && !quiet {
            self.groups[d].unzooming = Some(active);
        }
        self.await_together(from, to);
        if !quiet {
            self.select(d, active);
        }
        self.align(d);
        self.arm(d, Timer::Verify, SETTLE_MS);
        self.save_session();
    }

    /// Takes a window out of its group and lets it live. A group with a single window disappears.
    pub(super) fn leave(&mut self, w: Win, why: Why) {
        let Some(g) = self.group_of(w) else { return };
        // Taken out by the user, it is not left out of sight. Hidden by its application, it will show again anywhere.
        if self.groups[g].away {
            match why {
                Why::Destroyed => {}
                Why::Hidden => w.place(self.groups[g].frame, ZOrder::Keep),
                // It waits in the same Space, alone: see below.
                Why::Detached | Why::Dissolved => {}
                Why::Excluded | Why::Elsewhere => self.reveal(w),
            }
        }
        let Some(g) = self.group_of(w) else { return };
        let left_there = self.groups[g].away && matches!(why, Why::Detached | Why::Dissolved);
        self.note_departure(w, why);
        self.forget_dragged(w);
        if why == Why::Detached {
            // The last word is the user's: no rule brings it back.
            self.auto.set_apart(w);
        } else {
            self.auto.forget(w);
        }
        let gid = self.groups[g].id;
        if why == Why::Hidden {
            self.expect_back(g, w);
        } else if let Some(a) = self.waiting.iter_mut().find(|a| a.gid == Some(gid)) {
            a.remove(w.0);
        }
        let frame = self.groups[g].frame;
        // Left outside the screens, a window is never out of the journal, even for a moment.
        self.at_once(|app| {
            app.unlink(g, w, why != Why::Destroyed);
            app.release(w);
            if left_there {
                app.orphans(gid, frame, &[w]);
            }
            app.save_session();
        });
    }

    /// Takes a window out of the tabs of its group. The window itself is still known, and in no group.
    fn unlink(&mut self, g: usize, w: Win, alive: bool) {
        self.lower(w);
        self.selected.retain(|o| o != w);
        let gid = self.groups[g].id;
        let was_active = self.groups[g].tabs.active() == w;
        let (frame, lead) = (self.groups[g].frame, self.groups[g].parked);
        let away = |o: Win| lead.is_some_and(|lead| lead != o);
        if away(w) && alive {
            w.place(frame, ZOrder::Keep);
            self.reg.set_home(w, None);
        } else if alive {
            self.reg.bring_home(w);
        }
        let others: Vec<Win> = self.groups[g].tabs.items().iter().copied().filter(|&o| o != w).collect();
        if let [] | [_] = others.as_slice() {
            for &o in &others {
                if away(o) {
                    o.place(frame, ZOrder::Keep);
                } else {
                    self.reg.bring_home(o);
                }
                self.release(o);
            }
            if self.groups[g].away {
                self.orphans(gid, frame, &others);
            }
            if matches!(self.drag, Some(
                Drag::Tab { gid: d, .. } | Drag::Group { gid: d, .. } | Drag::Separator { gid: d, .. }
            ) if d == gid)
            {
                self.stop_drag();
            }
            let gone = self.groups.remove(g);
            hovering::end_bar(gone.bar);
            self.carry.take_if(|c| c.gid == gid);
            self.waiting.iter_mut().filter(|a| a.gid == Some(gid)).for_each(|a| a.gid = None);
        } else {
            self.groups[g].tabs.remove(w);
            if let Some(max) = &mut self.groups[g].maximized
                && max.owner == Some(w)
            {
                max.owner = None;
            }
            if was_active {
                self.groups[g].protect_activation();
            }
            let rearranged = self.groups[g].mend();
            if lead == Some(w) {
                // The dragged window is gone, and its end-of-drag event with it.
                self.groups[g].interactive = false;
                self.groups[g].landing = None;
                self.align(g);
            }
            // Closed by our own button: we may choose what comes next. Otherwise Windows has
            // already chosen, and forcing another foreground window would separate what is shown
            // from what has the keyboard.
            let next = self.groups[g].tabs.active();
            if was_active && self.closing.take_if(|c| *c == w).is_some() && !self.groups[g].minimized {
                self.select(g, next);
            } else {
                let front = root_owner(win::foreground());
                self.groups[g].activate(front);
            }
            if rearranged {
                self.align(g);
                self.raise_panes(g);
            }
            self.groups[g].tries = 0;
            self.refresh(g);
            // The successor already has the right bounds in the common case. A protected
            // activation can therefore finish Settle without ever checking stacking.
            // Verify also uncovers the successor, without activating the remaining group.
            let timer = if was_active { Timer::Verify } else { Timer::Settle };
            self.arm(g, timer, SETTLE_MS);
        }
    }

    /// Writes what is needed to know, later, who made a window disappear.
    fn note_departure(&self, w: Win, why: Why) {
        let Some(m) = self.reg.get(w) else { return };
        let what = match why {
            // While being destroyed, a window still exists but no longer has an owner.
            Why::Destroyed if w.owner_ids().0 == 0 => {
                // At the moment the window disappears, a killed program still looks alive.
                let (diary, id, label) = (self.diary.clone(), m.id, m.label());
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(1));
                    let state = if id.process_alive() { "still running" } else { "ended" };
                    diary.note(&format!("follow-up: {label}: its program is {state}"));
                });
                format!("window destroyed, {}", m.request())
            }
            Why::Destroyed => format!("window number reused by another one, {}", m.request()),
            Why::Hidden => format!("hidden by its application, {}", m.request()),
            Why::Detached => "detached by the user".into(),
            Why::Dissolved => "group dissolved".into(),
            Why::Excluded => "excluded application".into(),
            Why::Elsewhere => "no longer on the desktop of its group".into(),
        };
        self.diary.note(&format!("left: {}: {what}", m.label()));
    }

    pub(super) fn dissolve(&mut self, g: usize, why: Why) {
        if why == Why::Dissolved {
            self.groups[g].tabs.items().to_vec().into_iter().for_each(|w| self.auto.set_apart(w));
        }
        let gid = self.groups[g].id;
        if why == Why::Dissolved {
            self.dissolved = vec![self.saved(&self.groups[g])];
        }
        self.waiting.retain(|a| a.gid != Some(gid));
        let all = self.groups[g].tabs.items().to_vec();
        self.at_once(|app| all.into_iter().for_each(|w| app.leave(w, why)));
    }

    /// A fresh start: no group is left, and none comes back at the next start. [`reform`](App::reform) takes all of it back.
    pub(super) fn dissolve_all(&mut self) {
        let mut all: Vec<SavedGroup> = self.groups.iter().map(|g| self.saved(g)).collect();
        // Those still waiting for their windows are forgotten too: otherwise they would come back later.
        let alone = self.waiting.iter().filter(|a| a.gid.is_none());
        all.extend(alone.map(|a| a.saved().clone()));
        self.at_once(|app| {
            while !app.groups.is_empty() {
                let before = app.groups.len();
                app.dissolve(before - 1, Why::Dissolved);
                if app.groups.len() >= before {
                    app.diary.note("a group could not be dissolved");
                    break;
                }
            }
        });
        self.waiting.clear();
        self.dissolved = all;
        self.save_session();
    }

    /// Drops the windows that are dead, hidden by their application, or whose number changed hands.
    pub(super) fn sweep(&mut self) {
        let all: Vec<Win> = self.groups.iter().flat_map(|g| g.tabs.items()).copied().collect();
        self.at_once(|app| {
            for w in all {
                match app.reg.presence(w) {
                    Presence::Here => {}
                    Presence::Fading => {
                        if let Some(g) = app.group_of(w) {
                            app.arm(g, Timer::Verify, SETTLE_MS);
                        }
                    }
                    Presence::Hidden => app.leave(w, Why::Hidden),
                    Presence::Gone => app.leave(w, Why::Destroyed),
                }
            }
        });
    }

    /// Detaches a window from the menu: it keeps its size of before the group, a little apart from it.
    pub(super) fn detach(&mut self, w: Win) {
        if let Some(g) = self.group_of(w) {
            let (frame, m) = (self.groups[g].frame, self.groups[g].monitor());
            let place = |size: (i32, i32), m: Monitor| {
                let (l, t) = (frame.l + 48, frame.t + 48);
                bring_into(Rect::new(l, t, l + size.0, t + size.1), m.work)
            };
            self.set_apart(w, place, m);
        }
    }

    /// A window leaves its group without any choice of the user there: it takes its own size back, and nothing comes to
    /// the front.
    pub(super) fn part(&mut self, w: Win, why: Why) {
        let Some(g) = self.group_of(w) else { return };
        let (frame, m) = (self.groups[g].frame, self.groups[g].monitor());
        let size = self.own_size(w, m, frame);
        self.leave(w, why);
        if w.zoomed() {
            w.unminimize();
        }
        w.place(bring_into(Rect::new(frame.l, frame.t, frame.l + size.0, frame.t + size.1), m.work), ZOrder::Keep);
    }

    /// Size a window had before joining, for the density of screen `m`.
    pub(super) fn own_size(&self, w: Win, m: Monitor, frame: Rect) -> (i32, i32) {
        self.journal.entries.iter().find(|e| e.win == w).map_or((frame.w(), frame.h()), |e| {
            // Maximized or minimized, it still knows its normal size.
            let full = if e.show == Show::Normal { e.rect } else { e.normal };
            let (w, h) = w.visible_size(full);
            let dpi = Monitor::at_rect(full).dpi;
            let fit = |v: i32| (i64::from(v) * i64::from(m.dpi) / i64::from(dpi.max(1))) as i32;
            (fit(w), fit(h))
        })
    }

    /// Makes a tab an independent window again. `place` receives the size it had before joining, for the density of
    /// screen `m`.
    pub(super) fn set_apart(&mut self, w: Win, place: impl FnOnce((i32, i32), Monitor) -> Rect, m: Monitor) {
        let Some(g) = self.group_of(w) else { return };
        let frame = self.groups[g].frame;
        let to = place(self.own_size(w, m, frame), m);
        self.leave(w, Why::Detached);
        if w.zoomed() || w.minimized() {
            w.unminimize();
        }
        w.place(to, ZOrder::Keep);
        w.activate();
        self.loose = Some(Loose { win: w, to, tries: 0 });
        self.arm_shared(Shared::Loose, SETTLE_MS);
    }

    /// Checks that a detached window reached its place: leaving the maximized state or changing density may change it.
    pub(super) fn check_loose(&mut self) {
        let Some(l) = self.loose.as_mut() else { return };
        let there = l.win.visible_rect().is_none_or(|v| v.close_to(l.to, 1));
        if there || l.tries >= 3 || l.win.in_move_loop() || self.reg.get(l.win).is_some() {
            self.loose = None;
            return;
        }
        l.tries += 1;
        l.win.place(l.to, ZOrder::Keep);
        self.arm_shared(Shared::Loose, SETTLE_MS * 2);
    }

    /// Excludes an application: its windows leave their groups and will not come back.
    pub(super) fn exclude(&mut self, w: Win) {
        let Some(exe) = self.reg.get(w).map(|m| m.exe.clone()) else { return };
        self.exclude_application(&exe);
    }

    pub(super) fn exclude_application(&mut self, exe: &str) {
        self.settings.exclude(exe);
        self.save_settings();
        let theirs: Vec<Win> = self
            .groups
            .iter()
            .flat_map(|g| g.tabs.items())
            .copied()
            .filter(|&o| self.reg.get(o).is_some_and(|m| self.settings.excludes(&m.exe)))
            .collect();
        self.at_once(|app| {
            for (i, o) in theirs.into_iter().enumerate() {
                let Some(g) = app.group_of(o) else { continue };
                let at = app.groups[g].frame.offset(48 * (i as i32 + 1), 48 * (i as i32 + 1));
                app.leave(o, Why::Excluded);
                if o.zoomed() {
                    o.unminimize();
                }
                o.place(at, ZOrder::Keep);
            }
        });
    }

    pub(super) fn quit(&mut self) {
        self.close_picker();
        self.overview = None;
        self.save_session_for_good();
        self.ending = true;
        for g in self.groups.drain(..) {
            hovering::end_bar(g.bar);
        }
        self.end_moves();
        let (_, taskbar) = recovery::recover(&self.journal, &self.diary);
        self.journal = Journal { taskbar, ..Journal::default() };
        self.save_journal();
        self.diary.note("normal exit");
        self.tray(NIM_DELETE);
        // SAFETY: ends the message loop.
        unsafe { PostQuitMessage(0) };
    }
}
