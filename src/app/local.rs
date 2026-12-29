//! Spaces of each screen, made by TabSpace inside one desktop of Windows: applies what [`Board`] decides.
//!
//! The windows of a Space that no screen shows wait outside the screens, as inactive tabs do during a drag. They are
//! neither hidden nor minimized: Alt+Tab and the taskbar still list them, and the journal knows the way back.
//!
//! A group keeps its frame while it is away: that is where it comes back. Only what belongs to no group has its place
//! written down here. A place read outside the screens is never the place of anything.

use super::*;
use crate::model::board::{Board, Kept, SpaceId};
use crate::model::geom::carry_over;
use crate::model::profile::{OnScreen, Set};
use crate::model::settings::Aimed;
use crate::model::tabs::Ends;
use crate::platform::screens::{self, Known};
use crate::platform::window::Identity;
use crate::recovery::journal::{Entry, Show};
use full::{Followed, Own};
use overview::{Onto, SpaceOf};
use run::{Outcome, Ran};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWMAXIMIZED;

/// Time given to the applications to obey, before looking at the result.
const OBEY_MS: u32 = 250;
/// Looks at the result before giving up: an application that comes back by itself has the last word.
const MOST_TRIES: u8 = 6;
/// A window that Windows brings to the front so soon after one of ours was closed was not chosen by the user.
const CLOSED: Duration = Duration::from_millis(400);

pub(super) fn off() -> &'static str {
    tr!("screen-spaces.off")
}

/// A Space of a screen, among the desktops of Mission Control. None of them has such an identifier.
const MARK: u128 = 0x7ab5_ace0_0000_0000_0000_0000 << 32;

const fn marked(id: SpaceId) -> u128 {
    MARK | id as u128
}

/// Space of a screen that this entry of Mission Control stands for, unless it is a desktop of Windows.
pub(super) const fn screen_space(id: u128) -> Option<SpaceId> {
    if id & !0xffff_ffff == MARK { Some(id as SpaceId) } else { None }
}

/// What a Space holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Member {
    Group(u32),
    /// A window outside any group.
    Window(Win),
}

/// The same, as a file remembers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Saved {
    Group(u64),
    Window(Identity),
}

/// Window outside any group, or dialog, that waits outside the screens, and the place where it goes back.
#[derive(Debug, Clone, Copy)]
pub(super) struct Away {
    pub(super) win: Win,
    home: Rect,
    of: Member,
    /// Its visible part on another screen, where it goes instead.
    onto: Option<Rect>,
    /// Minimized when its Space left: Windows opens it at its place by itself.
    asleep: bool,
}

#[derive(Debug)]
pub(super) struct Local {
    pub(super) board: Board<Member>,
    screens: Vec<Known>,
    /// Identity of the members that are windows: a number may be given to another one.
    pub(super) windows: Vec<Identity>,
    away: Vec<Away>,
    /// On their way back.
    pub(super) back: Vec<Away>,
    /// They stay whatever the Space.
    pub(super) everywhere: Vec<Member>,
    /// Those made for a full screen.
    pub(super) own: Vec<Own>,
    pub(super) last_own: SpaceId,
    pub(super) followed: Followed,
    /// Remembered members that are not open now. 0: everywhere.
    absent: Vec<(Saved, SpaceId)>,
    /// Application window in use last.
    last: Option<Identity>,
    /// When a window of TabSpace was last in front.
    ours: Option<Instant>,
    tries: u8,
    written: String,
}

fn path() -> PathBuf {
    state_dir().join("screen-spaces.txt")
}

/// Members of a file, one per line. 0 as a Space: everywhere.
fn read_members(text: &str) -> Vec<(Saved, SpaceId)> {
    let one = |line: &str| {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["group", key, space] => Some((Saved::Group(u64::from_str_radix(key, 16).ok()?), space.parse().ok()?)),
            ["window", win, pid, tid, born, space] => {
                let (win, pid, tid) = (Win(win.parse().ok()?), pid.parse().ok()?, tid.parse().ok()?);
                Some((Saved::Window(Identity { win, pid, tid, born: born.parse().ok()? }), space.parse().ok()?))
            }
            _ => None,
        }
    };
    text.lines().filter_map(one).collect()
}

fn member_line((m, space): (Saved, SpaceId)) -> String {
    match m {
        Saved::Group(key) => format!("group\t{key:x}\t{space}\n"),
        Saved::Window(i) => format!("window\t{}\t{}\t{}\t{}\t{space}\n", i.win.0, i.pid, i.tid, i.born),
    }
}

impl Local {
    fn read(diary: &Diary) -> Self {
        let text = match fs::read_to_string(path()) {
            Ok(t) => t,
            Err(e) => {
                if e.kind() != std::io::ErrorKind::NotFound {
                    // Set aside: the next write would erase what the user arranged.
                    let kept = fs::rename(path(), path().with_extension("unreadable")).is_ok();
                    diary.note(&format!("unreadable Spaces of the screens (copy kept: {kept}): {e}"));
                }
                String::new()
            }
        };
        let mut l = Self {
            board: Board::parse(&text),
            screens: Vec::new(),
            windows: Vec::new(),
            away: Vec::new(),
            back: Vec::new(),
            everywhere: Vec::new(),
            own: full::read_own(&text),
            last_own: 0,
            followed: Followed::default(),
            absent: read_members(&text),
            last: None,
            ours: None,
            tries: 0,
            written: text,
        };
        l.look_at_screens();
        l
    }

    /// True if a screen came or went.
    fn look_at_screens(&mut self) -> bool {
        let mut all = screens::known();
        if isolation::is_test()
            && let Ok(only) = fs::read_to_string(state_dir().join("only-screens"))
        {
            // The bench unplugs nothing for real: it says which screens are to be believed.
            let mut n = 0;
            all.retain(|_| {
                n += 1;
                only.contains(&n.to_string())
            });
        }
        let seen: Vec<_> = all.iter().map(|k| k.seen.clone()).collect();
        self.screens = all;
        self.board.sync(&seen)
    }
    /// Screen where `r` is, or the nearest one.
    pub(super) fn key_at(&self, r: Rect) -> Option<&str> {
        let full = Monitor::at_rect(r).full;
        let there = self.screens.iter().find(|k| k.monitor.full == full);
        there.or(self.screens.first()).map(|k| k.seen.key.as_str())
    }
    /// True if this Space was made for a full screen.
    pub(super) fn is_own(&self, s: SpaceId) -> bool {
        self.own.iter().any(|o| o.space == s)
    }
    /// Space on the screen where `r` is.
    fn shown_at(&self, r: Rect) -> Option<SpaceId> {
        self.board.display(self.key_at(r)?).map(|d| d.shown)
    }
    fn monitor_of(&self, space: SpaceId) -> Option<Monitor> {
        let key = &self.board.display_of(space)?.key;
        self.screens.iter().find(|k| k.seen.key == *key).map(|k| k.monitor)
    }
    /// Name of a Space for the user, with its screen if there are several.
    fn title(&self, space: SpaceId) -> String {
        match self.board.display_of(space) {
            Some(d) if self.board.displays().count() > 1 => format!("{}: {}", d.name, self.board.label(space)),
            _ => self.board.label(space),
        }
    }
}

impl App {
    // --- On and off ---------------------------------------------------------------------------

    /// Follows the setting. Off, every window comes back, and the file keeps what was arranged.
    pub(super) fn mind_screens(&mut self) {
        match (self.settings.screens.on, self.local.is_some()) {
            (true, false) => {
                self.local = Some(Local::read(&self.diary));
                self.diary.note("Spaces of the screens: on");
                self.take_stock();
                self.arrange();
                self.keep_local();
                self.follow_full(win::foreground().root_owner());
                // A full screen of the last run may be over.
                self.arm_shared(Shared::Full, OBEY_MS * 4);
            }
            (false, true) => {
                self.keep_local();
                self.show_all();
                // What is still on its way needs nobody any more: the requests are in the queues of the applications.
                self.local = None;
                self.prune_journal();
                self.diary.note("Spaces of the screens: off");
            }
            _ => {}
        }
    }

