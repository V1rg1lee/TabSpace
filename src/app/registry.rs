//! Registry of the grouped windows: identity, event hooks, look, peculiarities.

use super::*;
use crate::model::look::{Extent, Tint};
use crate::platform::icon::Icon;
use crate::platform::window::Identity;

/// Minimum delay between two icon reads: some titles change several times per second.
const ICON_EVERY: Duration = Duration::from_secs(1);

/// A window being closed is first announced hidden, then destroyed: wait before deciding.
const HIDDEN_FOR_REAL: Duration = Duration::from_millis(100);

/// Beyond this, a request to minimize or restore that had no effect is considered lost.
const LOST: Duration = Duration::from_secs(1);
/// Time given to a window to close, or to ask its question, before it may wait outside the screens again.
const CLOSING: Duration = Duration::from_secs(5);
/// Longest wait for a window to be back on a screen before it is asked to close all the same.
const BACK_FIRST: Duration = Duration::from_secs(1);

/// Presence of a grouped window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Presence {
    Here,
    /// Hidden for too short a time to know whether it is closing.
    Fading,
    Hidden,
    /// Destroyed, or number reused by another window.
    Gone,
}

/// Origin of a request to close, for the diagnostic log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    Cross,
    MiddleClick,
    Menu,
    /// With others.
    Together,
}

/// What the bar shows of a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Shown {
    pub name: String,
    pub title: String,
    icon_read: Instant,
}

#[derive(Debug)]
pub(super) struct Member {
    pub id: Identity,
    pub exe: String,
    pub class: String,
    pub title: String,
    /// Given by the user to its tab, empty if none. Never told to the application, nor written in the diagnostic log.
    pub name: String,
    pub tint: Option<Tint>,
    /// The one it has in its group, if each tab keeps its own.
    pub size: Option<Extent>,
    pub icon: Option<Icon>,
    icon_read: Instant,
    /// Fixed size: only its position is followed.
    pub rigid: bool,
    /// Application (mostly Electron) that refuses to leave room for the bar once maximized: it fills the
    /// screen as a normal window.
    pub stubborn: bool,
    /// Smallest visible size, as the application said it, or as it was seen to refuse less.
    pub least: (i32, i32),
    asked: Option<(Asked, Instant)>,
    /// First time the window was seen hidden.
    hidden: Option<Instant>,
    /// Requests on their way: their effect must not be taken for an action of the user.
    minimizing: Option<Instant>,
    restoring: Option<Instant>,
    /// Return to normal size requested: carried out after a minimization, it would make the window
    /// reappear.
    unzooming: Option<Instant>,
    /// Where it belongs, while it waits outside the screens behind the active tab.
    home: Option<Rect>,
    /// To be asked to close once it is back on a screen.
    leaving: Option<Instant>,
}

fn pending(t: Option<Instant>) -> bool {
    t.is_some_and(|t| t.elapsed() < LOST)
}

impl Member {
    pub fn shown(&self) -> Shown {
        Shown { name: self.name.clone(), title: self.title.clone(), icon_read: self.icon_read }
    }
    /// Its name if it has one, else its title.
    pub fn called(&self) -> &str {
        if self.name.is_empty() { &self.title } else { &self.name }
    }
    pub fn read(id: Identity) -> Self {
        let w = id.win;
        Self {
            id,
            exe: win::process_path(id.pid).unwrap_or_default(),
            class: w.class(),
            title: w.title(),
            name: String::new(),
            tint: None,
            size: None,
            icon: Icon::of(w),
            icon_read: Instant::now(),
            rigid: !w.resizable(),
            stubborn: false,
            least: (0, 0),
            asked: None,
            hidden: None,
            minimizing: None,
            restoring: None,
            unzooming: None,
            home: None,
            leaving: None,
        }
    }
    /// Brings back a window that waits outside the screens. The request is queued behind the one to leave.
    fn come_home(&mut self) {
        let Some(home) = self.home.take() else { return };
        let w = self.id.win;
        if w.minimized() { w.place_once_restored(home) } else { w.place(home, ZOrder::Keep) }
    }
    /// Reads the title again, and the icon if it is old. True if the bar must be redrawn.
    fn reread(&mut self) -> bool {
        let title = self.id.win.title();
        if title == self.title {
            return false;
        }
        self.title = title;
        if self.icon_read.elapsed() > ICON_EVERY {
            self.icon = Icon::of(self.id.win);
            self.icon_read = Instant::now();
        }
        true
    }
    /// What the user gave to it. Its group knows whether it is pinned.
    pub fn marks(&self) -> Marks {
        Marks { name: self.name.clone(), pinned: false, tint: self.tint, stack: None, size: self.size }
    }
    pub fn slot(&self) -> Slot {
        let Identity { win, pid, born, .. } = self.id;
        Slot { handle: win.0, pid, born, class: self.class.clone(), exe: self.exe.clone(), marks: self.marks() }
    }
    /// "window 0x… program.exe": enough to investigate, without title or folder.
    pub fn label(&self) -> String {
        format!("window {} {}", self.id.win.0, stem(&self.exe))
    }
    /// Request to close made by TabSpace, if there was one.
    pub fn request(&self) -> String {
        self.asked.map_or_else(
            || "TabSpace did not ask it to close".into(),
            |(who, t)| format!("TabSpace asked it to close ({who:?}) {} ms ago", t.elapsed().as_millis()),
        )
    }
}

