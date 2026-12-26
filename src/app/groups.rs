//! Life of the groups: joining, leaving, dissolution, end of the program.

use super::*;
use crate::platform::window::Identity;
use registry::Presence;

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
            Self::Elevated => Some("This application runs as administrator: Windows does not allow moving it."),
            Self::Excluded => Some("This application is in the list of excluded applications."),
            Self::NoJournal => Some("The recovery journal could not be written: no window was changed."),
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
}

impl App {
    /// Prepares a window to join a group. The journal is written before any change.
    fn adopt(&mut self, w: Win) -> Result<(), Refusal> {
        if self.group_of(w).is_some() {
            return Err(Refusal::AlreadyGrouped);
        }
        if !w.is_top_level() || w.owner_ids().0 == std::process::id() {
            return Err(Refusal::NotAWindow);
        }
        if !isolation::may_touch(w) {
            return Err(Refusal::NotForTests);
        }
        let member = Member::read(Identity::of(w).ok_or(Refusal::Gone)?);
        if self.settings.excludes(&member.exe) {
            return Err(Refusal::Excluded);
        }
        if win::is_elevated(member.id.pid) {
            return Err(Refusal::Elevated);
        }
        let entry = w.snapshot().ok_or(Refusal::Gone)?;
        self.journal.entries.retain(|e| e.win != w);
        self.journal.entries.push(entry);
        if let Err(e) = self.journal.save(&journal_path()) {
            self.journal.entries.pop();
            self.diary.note(&format!("recovery journal cannot be written: {e}"));
            return Err(Refusal::NoJournal);
        }
        self.diary.note(&format!("joined: {} ({:?}, {:?})", member.label(), entry.show, entry.rect));
        self.reg.enter(member);
        Ok(())
    }

    fn admit(&mut self, w: Win) -> bool {
        let r = self.adopt(w);
        if let Err(why) = r {
            self.diary.note(&format!("refused: window {} ({why:?})", w.0));
            if let Some(text) = why.message() {
                self.notify(text);
            }
        }
        r.is_ok()
    }

    /// Forgets a window: hooks, icon and journal entry.
    fn release(&mut self, w: Win) {
        self.reg.remove(w);
        self.journal.entries.retain(|e| e.win != w);
        self.save_journal();
    }

    pub(super) fn save_journal(&self) {
        // A failure leaves entries in excess, without danger: they are checked before use.
        if let Err(e) = self.journal.save(&journal_path()) {
            self.diary.note(&format!("recovery journal cannot be updated: {e}"));
        }
    }

    pub(super) fn create(&mut self, wins: &[Win]) {
        self.form(wins, None, None);
        self.save_session();
    }

    /// Creates a group of at least two windows. `frame` and `active` come from a remembered group.
    pub(super) fn form(&mut self, wins: &[Win], active: Option<Win>, frame: Option<Rect>) -> Option<u32> {
        let taken: Vec<Win> = wins.iter().copied().filter(|&w| self.admit(w)).collect();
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
        let frame = frame.unwrap_or_else(|| {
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
        let frame = fit_below_bar(frame, m.work, self.bar_height(m.dpi));
        self.groups.push(Group {
            id,
            tabs,
            bar: create_window("TabSpaceBar", WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW),
            canvas: None,
            drawn: None,
            frame,
            settled: frame,
            maximized: None,
            unzooming: None,
            settling: false,
            minimized: false,
            fullscreen: false,
            interactive: false,
            following: false,
            parked: None,
            landing: None,
            froze: None,
            watch: None,
            bar_shown: false,
            tries: 0,
            hover: None,
            drop_hint: false,
        });
        let g = self.groups.len() - 1;
        self.diary.note(&format!("group {id} created with {} windows", self.groups[g].tabs.len()));
        self.groups[g].tabs.active().activate();
        self.align(g);
        self.show_bar(g, true);
        self.arm(g, Timer::Verify, SETTLE_MS);
        Some(id)
    }

    pub(super) fn join(&mut self, g: usize, w: Win) {
        if self.admit(w) {
            self.groups[g].tabs.push(w);
            self.select(g, w);
            self.align(g);
            self.arm(g, Timer::Verify, SETTLE_MS);
            self.save_session();
        }
    }

    /// Takes a window out of its group and lets it live. A group with a single window disappears.
    pub(super) fn leave(&mut self, w: Win, why: Why) {
        let Some(g) = self.group_of(w) else { return };
        self.note_departure(w, why);
        let gid = self.groups[g].id;
        if why == Why::Hidden {
            self.expect_back(g, w);
        } else if let Some(a) = self.waiting.iter_mut().find(|a| a.gid == Some(gid)) {
            a.remove(w.0);
        }
        let was_active = self.groups[g].tabs.active() == w;
        let (frame, lead) = (self.groups[g].frame, self.groups[g].parked);
        let away = |o: Win| lead.is_some_and(|lead| lead != o);
        if away(w) && why != Why::Destroyed {
            w.place(frame, ZOrder::Keep);
        }
        self.release(w);
        let others: Vec<Win> = self.groups[g].tabs.items().iter().copied().filter(|&o| o != w).collect();
        if let [] | [_] = others.as_slice() {
            for &o in &others {
                if away(o) {
                    o.place(frame, ZOrder::Keep);
                }
                self.release(o);
            }
            let gone = self.groups.remove(g);
            // SAFETY: bar created by `form`, destroyed only once.
            unsafe { DestroyWindow(gone.bar.hwnd()) };
            self.waiting.iter_mut().filter(|a| a.gid == Some(gid)).for_each(|a| a.gid = None);
        } else {
            self.groups[g].tabs.remove(w);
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
                self.groups[g].tabs.activate(front);
            }
            self.groups[g].tries = 0;
            self.refresh(g);
            self.arm(g, Timer::Settle, SETTLE_MS);
        }
        self.save_session();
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
        };
        self.diary.note(&format!("left: {}: {what}", m.label()));
    }