    fn turn_screens(&mut self, on: bool) -> Ran {
        if self.settings.screens.on == on {
            return Err(if on { tr!("screen-spaces.on-already").into() } else { off().into() });
        }
        self.idle()?;
        self.set(|s| s.screens.on = on);
        self.mind_screens();
        self.refresh_manager();
        self.say(if on { tr!("screen-spaces.on-now") } else { tr!("screen-spaces.every-window-back") });
        Ok(Outcome::Done)
    }

    /// The setting that says what belongs to the Spaces changed. What no longer does comes back first.
    pub(super) fn screens_follow(&mut self) {
        let alone = |m: &Member| matches!(m, Member::Window(_));
        let stays = |app: &Self, m: Member| match m {
            Member::Window(w) => app.settings.screens.every_window && app.may_belong(w),
            Member::Group(_) => true,
        };
        for m in l_members(self.local.as_ref()).into_iter().filter(alone).collect::<Vec<_>>() {
            if !stays(self, m) {
                self.fetch_back(m);
                self.local.iter_mut().for_each(|l| l.board.forget(m));
            }
        }
        self.take_stock();
        self.keep_local();
    }

    /// What belongs to the Spaces, or would if they were turned on now: number of groups, and windows outside them.
    pub(super) fn screens_preview(&self) -> (usize, Vec<Win>) {
        let windows = match &self.local {
            Some(l) => l
                .board
                .members()
                .iter()
                .filter_map(|m| if let Member::Window(w) = m.0 { Some(w) } else { None })
                .collect(),
            None if !self.settings.screens.every_window => Vec::new(),
            None => win::applications().into_iter().filter(|w| !w.minimized() && self.may_belong(*w)).collect(),
        };
        (self.groups.len(), windows)
    }

    pub(super) fn screens_linked(&self) -> Option<bool> {
        self.local.as_ref().map(|l| l.board.linked)
    }

    // --- Who is where -------------------------------------------------------------------------

    pub(super) fn member_of(&self, w: Win) -> Member {
        self.group_of(w).map_or(Member::Window(w), |g| Member::Group(self.groups[g].id))
    }

    /// True if this window waits outside the screens with its Space.
    pub(super) fn is_away(&self, w: Win) -> bool {
        self.group_of(w).is_some_and(|g| self.groups[g].away)
            || self.local.as_ref().is_some_and(|l| l.away.iter().any(|a| a.win == w))
    }

    pub(super) fn is_member_away(&self, m: Member) -> bool {
        match m {
            Member::Group(gid) => self.index(gid).is_some_and(|g| self.groups[g].away),
            Member::Window(w) => self.is_away(w),
        }
    }

    /// Where a member is, or nothing if that cannot be read now.
    fn place_of(&self, m: Member) -> Option<Rect> {
        match m {
            Member::Group(gid) => self.index(gid).map(|g| self.groups[g].frame),
            Member::Window(w) => w.rect().filter(|&r| !w.minimized() && Monitor::shows(r)),
        }
    }

    pub(super) fn lead_of_member(&self, m: Member) -> Option<Win> {
        match m {
            Member::Group(gid) => self.index(gid).map(|g| self.groups[g].tabs.active()),
            Member::Window(w) => Some(w),
        }
    }

    /// True if this window, outside any group, may belong to a Space.
    fn may_belong(&self, w: Win) -> bool {
        self.group_of(w).is_none()
            && self.welcomes(w)
            && !win::process_path(w.owner_ids().0).is_some_and(|exe| self.settings.screens.leaves(&exe))
    }

    /// Brings the board up to date: what closed leaves it, and what is visible belongs to the Space where it is.
    pub(super) fn take_stock(&mut self) {
        let Some(mut l) = self.local.take() else { return };
        let gone = |m: Member| match m {
            Member::Group(gid) => self.index(gid).is_none(),
            Member::Window(w) => self.group_of(w).is_some() || !l.windows.iter().any(|i| i.win == w && i.verified()),
        };
        let dead: Vec<Member> = l.board.members().iter().map(|m| m.0).filter(|&m| gone(m)).collect();
        for m in dead {
            l.board.forget(m);
        }
        l.everywhere.retain(|&m| !gone(m));
        let board = &l.board;
        l.windows.retain(|i| {
            board.space_of(Member::Window(i.win)).is_some() || l.everywhere.contains(&Member::Window(i.win))
        });
        // Those of the last run that are open.
        for (s, space) in mem::take(&mut l.absent) {
            let m = match s {
                Saved::Group(key) => self.groups.iter().find(|g| g.key == key).map(|g| Member::Group(g.id)),
                Saved::Window(i) if !i.verified() => continue,
                Saved::Window(i) if self.group_of(i.win).is_some() => continue,
                Saved::Window(i) => {
                    l.windows.push(i);
                    Some(Member::Window(i.win))
                }
            };
            match m {
                None => l.absent.push((s, space)),
                Some(m) if space == 0 => l.everywhere.push(m),
                Some(m) => _ = l.board.assign(m, space),
            }
        }
        for gr in &self.groups {
            let m = Member::Group(gr.id);
            if l.board.space_of(m).is_none()
                && !l.everywhere.contains(&m)
                && let Some(s) = l.shown_at(gr.frame)
            {
                l.board.assign(m, s);
            }
        }
        if self.settings.screens.every_window {
            for w in win::applications() {
                let m = Member::Window(w);
                let new = !w.minimized() && l.board.space_of(m).is_none() && !l.everywhere.contains(&m);
                if new
                    && self.may_belong(w)
                    && let (Some(s), Some(id)) = (self.place_of(m).and_then(|r| l.shown_at(r)), Identity::of(w))
                {
                    l.windows.push(id);
                    l.board.assign(m, s);
                }
            }
        }
        // The user, or a program, moved them to another screen. One that is on its way says nothing.
        let moving = |m: Member| {
            l.back.iter().any(|b| b.of == m)
                || self.is_member_away(m)
                || l.away.iter().any(|a| Member::Window(a.win) == m)
        };
        let visible: Vec<Member> =
            l.board.members().iter().filter(|x| l.board.is_shown(x.1) && !moving(x.0)).map(|x| x.0).collect();
        for m in visible {
            let there = self.place_of(m).and_then(|r| l.key_at(r)).map(str::to_owned);
            let on = l.board.space_of(m).and_then(|s| l.board.display_of(s)).map(|d| d.key.clone());
            if let Some(key) = there.filter(|k| Some(k) != on.as_ref())
                && let Some(s) = l.board.display(&key).map(|d| d.shown)
            {
                l.board.assign(m, s);
            }
        }
        self.local = Some(l);
    }

    /// Something to be said when a window is being moved: its place is unknown until it is released.
    pub(super) fn idle(&self) -> Result<(), String> {
        let held = self.drag.is_some() || self.guest.is_some() || (0..self.groups.len()).any(|g| self.is_busy(g));
        if held {
            Err(tr!("screen-spaces.window-moving").into())
        } else if self.is_restoring() {
            Err(tr!("workspaces.being-restored").into())
        } else {
            Ok(())
        }
    }

    // --- Going to a Space ---------------------------------------------------------------------

    /// Makes the screen of this Space show it.
    pub(super) fn show_local(&mut self, space: SpaceId) -> Ran {
        self.idle()?;
        self.take_stock();
        let front = win::foreground().root_owner();
        let Some(l) = self.local.as_mut() else { return Err(off().into()) };
        let Some(key) = l.board.display_of(space).map(|d| d.key.clone()) else {
            return Err(tr!("spaces.gone").into());
        };
        l.board.show(space);
        if l.is_own(space) {
            l.last_own = space;
        }
        self.arrange();
        self.keep_local();
        self.hold_front(&key, front);
        self.refresh_overview();
        Ok(Outcome::Done)
    }