#[derive(Debug)]
struct Hooks {
    handles: [HWINEVENTHOOK; 3],
    members: usize,
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for h in self.handles {
            // SAFETY: hook set by `Registry::enter` on this thread, removed only once.
            unsafe { UnhookWinEvent(h) };
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Registry {
    members: HashMap<Win, Member>,
    /// One set of hooks per watched thread, shared by its windows.
    hooks: HashMap<(u32, u32), Hooks>,
}

impl Registry {
    pub fn enter(&mut self, m: Member) {
        let (pid, tid) = (m.id.pid, m.id.tid);
        let hooks = self.hooks.entry((pid, tid)).or_insert_with(|| Hooks {
            handles: [
                hook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, pid, tid),
                hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE, pid, tid),
                hook(EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED, pid, tid),
            ],
            members: 0,
        });
        hooks.members += 1;
        self.members.insert(m.id.win, m);
    }
    /// Forgets a window. Its identifiers come from the registry: the window may already be dead.
    pub fn remove(&mut self, w: Win) -> Option<Member> {
        let m = self.members.remove(&w)?;
        let key = (m.id.pid, m.id.tid);
        if let Some(h) = self.hooks.get_mut(&key) {
            h.members -= 1;
            if h.members == 0 {
                self.hooks.remove(&key);
            }
        }
        Some(m)
    }
    pub fn get(&self, w: Win) -> Option<&Member> {
        self.members.get(&w)
    }
    /// Gives a window the name and the color of `m`. True if they were others.
    pub fn mark(&mut self, w: Win, m: &Marks) -> bool {
        let Some(o) = self.members.get_mut(&w) else { return false };
        o.size = m.size.or(o.size);
        let changed = (&o.name, o.tint) != (&m.name, m.tint);
        (o.name, o.tint) = (m.name.clone(), m.tint);
        changed
    }
    pub fn set_size(&mut self, w: Win, size: Extent) {
        if let Some(m) = self.members.get_mut(&w) {
            m.size = Some(size);
        }
    }
    pub fn hook_sets(&self) -> usize {
        self.hooks.len()
    }
    pub fn rigid(&self, w: Win) -> bool {
        self.members.get(&w).is_some_and(|m| m.rigid)
    }
    pub fn least(&self, w: Win) -> (i32, i32) {
        self.members.get(&w).map_or((0, 0), |m| m.least)
    }
    /// Asks an application for its smallest size. A slow one keeps the last one known.
    pub fn measure(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w).filter(|_| !w.hung())
            && let Some(least) = w.least_size()
        {
            m.least = least;
        }
    }
    /// The application was asked for less, and stayed at this size.
    pub fn refused_less(&mut self, w: Win, (width, height): (Option<i32>, Option<i32>)) {
        if let Some(m) = self.members.get_mut(&w) {
            m.least = (width.unwrap_or(m.least.0), height.unwrap_or(m.least.1));
        }
    }
    pub fn stubborn(&self, w: Win) -> bool {
        self.members.get(&w).is_some_and(|m| m.stubborn)
    }
    /// A slow response to a previous size request need not apply to a new user resize.
    pub fn retry_resize(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w).filter(|m| m.rigid && w.resizable()) {
            m.rigid = false;
        }
    }
    pub fn set_rigid(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.rigid = true;
        }
    }
    pub fn set_stubborn(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.stubborn = true;
        }
    }
    pub fn reread(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(Member::reread)
    }
    /// Asks the application to close its window; it may refuse or ask a question.
    ///
    /// The only place in the program that closes a window of another program.
    pub fn close(&mut self, w: Win, who: Asked) -> bool {
        let Some(m) = self.members.get_mut(&w).filter(|m| m.id.holds()) else { return false };
        m.asked = Some((who, Instant::now()));
        if m.home.is_some() {
            // Many applications note where their window is when it closes, and open there the next time. Windows may
            // hand them the request to close before the one to come back: see `close_returned`.
            m.leaving = Some(Instant::now());
            m.come_home();
        } else if m.leaving.is_none() {
            w.request_close();
        }
        true
    }
    /// Asks the windows that were to close, and are now back on a screen, to do it. True if others are on their way.
    pub fn close_returned(&mut self) -> bool {
        for m in self.members.values_mut() {
            let Some(since) = m.leaving else { continue };
            let w = m.id.win;
            if since.elapsed() > BACK_FIRST || w.minimized() || w.visible_rect().is_some_and(Monitor::shows) {
                m.leaving = None;
                if m.id.holds() {
                    w.request_close();
                }
            }
        }
        self.members.values().any(|m| m.leaving.is_some())
    }
    /// `place`, at the size of the window itself if it does not accept another one.
    pub fn sized(&self, w: Win, place: Rect) -> Rect {
        match w.visible_rect().filter(|_| self.rigid(w)) {
            Some(v) => Rect::new(place.l, place.t, place.l + v.w(), place.t + v.h()),
            None => place,
        }
    }
    /// True if the window was asked to close a moment ago: it stays where it belongs until then.
    pub fn is_closing(&self, w: Win) -> bool {
        self.members.get(&w).is_some_and(|m| m.asked.is_some_and(|(_, t)| t.elapsed() < CLOSING))
    }
    /// True if the window was sent outside the screens to wait there, whatever its application did with the request.
    pub fn waits_out(&self, w: Win) -> bool {
        self.members.get(&w).is_some_and(|m| m.home.is_some())
    }
    /// Notes where a window belongs, while it waits outside the screens, or that it is back.
    pub fn set_home(&mut self, w: Win, home: Option<Rect>) {
        if let Some(m) = self.members.get_mut(&w) {
            m.home = home;
        }
    }
    /// Brings back a window that waits outside the screens, if it does.
    pub fn bring_home(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.come_home();
        }
    }
    /// Brings back every window that waits outside the screens.
    pub fn bring_all_home(&mut self) {
        self.members.values_mut().for_each(Member::come_home);
    }
    /// Minimizes a window, unless already done or requested. True if a request was sent.
    pub fn minimize(&mut self, w: Win) -> bool {
        let Some(m) = self.members.get_mut(&w) else { return false };
        if pending(m.minimizing) || (w.minimized() && !pending(m.restoring)) {
            return false;
        }
        m.minimizing = Some(Instant::now());
        // Restored by someone else, it must not open outside the screens.
        m.come_home();
        w.minimize();
        true
    }
    /// Restores a window that is minimized, or about to be.
    pub fn unminimize(&mut self, w: Win) {
        let Some(m) = self.members.get_mut(&w) else { return };
        if !pending(m.restoring) && (w.minimized() || pending(m.minimizing)) {
            m.restoring = Some(Instant::now());
            w.unminimize();
        }
    }
    /// Brings a maximized window back to its normal size.
    pub fn unzoom(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.unzooming = Some(Instant::now());
        }
        w.unminimize();
    }
    /// The window is shown at its normal size. True if that answers a request.
    pub fn unzoomed(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(|m| m.unzooming.take().is_some())
    }
    /// True if the announced minimization answers our request.
    pub fn expected_minimize(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(|m| pending(m.minimizing.take()))
    }
    /// True if the announced restoration answers our request.
    pub fn expected_restore(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(|m| pending(m.restoring.take()) | pending(m.unzooming.take()))
    }
    /// True if a window is minimized without a recent request of TabSpace: the user has just done it. Windows says so only
    /// once the application is done with its own work.
    pub fn put_down(&self, w: Win) -> bool {
        let asked = |m: &Member| [m.minimizing, m.restoring, m.unzooming].into_iter().any(pending);
        w.minimized() && self.members.get(&w).is_some_and(|m| !asked(m))
    }
    /// True if a window is minimized or going to be.
    pub fn going_down(&self, w: Win) -> bool {
        w.minimized() || self.members.get(&w).is_some_and(|m| pending(m.minimizing))
    }
    pub fn presence(&mut self, w: Win) -> Presence {
        let Some(m) = self.members.get_mut(&w).filter(|m| m.id.holds()) else { return Presence::Gone };
        // While an application does not respond, Windows hides its window behind a copy of its own.
        if w.visible() || w.hung() {
            m.hidden = None;
            Presence::Here
        } else if m.hidden.get_or_insert_with(Instant::now).elapsed() < HIDDEN_FOR_REAL {
            Presence::Fading
        } else {
            Presence::Hidden
        }
    }
}