    pub(super) fn dissolve(&mut self, g: usize, why: Why) {
        let gid = self.groups[g].id;
        self.waiting.retain(|a| a.gid != Some(gid));
        for w in self.groups[g].tabs.items().to_vec() {
            self.leave(w, why);
        }
    }

    /// Drops the windows that are dead, hidden by their application, or whose number changed hands.
    pub(super) fn sweep(&mut self) {
        let all: Vec<Win> = self.groups.iter().flat_map(|g| g.tabs.items()).copied().collect();
        for w in all {
            match self.reg.presence(w) {
                Presence::Here => {}
                Presence::Fading => {
                    if let Some(g) = self.group_of(w) {
                        self.arm(g, Timer::Verify, SETTLE_MS);
                    }
                }
                Presence::Hidden => self.leave(w, Why::Hidden),
                Presence::Gone => self.leave(w, Why::Destroyed),
            }
        }
    }

    pub(super) fn detach(&mut self, w: Win) {
        if let Some(g) = self.group_of(w) {
            let frame = self.groups[g].frame;
            self.leave(w, Why::Detached);
            if w.zoomed() {
                w.unminimize();
            }
            w.place(frame.offset(48, 48), ZOrder::Keep);
            w.activate();
        }
    }

    /// Excludes an application: its windows leave their groups and will not come back.
    pub(super) fn exclude(&mut self, w: Win) {
        let Some(exe) = self.reg.get(w).map(|m| m.exe.clone()) else { return };
        self.settings.exclude(&exe);
        self.save_settings();
        let theirs: Vec<Win> = self
            .groups
            .iter()
            .flat_map(|g| g.tabs.items())
            .copied()
            .filter(|&o| self.reg.get(o).is_some_and(|m| self.settings.excludes(&m.exe)))
            .collect();
        for (i, o) in theirs.into_iter().enumerate() {
            let Some(g) = self.group_of(o) else { continue };
            let at = self.groups[g].frame.offset(48 * (i as i32 + 1), 48 * (i as i32 + 1));
            self.leave(o, Why::Excluded);
            if o.zoomed() {
                o.unminimize();
            }
            o.place(at, ZOrder::Keep);
        }
    }

    /// Creates a virtual desktop and moves the whole group there. Depends on undocumented interfaces.
    pub(super) fn send_to_new_space(&mut self, g: usize) {
        let wins = self.groups[g].tabs.items().to_vec();
        let Some(p) = Helper::prepare(&wins) else {
            return self.spaces_failed("creating the desktop");
        };
        self.journal.desktops.push(p.desktop);
        for (w, &from) in wins.iter().zip(&p.origins) {
            if let Some(e) = self.journal.entries.iter_mut().find(|e| e.win == *w && e.desktop == 0) {
                e.desktop = from;
            }
        }
        if self.journal.save(&journal_path()).is_ok() {
            let moves: Vec<(Win, u128)> = wins.iter().map(|&w| (w, p.desktop)).collect();
            if !Helper::send(&moves) {
                self.spaces_failed("moving to the desktop");
            }
        } else {
            // Without the journal, nothing would guarantee the return of the windows.
            self.journal.desktops.retain(|&d| d != p.desktop);
            Helper::remove(&[p.desktop], 0);
            self.notify("The recovery journal could not be written: the group was not moved.");
        }
    }

    fn spaces_failed(&mut self, step: &str) {
        self.spaces_ok = false;
        self.diary.note(&format!("virtual desktops: failure or timeout ({step}); feature disabled"));
        self.notify("Virtual desktops do not respond. Tabs keep working.");
    }

    pub(super) fn quit(&mut self) {
        self.close_picker();
        self.save_session_for_good();
        self.ending = true;
        for g in self.groups.drain(..) {
            // SAFETY: bar of this thread, destroyed only once.
            unsafe { DestroyWindow(g.bar.hwnd()) };
        }
        recovery::recover(&self.journal, &self.diary);
        self.journal = Journal::default();
        self.save_journal();
        self.diary.note("normal exit");
        self.tray(NIM_DELETE);
        // SAFETY: ends the message loop.
        unsafe { PostQuitMessage(0) };
    }
}