    /// The Space of an away window comes back, before anything is done with this window.
    pub(super) fn reveal(&mut self, w: Win) {
        let m = self.member_of(w);
        let Some(space) = self.local.as_ref().and_then(|l| l.board.space_of(m)) else { return };
        if self.show_local(space).is_err() || self.is_member_away(m) {
            // Never out of reach, whatever the reason.
            self.fetch_back(m);
        }
    }

    /// Puts the board into effect: first what comes, under what is there, then what leaves. The board is up to date.
    pub(super) fn arrange(&mut self) {
        let Some(l) = self.local.as_mut() else { return };
        l.tries = 0;
        let all: Vec<(Member, bool)> = l.board.members().iter().map(|&(m, s)| (m, l.board.is_shown(s))).collect();
        let stay: Vec<Member> = l.everywhere.clone();
        for m in all.iter().filter(|m| m.1).map(|m| m.0).chain(stay) {
            self.fetch_back(m);
        }
        let out: Vec<Member> = all.iter().filter(|m| !m.1).map(|m| m.0).filter(|&m| !self.is_member_away(m)).collect();
        self.put_away(&out);
        self.arm_shared(Shared::Local, OBEY_MS);
    }

    /// The windows of these members leave the screens. What belongs to no group is written in the journal first.
    fn put_away(&mut self, out: &[Member]) {
        let mut alone: Vec<Away> = Vec::new();
        for &m in out {
            let wins = match m {
                Member::Group(gid) => self.index(gid).map_or_else(Vec::new, |g| self.groups[g].tabs.items().to_vec()),
                Member::Window(w) => vec![w],
            };
            let own = matches!(m, Member::Window(_)).then(|| wins[0]);
            // The dialogs first: none is ever seen without its window.
            for w in win::belongings(&wins).into_iter().chain(own) {
                if w.minimized() {
                    // Already out of sight. Known here, so that opening it goes to its Space.
                    if let Some(e) = w.snapshot().filter(|_| own == Some(w)) {
                        alone.push(Away { win: w, home: e.normal, of: m, onto: None, asleep: true });
                    }
                    continue;
                }
                let on_its_way = self.local.iter().flat_map(|l| &l.back).find(|b| b.win == w).map(|b| b.home);
                let Some(home) = on_its_way.or_else(|| w.rect().filter(|&r| Monitor::shows(r))) else { continue };
                alone.push(Away { win: w, home, of: m, onto: None, asleep: false });
            }
        }
        let known = |e: &[Entry], w: Win| e.iter().any(|e| e.win == w);
        let new: Vec<Entry> =
            alone.iter().filter(|a| !known(&self.journal.entries, a.win)).filter_map(|a| a.win.snapshot()).collect();
        let before = self.journal.entries.len();
        self.journal.entries.extend(new);
        if self.journal.entries.len() > before && self.journal.save(&journal_path()).is_err() {
            self.journal.entries.truncate(before);
            self.notify(tr!("recovery.journal-refused-windows-stay"));
            alone.clear();
        }
        // One that cannot be written down stays where it is.
        alone.retain(|a| known(&self.journal.entries, a.win));
        let all = Monitor::all();
        for a in alone {
            if !a.asleep {
                a.win.send_out(parking_spot(a.home, Monitor::at_rect(a.home).full, &all));
            }
            if let Some(l) = self.local.as_mut() {
                l.back.retain(|b| b.win != a.win);
                l.away.push(a);
            }
        }
        for g in out
            .iter()
            .filter_map(|m| if let Member::Group(gid) = m { self.index(*gid) } else { None })
            .collect::<Vec<_>>()
        {
            self.veil(g);
        }
    }

    /// A group leaves the screens. Its frame does not change: it is where the group comes back.
    fn veil(&mut self, g: usize) {
        self.groups[g].away = true;
        self.show_bar(g, false);
        let gr = &mut self.groups[g];
        (gr.interactive, gr.following, gr.landing, gr.landed) = (false, false, None, None);
        (gr.parked, gr.watch, gr.tries) = (None, None, 0);
        self.send_out(g);
    }

    fn send_out(&mut self, g: usize) {
        let (gr, all) = (&self.groups[g], Monitor::all());
        let screen = gr.monitor().full;
        for &w in gr.tabs.items().iter().filter(|w| !w.minimized()) {
            let Some(r) = w.rect() else { continue };
            // Where it is now may be a place of passage.
            let r = Rect::new(gr.frame.l, gr.frame.t, gr.frame.l + r.w(), gr.frame.t + r.h());
            w.send_out(parking_spot(r, screen, &all));
        }
    }

    /// Brings a member back where it was, or at the same place of the screen where its Space is now.
    fn fetch_back(&mut self, m: Member) {
        let to = self.local.as_ref().and_then(|l| l.monitor_of(l.board.space_of(m)?));
        let onto = |r: Rect| {
            let from = Monitor::at_rect(r);
            match to {
                Some(to) if to.full != from.full => carry_over(r, (from.work, from.dpi), (to.work, to.dpi)),
                _ => r,
            }
        };
        if let Member::Group(gid) = m
            && let Some(g) = self.index(gid)
        {
            let gr = &self.groups[g];
            let frame = gr.maximized.map_or(gr.frame, |x| x.before);
            let there = onto(frame);
            if gr.away || there != frame {
                self.unveil(g, (there != frame).then_some(there));
            }
        }
        let Some(l) = self.local.as_mut() else { return };
        let (mine, away): (Vec<Away>, Vec<Away>) = mem::take(&mut l.away).into_iter().partition(|a| a.of == m);
        l.away = away;
        for a in mine {
            if a.win.minimized() {
                // Its place waits with it.
                l.away.push(a);
                continue;
            }
            let mut a = a;
            if let Some(r) = a.win.rect().filter(|&r| a.asleep && Monitor::shows(r)) {
                a.home = r;
            }
            a.asleep = false;
            let edges = a.win.margins();
            let there = onto(edges.within(a.home));
            let onto = (there != edges.within(a.home)).then_some(there);
            let home = match onto {
                Some(to) => relocate(a.win, to),
                None => {
                    a.win.move_to((a.home.l, a.home.t));
                    a.home
                }
            };
            l.back.retain(|b| b.win != a.win);
            l.back.push(Away { home, onto, ..a });
        }
        self.arm_shared(Shared::Local, OBEY_MS);
    }

    /// A group comes back on its frame, or on `frame`, on another screen.
    fn unveil(&mut self, g: usize, frame: Option<Rect>) {
        let gr = &mut self.groups[g];
        gr.away = false;
        gr.tries = 0;
        if let Some(f) = frame {
            let max = gr.maximized.is_some();
            gr.fullscreen = false;
            gr.returning = true;
            self.put(g, f);
            self.groups[g].returning = false;
            if self.groups[g].minimized {
                return;
            }
            self.show_bar(g, true);
            if max {
                let m = self.groups[g].monitor();
                self.fill(g, m, f);
            }
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        let gr = &self.groups[g];
        if gr.minimized {
            return;
        }
        if gr.fullscreen {
            // It covers its screen: the others stay out of sight until it no longer does.
            let full = gr.monitor().full;
            return gr.tabs.active().move_to((full.l, full.t));
        }
        // The bar first: the inactive windows go under it.
        self.show_bar(g, true);
        self.groups[g].returning = true;
        self.align(g);
        self.groups[g].returning = false;
        self.raise_panes(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Looks at what the applications did with the last requests.
    pub(super) fn check_local(&mut self) {
        let Some(l) = self.local.as_mut() else { return };
        l.back.retain(|b| b.win.exists());
        l.away.retain(|a| a.win.exists());
        l.tries += 1;
        let last = l.tries > MOST_TRIES;
        for b in mem::take(&mut l.back) {
            if b.win.minimized() {
                l.away.push(b);
                continue;
            }
            // A maximized window that changes screens decides of its own place.
            let there = match b.onto {
                Some(to) if b.win.zoomed() => {
                    b.win.rect().is_some_and(|r| Monitor::at_rect(r).full == Monitor::at_rect(to).full)
                }
                Some(to) => b.win.visible_rect().is_some_and(|r| r.close_to(to, 2)),
                None => b.win.rect().is_some_and(|r| Monitor::shows(r) && (b.win.zoomed() || r.close_to(b.home, 2))),
            };
            // One that does not answer has the request in its queue, and stays in the journal until it reads it.
            if there || last && !b.win.hung() {
                continue;
            }
            if !b.win.hung() {
                match b.onto {
                    Some(to) => b.win.place(to, ZOrder::Keep),
                    None => b.win.move_to((b.home.l, b.home.t)),
                }
            }
            l.back.push(b);
        }
        let mut again = !l.back.is_empty();
        let patient = l.back.iter().any(|b| b.win.hung());
        let Some(l) = self.local.as_ref() else { return };
        // An application may come back by itself, or open a dialog.
        let seen = |w: Win| !w.minimized() && !w.hung() && w.visible() && w.rect().is_some_and(Monitor::shows);
        let all = Monitor::all();
        for a in l.away.iter().filter(|a| seen(a.win)) {
            again = true;
            a.win.send_out(parking_spot(a.home, Monitor::at_rect(a.home).full, &all));
        }
        let stray: Vec<usize> = (0..self.groups.len())
            .filter(|&g| self.groups[g].away && self.groups[g].tabs.items().iter().any(|&w| seen(w)))
            .collect();
        for g in stray {
            again = true;
            self.send_out(g);
        }
        let hidden: Vec<Member> =
            l_members(self.local.as_ref()).into_iter().filter(|&m| self.is_member_away(m)).collect();
        let owners: Vec<Win> = hidden.iter().flat_map(|&m| self.windows_of(m)).collect();
        if win::belongings(&owners).into_iter().any(|w| seen(w) && !self.is_away(w)) {
            again = true;
            self.put_dialogs_away(&hidden);
        }
        self.prune_journal();
        if patient {
            self.arm_shared(Shared::Local, OBEY_MS * 8);
        } else if again && !last {
            self.arm_shared(Shared::Local, OBEY_MS * 2);
        }
    }

    /// A window that waits is on a screen again, just after it left: a browser in full screen comes back by itself when
    /// another window takes the front. Sent out at once, not at the next look, or it would be seen behind the others.
    /// Later, it is left to [`Self::check_local`], which gives up in the end.
    pub(super) fn turn_back(&mut self, w: Win) {
        let Some(l) = self.local.as_ref().filter(|l| l.tries == 0) else { return };
        if w.minimized() || !w.rect().is_some_and(Monitor::shows) {
            return;
        }
        if let Some(a) = l.away.iter().find(|a| a.win == w) {
            w.send_out(parking_spot(a.home, Monitor::at_rect(a.home).full, &Monitor::all()));
        } else if let Some(g) = self.group_of(w).filter(|&g| self.groups[g].away) {
            self.send_out(g);
        }
    }

    fn windows_of(&self, m: Member) -> Vec<Win> {
        match m {
            Member::Group(gid) => self.index(gid).map_or_else(Vec::new, |g| self.groups[g].tabs.items().to_vec()),
            Member::Window(w) => vec![w],
        }
    }

    /// Dialogs opened by windows that are away: they wait with them.
    fn put_dialogs_away(&mut self, of: &[Member]) {
        let mut found = Vec::new();
        for &m in of {
            for w in win::belongings(&self.windows_of(m)) {
                if self.is_away(w) || w.minimized() {
                    continue;
                }
                if let (Some(home), Some(e)) = (w.rect().filter(|&r| Monitor::shows(r)), w.snapshot()) {
                    found.push((Away { win: w, home, of: m, onto: None, asleep: false }, e));
                }
            }
        }
        let before = self.journal.entries.len();
        self.journal.entries.extend(found.iter().map(|f| f.1));
        if self.journal.save(&journal_path()).is_err() {
            return self.journal.entries.truncate(before);
        }
        let all = Monitor::all();
        for (a, _) in found {
            a.win.send_out(parking_spot(a.home, Monitor::at_rect(a.home).full, &all));
            self.local.iter_mut().for_each(|l| l.away.push(a));
        }
    }

    /// Takes out of the journal the windows outside any group that are back.
    fn prune_journal(&mut self) {
        let before = self.journal.entries.len();
        let (reg, local) = (&self.reg, self.local.as_ref());
        let waits = |w: Win| local.is_some_and(|l| l.away.iter().chain(&l.back).any(|a| a.win == w));
        self.journal.entries.retain(|e| reg.get(e.win).is_some() || waits(e.win));
        if self.journal.entries.len() != before {
            self.save_journal();
        }
    }

    /// Everything comes back, and stays until a screen changes again. Nothing changes of Space.
    fn show_all(&mut self) {
        self.take_stock();
        for m in l_members(self.local.as_ref()) {
            if self.is_member_away(m) {
                self.fetch_back(m);
            }
        }
    }

    // --- Keyboard -----------------------------------------------------------------------------

    /// If what had the keyboard left with its Space, gives it to what was in use last in the one that `key` shows.
    fn hold_front(&mut self, key: &str, front: Win) {
        if self.overview.is_some() {
            return;
        }
        let ours = front.owner_ids().0 == std::process::id();
        if front.exists() && !ours && !is_shell(front) && !self.is_away(front) {
            return;
        }
        let Some(l) = &self.local else { return };
        let fits = |w: &Win| w.exists() && !w.minimized() && !w.cloaked() && !self.is_away(*w);
        let used = l.board.display(key).and_then(|d| l.board.last_used(d.shown));
        let there = |w: &Win| {
            isolation::may_touch(*w) && w.rect().is_some_and(|r| Monitor::shows(r) && l.key_at(r) == Some(key))
        };
        // A window on its way back is not there yet, but it is known.
        let coming = |w: &Win| l.back.iter().any(|b| b.win == *w) || self.group_of(*w).is_some();
        let member =
            |w: Win| l.board.space_of(self.member_of(w)).and_then(|s| l.board.display_of(s)).map(|d| d.key.as_str());
        let next = used.and_then(|m| self.lead_of_member(m)).filter(fits).or_else(|| {
            win::applications().into_iter().filter(fits).find(|w| there(w) || coming(w) && member(*w) == Some(key))
        });
        win::claim_front();
        next.unwrap_or_else(win::shell).activate();
    }

    /// Notes that a window of TabSpace is in front: when it closes, Windows picks the next one by itself.
    pub(super) fn note_ours(&mut self) {
        if let Some(l) = self.local.as_mut()
            && win::foreground().owner_ids().0 == std::process::id()
        {
            l.ours = Some(Instant::now());
        }
    }

    /// A window comes to the front, after `before`. True if there is nothing more to do with this event.
    ///
    /// One that waits with its Space takes its screen there, since the user chose it: with Alt+Tab, in the taskbar, or
    /// because its application answered to something. But when the window in front goes away, Windows picks the next one
    /// alone, and that says nothing.
    pub(super) fn front_moved(&mut self, w: Win, before: Win) -> bool {
        if self.local.is_none() {
            return false;
        }
        let w = w.root_owner();
        if self.is_away(w) {
            if win::foreground().root_owner() != w {
                return true;
            }
            let shut = before.0 != 0 && (!before.exists() || !before.visible() || before.minimized());
            let ours = self.local.as_ref().and_then(|l| l.ours).is_some_and(|t| t.elapsed() < CLOSED);
            if shut && !is_shell(before) || ours {
                let r = before.rect().filter(|&r| Monitor::shows(r)).unwrap_or_else(|| {
                    let (x, y) = win::cursor();
                    Rect::new(x, y, x + 1, y + 1)
                });
                if let Some(key) = self.local.as_ref().and_then(|l| l.key_at(r)).map(str::to_owned) {
                    self.hold_front(&key, w);
                }
                return true;
            }
            self.reveal(w);
        }
        let Some(l) = self.local.as_mut() else { return false };
        // Minimized with its Space away, it comes back at the place it had there.
        if let Some(b) = l.back.iter().find(|b| b.win == w && b.onto.is_none()) {
            w.move_to((b.home.l, b.home.t));
        }
        let m = self.member_of(w);
        let real = matches!(m, Member::Group(_)) || w.is_application() && isolation::may_touch(w);
        if real && self.local.as_ref().is_some_and(|l| l.board.space_of(m).is_none()) {
            self.take_stock();
        }
        if let Some(l) = self.local.as_mut().filter(|_| real) {
            l.board.use_now(m);
            l.last = Identity::of(w);
        }
        if matches!(m, Member::Window(_)) && real {
            self.fetch(w);
        }
        if real {
            self.follow_full(w);
        }
        false
    }

    /// A window that opens outside the screens, beside another one that waits there, comes where the user is.
    fn fetch(&mut self, w: Win) {
        // Windows keeps the minimized windows far away, and one that is being opened is still there for a moment.
        const FAR: i32 = -20_000;
        let lost = !w.minimized() && !w.zoomed() && w.rect().is_some_and(|r| r.l > FAR && !Monitor::shows(r));
        let on_its_way = self.local.iter().flat_map(|l| &l.back).any(|b| b.win == w);
        if lost
            && !on_its_way
            && let Some(v) = w.visible_rect()
        {
            let (x, y) = win::cursor();
            let m = Monitor::at_point(x, y);
            let r = w.margins().around(bring_into(v, m.work));
            w.move_to((r.l, r.t));
            if self.settings.screens.every_window
                && self.may_belong(w)
                && let Some(l) = self.local.as_mut()
                && let (Some(s), Some(id)) = (l.shown_at(m.work), Identity::of(w))
            {
                l.windows.push(id);
                l.board.assign(Member::Window(w), s);
            }
        }
    }

    // --- Groups that change while they are away -------------------------------------------------

    /// Group `gid`, which is going, was away: what is left of it waits in the same Space, as windows.
    pub(super) fn orphans(&mut self, gid: u32, frame: Rect, left: &[Win]) {
        let m = Member::Group(gid);
        let Some(space) = self.local.as_ref().and_then(|l| l.board.space_of(m)) else { return };
        for &w in left {
            let (Some(id), Some(mut e)) = (Identity::of(w), w.snapshot()) else { continue };
            let home = w.margins().around(frame);
            // The normal place of a window counts from the work area.
            let m = Monitor::at_rect(home);
            (e.rect, e.normal) = (home, home.offset(m.full.l - m.work.l, m.full.t - m.work.t));
            if self.journal.entries.iter().all(|e| e.win != w) {
                self.journal.entries.push(e);
            }
            if let Some(l) = self.local.as_mut() {
                l.windows.push(id);
                l.board.assign(Member::Window(w), space);
                l.away.push(Away { win: w, home, of: Member::Window(w), onto: None, asleep: false });
            }
            w.send_out(parking_spot(home, m.full, &Monitor::all()));
        }
        self.save_journal();
    }

    /// A window that waits with its Space is about to join a group: it comes back first. Its state of before is given.
    pub(super) fn claim(&mut self, w: Win) -> Option<Entry> {
        let l = self.local.as_mut()?;
        let at = l.away.iter().position(|a| a.win == w)?;
        let a = l.away.remove(at);
        l.board.forget(Member::Window(w));
        w.move_to((a.home.l, a.home.t));
        self.journal.entries.iter().find(|e| e.win == w).copied()
    }

    // --- Screens ------------------------------------------------------------------------------

    /// The screens changed, and Windows is done moving windows.
    pub(super) fn screens_changed(&mut self) {
        let Some(l) = self.local.as_mut() else { return };
        let known: Vec<String> = l.board.displays().map(|d| d.key.clone()).collect();
        let changed = l.look_at_screens();
        let back: Vec<String> = l
            .board
            .displays()
            .map(|d| d.key.clone())
            .filter(|k| !known.contains(k) && !l.board.exiles(k).is_empty())
            .collect();
        // What waits outside the screens may be in front of a new one.
        let (all, away) = (Monitor::all(), l.away.clone());
        for a in away {
            a.win.send_out(parking_spot(a.home, Monitor::at_rect(a.home).full, &all));
        }
        for g in (0..self.groups.len()).filter(|&g| self.groups[g].away).collect::<Vec<_>>() {
            self.send_out(g);
        }
        if changed {
            self.diary.note("Spaces of the screens: a screen came or went");
            if !back.is_empty() {
                if self.settings.screens.go_back {
                    _ = self.spaces_go_back();
                } else {
                    self.notify(tr!("screen-spaces.screen-back"));
                }
            }
            self.keep_local();
            self.refresh_overview();
        }
        if let Some(l) = self.local.as_mut() {
            l.tries = 0;
        }
        self.arm_shared(Shared::Local, OBEY_MS);
    }

    fn spaces_go_back(&mut self) -> Ran {
        self.idle()?;
        self.take_stock();
        let Some(l) = self.local.as_mut() else { return Err(off().into()) };
        let keys: Vec<String> = l.board.displays().map(|d| d.key.clone()).collect();
        let moved: usize = keys.iter().map(|k| l.board.send_home(k).len()).sum();
        if moved == 0 {
            return Err(tr!("screen-spaces.none-waits").into());
        }
        self.arrange();
        self.keep_local();
        Ok(Outcome::Done)
    }

    // --- File ---------------------------------------------------------------------------------

    /// Writes the Spaces and their members, without any title.
    pub(super) fn keep_local(&mut self) {
        let Some(l) = &self.local else { return };
        if self.ending {
            return;
        }
        let saved = |m: Member| match m {
            Member::Group(gid) => self.index(gid).map(|g| Saved::Group(self.groups[g].key)),
            Member::Window(w) => l.windows.iter().find(|i| i.win == w).copied().map(Saved::Window),
        };
        let mut text = l.board.to_text();
        let members = l.board.members().iter().filter_map(|&(m, s)| Some((saved(m)?, s)));
        let fixed = l.everywhere.iter().filter_map(|&m| Some((saved(m)?, 0)));
        members.chain(fixed).chain(l.absent.iter().copied()).for_each(|m| text += &member_line(m));
        for o in l.own.iter().filter(|o| l.board.space(o.space).is_some()) {
            text += &format!("full\t{}\t{}\n", o.space, o.from);
        }
        if text == l.written {
            return;
        }
        match persist::replace(&path(), &text) {
            Ok(()) => self.local.iter_mut().for_each(|l| l.written.clone_from(&text)),
            Err(e) => self.diary.note(&format!("the Spaces of the screens cannot be remembered: {e}")),
        }
    }

    /// Windows is closing the session: the applications remember where their windows are, so all of them come back.
    pub(super) fn local_ends(&mut self, on: bool) {
        if on {
            return self.show_all();
        }
        self.take_stock();
        self.arrange();
    }

    // --- Workspaces ---------------------------------------------------------------------------

    /// Space where a member is, as a workspace describes it.
    pub(super) fn on_screen(&self, m: Member) -> Option<OnScreen> {
        let l = self.local.as_ref()?;
        let id = l.board.space_of(m)?;
        let d = l.board.display_of(id)?;
        // Those of the full screens come and go with them: a workspace does not know them.
        let place = d.spaces.iter().filter(|s| !l.is_own(s.id)).position(|s| s.id == id)? + 1;
        Some(OnScreen { place, shown: d.shown == id, name: l.board.space(id)?.name.clone() })
    }
    pub(super) fn is_full_space(&self, m: Member) -> bool {
        self.local.as_ref().is_some_and(|l| l.board.space_of(m).is_some_and(|s| l.is_own(s)))
    }

    /// What the preview of a workspace says about it.
    pub(super) fn on_screen_sentence(&self, set: &Set) -> Option<String> {
        let o = set.on_screen.as_ref()?;
        let name = if o.name.is_empty() {
            tr!("spaces.numbered", number = o.place)
        } else {
            format!("\u{201c}{}\u{201d}", o.name)
        };
        Some(match (&self.local, o.shown) {
            (None, _) => tr!("workspaces.place.off", space = name),
            (Some(_), true) => tr!("workspaces.place.shown", space = name),
            (Some(_), false) => tr!("workspaces.place.hidden", space = name),
        })
    }

    /// Place of a window outside any group that waits with its Space.
    pub(super) fn home_of(&self, w: Win) -> Option<Rect> {
        self.local.as_ref()?.away.iter().find(|a| a.win == w).map(|a| a.home)
    }

    /// State of a window, as if its Space were on screen.
    pub(super) fn entry_of(&self, w: Win) -> Option<Entry> {
        let mut e = w.snapshot()?;
        if let Some(home) = self.home_of(w) {
            let m = Monitor::at_rect(home);
            e.rect = home;
            if e.show == Show::Normal {
                e.normal = home.offset(m.full.l - m.work.l, m.full.t - m.work.t);
            }
        }
        Some(e)
    }

    pub(super) fn come_back(&mut self, wins: &[Win]) {
        for &w in wins {
            let m = self.member_of(w);
            if self.is_member_away(m) {
                self.fetch_back(m);
            }
        }
    }

    /// A workspace is in place: each of its groups and windows goes to its Space, made if it is missing, and the screens
    /// show those that they showed.
    pub(super) fn give_rooms(&mut self, rooms: Vec<(Win, Rect, OnScreen)>) {
        if self.local.is_none() || rooms.is_empty() {
            return;
        }
        self.take_stock();
        let mut show: Vec<SpaceId> = Vec::new();
        for (w, frame, o) in rooms {
            let m = self.member_of(w);
            let Some(l) = self.local.as_mut() else { return };
            let Some(key) = l.key_at(frame).map(str::to_owned) else { continue };
            let named = |l: &Local| {
                let d = l.board.display(&key)?;
                let same = d.spaces.iter().find(|s| !o.name.is_empty() && s.name == o.name);
                let mut lasting = d.spaces.iter().filter(|s| !l.is_own(s.id));
                same.or_else(|| lasting.nth(o.place - 1).filter(|s| o.name.is_empty() || s.name.is_empty()))
                    .map(|s| s.id)
            };
            let mut id = named(l);
            while id.is_none() {
                // Those before it are made too, without a name: it keeps its place.
                let count = l.board.display(&key).map_or(0, |d| d.spaces.iter().filter(|s| !l.is_own(s.id)).count());
                let last = count + 1 >= o.place;
                let Some(made) = l.board.create(&key, if last { &o.name } else { "" }) else { break };
                id = last.then_some(made);
            }
            let Some(id) = id else { continue };
            if let (Member::Window(_), Some(i)) = (m, Identity::of(w)) {
                l.windows.push(i);
            }
            l.everywhere.retain(|&e| e != m);
            l.board.assign(m, id);
            if !o.name.is_empty() {
                l.board.rename(id, &o.name);
            }
            if o.shown && !show.contains(&id) {
                show.push(id);
            }
        }
        for id in show {
            self.local.iter_mut().for_each(|l| l.board.show_alone(id));
        }
        self.arrange();
        self.keep_local();
    }

    // --- Mission Control and the switcher ------------------------------------------------------

    /// Same as [`App::spaces_of`], with the Spaces of the screens in place of the desktop where they are. `screen`: the one
    /// where Mission Control is.
    pub(super) fn rooms_of(&self, places: &HashMap<Win, u128>, screen: Rect) -> (Vec<SpaceOf>, u128) {
        let (mut spaces, here) = self.spaces_of(places);
        let Some(l) = &self.local else { return (spaces, here) };
        let at = spaces.iter().position(|s| s.id == here).unwrap_or(0);
        let mut rooms: Vec<SpaceOf> = Vec::new();
        for s in l.board.displays().flat_map(|d| &d.spaces) {
            let (id, name, shown) = (marked(s.id), l.title(s.id), l.board.is_shown(s.id));
            rooms.push(SpaceOf { id, name, cards: Vec::new(), shown });
        }
        for mut card in mem::take(&mut spaces[at].cards) {
            let w = card.tabs[card.active].win;
            let m = card.gid.map_or(Member::Window(w), Member::Group);
            if let (Member::Window(_), Some(a)) = (m, l.away.iter().find(|a| a.win == w)) {
                card.tabs[0].at = (!w.minimized()).then_some(a.home);
            }
            let r = self.place_of(m).or(card.tabs[card.active].at);
            let there = l.board.space_of(m).or_else(|| r.and_then(|r| l.shown_at(r)));
            let there = there.and_then(|s| rooms.iter().position(|x| x.id == marked(s)));
            if let Some(room) = rooms.get_mut(there.unwrap_or(0)) {
                room.cards.push(card);
            }
        }
        let current = l.shown_at(screen).map_or(here, marked);
        spaces.splice(at..=at, rooms);
        (spaces, current)
    }

    /// Desktop of Windows of an entry of Mission Control.
    pub(super) fn desktop_of(&self, id: u128) -> u128 {
        if screen_space(id).is_some() { self.here() } else { id }
    }

    /// Goes from Mission Control to a Space: it changes behind it, and nothing is seen on the way.
    pub(super) fn overview_to_local(&mut self, id: SpaceId) {
        let key = self.local.as_ref().and_then(|l| l.board.display_of(id)).map(|d| d.key.clone());
        match self.show_local(id) {
            Ok(_) => {
                self.overview = None;
                self.hold_front(&key.unwrap_or_default(), Win(0));
            }
            Err(why) => self.overview_says(why),
        }
    }

    /// Makes a Space beside this one, without going there.
    pub(super) fn add_local(&mut self, beside: SpaceId) {
        let Some(l) = self.local.as_mut() else { return };
        let Some(key) = l.board.display_of(beside).map(|d| d.key.clone()) else { return };
        let made = l.board.create(&key, "");
        self.keep_local();
        self.refresh_overview();
        let Some(made) = made else { return self.overview_says(tr!("screen-spaces.too-many").into()) };
        if let Some(o) = self.overview.as_mut()
            && let Some(at) = o.spaces.iter().position(|s| s.id == marked(made))
        {
            o.select(at);
        }
        self.overview_says(tr!("spaces.new-hint").into());
    }

    pub(super) fn shift_local(&mut self, id: SpaceId, right: bool) -> bool {
        let moved = self.local.as_mut().is_some_and(|l| l.board.shift(id, right));
        self.keep_local();
        moved
    }

    pub(super) fn local_name(&self, id: SpaceId) -> String {
        self.local.as_ref().and_then(|l| l.board.space(id)).map(|s| s.name.clone()).unwrap_or_default()
    }

    /// Windows let go in Mission Control over a Space of a screen. False if this is not about one.
    pub(super) fn drop_on_screen(&mut self, held: &[Win], d: Onto) -> bool {
        let Some(o) = self.overview.as_ref() else { return false };
        let from = held.first().and_then(|&w| o.space_of(w)).unwrap_or(o.space().id);
        let to = match d {
            Onto::Space(to) => screen_space(to),
            Onto::NewSpace => {
                let beside = screen_space(from);
                let key = beside.and_then(|s| self.local.as_ref()?.board.display_of(s)).map(|d| d.key.clone());
                key.and_then(|k| self.local.as_mut()?.board.create(&k, ""))
            }
            _ => None,
        };
        let Some(to) = to else { return false };
        if screen_space(from).is_none() {
            // From another desktop of Windows, it comes to this one first.
            let here = self.here();
            let whole = self.group_of(held[0]).filter(|&g| self.whole(g, held));
            match whole {
                Some(g) => self.send_to_space(g, space::Destination::Known(here)),
                None => self.bring(held[0], from, space::Destination::Known(here), errand::Goal::Alone),
            }
            self.overview_says(tr!("mission-control.comes-here").into());
            return true;
        }
        let mut ran = Ok(Outcome::Done);
        let mut left = held.to_vec();
        while let Some(&w) = left.first() {
            let mates: Vec<Win> = match self.group_of(w) {
                Some(g) => left.iter().copied().filter(|&x| self.group_of(x) == Some(g)).collect(),
                None => vec![w],
            };
            left.retain(|x| !mates.contains(x));
            let same = from == marked(to);
            let m = match self.group_of(w) {
                // Let go in its own Space: out of its group.
                Some(_) if same => {
                    mates.iter().for_each(|&w| self.part(w, Why::Detached));
                    continue;
                }
                Some(g) if self.whole(g, &mates) => Some(Member::Group(self.groups[g].id)),
                Some(g) if mates.len() > 1 => {
                    let frame = self.groups[g].maximized.map_or(self.groups[g].frame, |x| x.before);
                    self.split_off(&mates, w, frame).map(Member::Group)
                }
                Some(_) => {
                    self.part(w, Why::Detached);
                    Some(Member::Window(w))
                }
                None => Some(Member::Window(w)),
            };
            if let Some(m) = m.filter(|_| !same) {
                ran = self.send_local(m, to);
            }
        }
        if let Err(why) = ran {
            self.overview_says(why);
        }
        true
    }

    /// Before a window goes to another desktop of Windows: it leaves the Spaces of the screens.
    pub(super) fn come_out(&mut self, w: Win) {
        let m = self.member_of(w);
        if self.is_member_away(m) {
            self.fetch_back(m);
        }
        if let Some(l) = self.local.as_mut() {
            l.board.forget(m);
        }
    }

    /// Name of the Space where this window waits, if it does.
    pub(super) fn away_in(&self, w: Win) -> Option<String> {
        let l = self.local.as_ref().filter(|_| self.is_away(w))?;
        l.board.space_of(self.member_of(w)).map(|s| l.title(s))
    }

    // --- Commands -----------------------------------------------------------------------------

    /// Screen that a command is about.
    fn aimed(&self) -> Option<String> {
        let l = self.local.as_ref()?;
        let front = win::foreground().root_owner();
        let r = match self.settings.screens.aimed {
            Aimed::Main => return l.screens.first().map(|k| k.seen.key.clone()),
            Aimed::Active if !is_shell(front) => front.rect().filter(|&r| Monitor::shows(r)),
            _ => None,
        };
        let r = r.unwrap_or_else(|| {
            let (x, y) = win::cursor();
            Rect::new(x, y, x + 1, y + 1)
        });
        l.key_at(r).map(str::to_owned)
    }

    /// Why a command about these Spaces cannot run now.
    pub(super) fn local_trouble(&self, id: Id) -> Option<&'static str> {
        let on = self.local.is_some();
        match id {
            Id::EnableScreenSpaces => on.then_some(tr!("screen-spaces.on-already")),
            Id::ScreenSpaces => None,
            _ => (!on).then_some(off()),
        }
    }

    /// What `move-window` and `toggle-everywhere` are about: the group in use, or the window in use last.
    fn member_in_use(&self) -> Result<Member, String> {
        let front = win::foreground().root_owner();
        let of = |w: Win| w.exists() && !self.is_away(w) && (self.group_of(w).is_some() || w.is_application());
        let last = self.local.as_ref().and_then(|l| l.last).filter(Identity::verified).map(|i| i.win);
        let ours = front.owner_ids().0 == std::process::id();
        let w = Some(front).filter(|&w| !ours && !is_shell(w) && of(w)).or(last.filter(|&w| ours && of(w)));
        let Some(w) = w else { return Err(tr!("windows.none-in-use").into()) };
        let m = self.member_of(w);
        if matches!(m, Member::Window(_)) && !self.welcomes(w) {
            return Err(tr!("screen-spaces.window-cannot-move").into());
        }
        Ok(m)
    }

    fn local_arg(&self, arg: Option<&Arg>) -> Result<SpaceId, String> {
        match (arg, &self.local) {
            (_, None) => Err(off().into()),
            (Some(Arg::ScreenSpace(id)), Some(l)) if l.board.display_of(*id).is_some() => Ok(*id),
            (Some(_), _) => Err(tr!("spaces.gone").into()),
            (None, _) => Err(tr!("choose.space-first").into()),
        }
    }

    pub(super) fn run_local(&mut self, id: Id, arg: Option<&Arg>, group: Option<u32>) -> Ran {
        if matches!(id, Id::EnableScreenSpaces | Id::DisableScreenSpaces) {
            return self.turn_screens(id == Id::EnableScreenSpaces);
        }
        self.take_stock();
        let key = self.aimed();
        let ends = self.settings.ends == Ends::Wrap;
        let Some((l, key)) = self.local.as_mut().zip(key) else { return Err(off().into()) };
        let shown = l.board.display(&key).map_or(0, |d| d.shown);
        match id {
            Id::NextScreenSpace | Id::PreviousScreenSpace => {
                let forward = id == Id::NextScreenSpace;
                let Some(to) = l.board.beside(&key, forward, ends) else {
                    return Err(if forward { tr!("screen-spaces.last") } else { tr!("screen-spaces.first") }.into());
                };
                self.go_to_local(to)
            }
            Id::SwitchScreenSpace => {
                let to = self.local_arg(arg)?;
                self.go_to_local(to)
            }
            Id::NewScreenSpace => {
                self.idle()?;
                let Some(l) = self.local.as_mut() else { return Err(off().into()) };
                match l.board.create(&key, "") {
                    Some(to) => self.go_to_local(to),
                    None => Err(tr!("screen-spaces.too-many").into()),
                }
            }
            Id::RemoveScreenSpace => {
                let of = self.local_arg(arg)?;
                self.remove_local(of)
            }
            Id::RenameScreenSpace => {
                let m = l.screens.iter().find(|k| k.seen.key == key).map(|k| k.monitor);
                let name = l.board.space(shown).map(|s| s.name.clone()).unwrap_or_default();
                if let Some(m) = m {
                    // A direct shortcut has no visible label to edit.
                    let x = m.work.l + m.work.w() / 2;
                    let y = m.work.t + m.work.h() / 3;
                    let half = scale(124, m.dpi);
                    let h = scale(18, m.dpi);
                    let at = rename::Label {
                        standalone: true,
                        centered: true,
                        ..rename::Label::new(
                            Rect::new(x - half, y - h, x + half, y + h),
                            self.theme.bar,
                            self.theme.text,
                        )
                    };
                    self.open_field(rename::Named::Local(shown), at, m.dpi, &name);
                }
                Ok(Outcome::Done)
            }
            Id::ScreenSpaceRight | Id::ScreenSpaceLeft => {
                if !l.board.shift(shown, id == Id::ScreenSpaceRight) {
                    return Err(tr!("screen-spaces.none-on-this-side").into());
                }
                self.keep_local();
                self.refresh_overview();
                Ok(Outcome::Done)
            }
            Id::GroupToScreenSpace | Id::WindowToScreenSpace => {
                let to = self.local_arg(arg)?;
                let m = match group.filter(|_| id == Id::GroupToScreenSpace) {
                    Some(gid) => Member::Group(gid),
                    None => self.member_in_use()?,
                };
                self.send_local(m, to)
            }
            Id::Everywhere => {
                let m = self.member_in_use()?;
                self.toggle_everywhere(m);
                Ok(Outcome::Done)
            }
            Id::LinkScreens => {
                l.board.linked = !l.board.linked;
                let on = l.board.linked;
                self.keep_local();
                self.say(if on { tr!("screen-spaces.linked") } else { tr!("screen-spaces.not-linked") });
                Ok(Outcome::Done)
            }
            Id::SpacesGoBack => self.spaces_go_back(),
            Id::ToggleFull => self.toggle_full(&key),
            Id::ShowAllWindows => {
                self.idle()?;
                self.show_all();
                Ok(Outcome::Done)
            }
            _ => Err(off().into()),
        }
    }

    /// Same as [`App::show_local`], and says where the user is.
    fn go_to_local(&mut self, to: SpaceId) -> Ran {
        let ran = self.show_local(to)?;
        if let Some(l) = self.local.as_ref().filter(|_| self.overview.is_none()) {
            let title = l.title(to);
            self.say(&title);
        }
        Ok(ran)
    }

    pub(super) fn remove_local(&mut self, of: SpaceId) -> Ran {
        self.idle()?;
        self.take_stock();
        let Some(l) = self.local.as_mut() else { return Err(off().into()) };
        match l.board.remove(of) {
            Ok(()) => {
                self.arrange();
                self.keep_local();
                self.refresh_overview();
                Ok(Outcome::Done)
            }
            Err(Kept::Unknown) => Err(tr!("spaces.gone").into()),
            Err(Kept::Last) => Err(tr!("screen-spaces.keep-one").into()),
            Err(Kept::NotEmpty) => Err(tr!("screen-spaces.not-empty").into()),
        }
    }

    pub(super) fn name_local(&mut self, of: SpaceId, name: &str) {
        if let Some(l) = self.local.as_mut() {
            l.board.rename(of, name);
        }
        self.keep_local();
        self.refresh_overview();
    }

    /// Moves a group, or a window, to a Space, on any screen.
    pub(super) fn send_local(&mut self, m: Member, to: SpaceId) -> Ran {
        self.idle()?;
        self.take_stock();
        let front = win::foreground().root_owner();
        let Some(l) = self.local.as_mut() else { return Err(off().into()) };
        let from = l.board.space_of(m).and_then(|s| l.board.display_of(s)).map(|d| d.key.clone());
        if l.board.space_of(m) == Some(to) {
            return Err(tr!("screen-spaces.already-there").into());
        }
        if let Member::Window(w) = m {
            l.windows.extend(Identity::of(w));
            // Its place, read before it leaves: a window that goes to another screen is placed there from it.
            if l.board.is_shown(to)
                && l.away.iter().chain(&l.back).all(|a| a.win != w)
                && let Some(home) = w.rect().filter(|&r| Monitor::shows(r))
            {
                l.away.push(Away { win: w, home, of: m, onto: None, asleep: false });
            }
        }
        l.everywhere.retain(|&e| e != m);
        if !l.board.assign(m, to) {
            return Err(tr!("spaces.gone").into());
        }
        self.arrange();
        self.redirect(m, to);
        if let Some(key) = from.filter(|_| self.is_member_away(m)) {
            if self.settings.follow && self.overview.is_none() {
                return self.go_to_local(to);
            }
            self.hold_front(&key, front);
        }
        self.keep_local();
        self.refresh_overview();
        Ok(Outcome::Done)
    }

    /// A window that waits for another screen: wherever TabSpace stops, it goes to that one.
    fn redirect(&mut self, m: Member, to: SpaceId) {
        let Some(l) = &self.local else { return };
        let (Some(a), Some(screen)) = (l.away.iter().find(|a| Member::Window(a.win) == m), l.monitor_of(to)) else {
            return;
        };
        let from = Monitor::at_rect(a.home);
        if from.full == screen.full {
            return;
        }
        let r = carry_over(a.home, (from.work, from.dpi), (screen.work, screen.dpi));
        let normal = r.offset(screen.full.l - screen.work.l, screen.full.t - screen.work.t);
        for e in self.journal.entries.iter_mut().filter(|e| e.win == a.win) {
            (e.rect, e.normal) = (r, normal);
        }
        self.save_journal();
    }

    fn toggle_everywhere(&mut self, m: Member) {
        let Some(l) = self.local.as_mut() else { return };
        let on = !l.everywhere.contains(&m);
        l.everywhere.retain(|&e| e != m);
        if on {
            l.board.forget(m);
            l.everywhere.push(m);
            if let Member::Window(w) = m {
                l.windows.extend(Identity::of(w));
            }
        }
        self.take_stock();
        self.arrange();
        self.keep_local();
        self.say(if on { tr!("screen-spaces.everywhere-on") } else { tr!("screen-spaces.everywhere-off") });
    }

    /// An order that has nobody to answer to: a refusal goes to the log.
    pub(super) fn tell_local(&mut self, order: impl FnOnce(&mut Self) -> Ran) {
        if let Err(why) = order(self) {
            self.diary.note(&format!("Spaces of the screens: {why}"));
        }
    }

    /// The Spaces that a command can be given.
    pub(super) fn local_offers(&self, id: Id, group: Option<u32>) -> Vec<palette::Offer> {
        let Some(l) = &self.local else { return Vec::new() };
        let not = group.filter(|_| id == Id::GroupToScreenSpace).and_then(|gid| l.board.space_of(Member::Group(gid)));
        let of = |s: SpaceId| {
            let n = l.board.members_of(s).count();
            let what = if n == 0 { tr!("mission-control.empty").to_owned() } else { trn!("screen-spaces.holds", n) };
            let detail = if l.board.is_shown(s) { tr!("screen-spaces.on-screen", content = what) } else { what };
            palette::Offer { title: l.title(s), detail, arg: Arg::ScreenSpace(s), win: None, sign: None }
        };
        let all = l.board.displays().flat_map(|d| &d.spaces).map(|s| s.id);
        all.filter(|&s| Some(s) != not && (id != Id::SwitchScreenSpace || !l.board.is_shown(s))).map(of).collect()
    }

    pub(super) fn local_title(&self, space: SpaceId) -> Option<String> {
        let l = self.local.as_ref()?;
        l.board.display_of(space).map(|_| l.title(space))
    }

    /// For the bench: numbers only.
    pub(super) fn dump_local(&self, s: &mut String) {
        let Some(l) = &self.local else { return };
        let _ = writeln!(
            s,
            "screens linked={} away={} back={} absent={}",
            l.board.linked,
            l.away.len(),
            l.back.len(),
            l.absent.len()
        );
        for d in l.board.displays() {
            let f = l.screens.iter().find(|k| k.seen.key == d.key).map(|k| k.monitor.full).unwrap_or_default();
            let _ = writeln!(s, "screen {},{},{},{} shown={}", f.l, f.t, f.r, f.b, d.shown);
            for sp in &d.spaces {
                let (home, full) = (sp.home.is_some(), l.is_own(sp.id));
                let _ = writeln!(s, "screen-space {} home={home} full={full} name={}", sp.id, sp.name);
                for m in l.board.members_of(sp.id) {
                    let (kind, n) = match m {
                        Member::Group(gid) => ("group", gid as isize),
                        Member::Window(w) => ("window", w.0),
                    };
                    let _ = writeln!(s, "screen-member {kind} {n} space={} away={}", sp.id, self.is_member_away(m));
                }
            }
        }
        for &m in &l.everywhere {
            let n = self.lead_of_member(m).map_or(0, |w| w.0);
            let _ = writeln!(s, "screen-everywhere {n}");
        }
    }
}

fn l_members(l: Option<&Local>) -> Vec<Member> {
    l.map_or_else(Vec::new, |l| l.board.members().iter().map(|m| m.0).collect())
}

/// Asks a window to go to another screen. Gives the rectangle it will have there.
fn relocate(w: Win, to: Rect) -> Rect {
    if w.zoomed() {
        // It is maximized again there. Until then, its normal place is the one of this screen.
        w.unminimize();
        w.place(to, ZOrder::Keep);
        w.show_async(SW_SHOWMAXIMIZED);
        let edges = w.margins();
        return edges.around(Monitor::at_rect(to).work);
    }
    // The first request changes its density, and then its size, if the screens differ. The second one has the last word.
    w.place(to, ZOrder::Keep);
    w.place(to, ZOrder::Keep);
    w.margins().around(to)
}

/// True for the desktop, the taskbar, and the list of Alt+Tab.
fn is_shell(w: Win) -> bool {
    w.0 == 0 || w.owner_ids().0 == win::shell().owner_ids().0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_members_are_read_back_and_a_damaged_line_is_left_out() {
        let id = Identity { win: Win(65_552), pid: 42, tid: 43, born: 133_000_000_000 };
        let all = [(Saved::Group(0xbeef), 3), (Saved::Window(id), 0)];
        let text: String = all.iter().copied().map(member_line).collect();
        assert_eq!(read_members(&text), all);
        let odd = format!("tabspace-spaces 1\nlinked false\ngroup\tzz\t1\nwindow\t1\t2\n{text}space\t1\t-\t0\tMail\n");
        assert_eq!(read_members(&odd), all);
    }
}
