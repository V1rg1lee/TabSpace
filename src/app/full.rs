//! A Space of its own for an application in full screen, on its screen. Off, and chosen one application at a time.
//!
//! The window never moves for that: a Space is made around it, and the others leave the screen. When the full screen
//! ends, what this Space holds goes back where the application was, and the Space goes away. Only TabSpace's own Spaces
//! are concerned: no desktop of Windows is ever made, or removed.
//!
//! Nothing is asked of the application, and nothing is polled: a hook on its process tells that something moved.

use super::*;
use crate::model::board::SpaceId;
use crate::model::vm::{self, Guest};
use local::Member;
use overview::shown_name;
use run::Ran;

/// A film that starts, or a window that is being opened, goes through several states.
const ENTER_MS: u32 = 1000;
/// Going back is what the user waits for.
const LEAVE_MS: u32 = 250;
/// The warning about the keyboard stays a little longer than the others.
const WARN_MS: u32 = 6000;

/// Space made for a full screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Own {
    pub space: SpaceId,
    /// Where its application was. 0: it belonged to no Space.
    pub from: SpaceId,
}

/// Processes followed because one of their windows may take the whole screen.
#[derive(Debug, Default)]
pub(super) struct Followed {
    hooks: Vec<(u32, HWINEVENTHOOK)>,
    /// Programs whose user was told about the keyboard.
    warned: Vec<&'static str>,
}

impl Drop for Followed {
    fn drop(&mut self) {
        for (_, h) in self.hooks.drain(..) {
            // SAFETY: a hook set by this thread, released once.
            unsafe { UnhookWinEvent(h) };
        }
    }
}

/// Lines of the file, beside those of the board.
pub(super) fn read_own(text: &str) -> Vec<Own> {
    let one = |line: &str| match line.split('\t').collect::<Vec<_>>()[..] {
        ["full", space, from] => Some(Own { space: space.parse().ok()?, from: from.parse().ok()? }),
        _ => None,
    };
    text.lines().filter_map(one).collect()
}

/// Virtual machine or remote session shown by this program. The bench gives these names to its own windows.
pub(super) fn guest_of(path: &str) -> Option<&'static Guest> {
    let name = Path::new(path).file_name()?.to_str()?;
    vm::of(if isolation::is_test() { name.strip_prefix("test-").unwrap_or(name) } else { name })
}

impl App {
    /// True if the user gave a Space of its own to the full screen of this application.
    fn wants_full(&self, w: Win) -> bool {
        self.local.is_some()
            && !self.settings.screens.full().is_empty()
            && win::process_path(w.owner_ids().0).is_some_and(|exe| self.settings.screens.gives_full(&exe))
    }

    /// Follows the process of the window in front, if it may take a Space of its own.
    pub(super) fn follow_full(&mut self, w: Win) {
        if !self.wants_full(w) || !self.welcomes(w) {
            return;
        }
        let pid = w.owner_ids().0;
        let known = |f: &Followed| f.hooks.iter().any(|h| h.0 == pid);
        if self.local.as_ref().is_some_and(|l| !known(&l.followed)) {
            let h = hook_full(pid);
            if h.is_null() {
                return self.diary.note("the full screen of an application cannot be followed");
            }
            self.local.iter_mut().for_each(|l| l.followed.hooks.push((pid, h)));
        }
        self.arm_shared(Shared::Full, ENTER_MS);
    }

    /// Something moved, or went away, in a process that is followed.
    pub(super) fn full_moved(&mut self, w: Win) {
        let Some(l) = &self.local else { return };
        let own = l.board.space_of(self.member_of(w)).is_some_and(|s| l.own.iter().any(|o| o.space == s));
        if own && self.is_away(w) {
            self.turn_back(w);
        }
        if own && w.rect().is_some_and(Monitor::shows) && !w.covers_screen() && !self.is_away(w) {
            // It ended its full screen on its way back: the whole screen is no longer its place.
            self.local.iter_mut().for_each(|l| l.back.retain(|b| b.win != w));
        }
        if own || !w.exists() {
            self.arm_shared(Shared::Full, LEAVE_MS);
        } else if w == win::foreground() {
            // Each move starts the wait again: only a full screen that stays counts.
            self.arm_shared(Shared::Full, ENTER_MS);
        }
    }

    /// Looks at the full screens there are, once nothing moves any more.
    pub(super) fn check_full(&mut self) {
        if self.local.is_none() {
            return;
        }
        if self.idle().is_err() {
            return self.arm_shared(Shared::Full, ENTER_MS);
        }
        self.end_full();
        self.enter_full(win::foreground().root_owner());
        if let Some(l) = self.local.as_mut() {
            // A number of process may be given again: it is followed again when one of its windows comes to the front.
            l.followed.hooks.retain(|&(pid, h)| {
                let alive = win::process_path(pid).is_some();
                if !alive {
                    // SAFETY: a hook set by this thread, released once.
                    unsafe { UnhookWinEvent(h) };
                }
                alive
            });
        }
    }

    /// The window in front covers its screen: a Space is made around it.
    fn enter_full(&mut self, w: Win) {
        if !self.wants_full(w) || !self.welcomes(w) || !w.covers_screen() || w.cloaked() || self.is_away(w) {
            return;
        }
        if win::exclusive_full_screen() {
            // The program owns the screen: moving anything could make it lose the picture.
            return self.diary.note("exclusive full screen: left alone");
        }
        self.take_stock();
        let m = self.member_of(w);
        let Some(at) = w.visible_rect() else { return };
        let Some(l) = self.local.as_mut() else { return };
        let before = l.board.space_of(m);
        if l.everywhere.contains(&m) || before.is_some_and(|s| l.is_own(s)) {
            return;
        }
        let Some(key) = l.key_at(at).map(str::to_owned) else { return };
        let exe = win::process_path(w.owner_ids().0).unwrap_or_default();
        let guest = guest_of(&exe);
        let name = guest.map_or_else(|| shown_name(stem(&exe)), |g| g.name.to_owned());
        let Some(space) = l.board.create_beside(&key, &name) else {
            return self.diary.note("no room for the Space of a full screen");
        };
        if let (Member::Window(_), Some(id)) = (m, Identity::of(w)) {
            l.windows.retain(|i| i.win != w);
            l.windows.push(id);
        }
        l.board.assign(m, space);
        l.board.use_now(m);
        l.board.show_alone(space);
        l.own.push(Own { space, from: before.unwrap_or(0) });
        l.last_own = space;
        self.diary.note("a full screen has its own Space");
        self.arrange();
        self.keep_local();
        self.refresh_overview();
        if let Some(g) = guest {
            self.warn_about(g);
        }
    }

    /// Said once for each program: a captured keyboard keeps the shortcuts of TabSpace too.
    fn warn_about(&mut self, g: &'static Guest) {
        let Some(l) = self.local.as_mut().filter(|l| !l.followed.warned.contains(&g.name)) else { return };
        l.followed.warned.push(g.name);
        let text = match g.release() {
            Some(k) => ui_tr!("full-screens.warning.keys", name = g.name, keys = k),
            None => ui_tr!("full-screens.warning", name = g.name),
        };
        self.warn(&text, WARN_MS);
    }

    /// Ends the Spaces whose application is no longer in full screen. What they hold goes back.
    fn end_full(&mut self) {
        self.take_stock();
        let Some(l) = &self.local else { return };
        // Away or minimized, nothing can be read: it stays as it was.
        let holds = |m: Member| {
            self.is_member_away(m)
                || self.lead_of_member(m).is_some_and(|w| w.minimized() || w.cloaked() || w.covers_screen())
        };
        let over = |o: &&Own| !l.board.members_of(o.space).any(holds);
        let over: Vec<Own> = l.own.iter().filter(over).copied().collect();
        if over.is_empty() {
            return;
        }
        for o in over {
            self.end_own(o);
        }
        self.arrange();
        self.keep_local();
        self.refresh_overview();
    }

    /// The Space of a full screen goes away: nothing is lost with it.
    fn end_own(&mut self, o: Own) {
        let Some(l) = self.local.as_mut() else { return };
        l.own.retain(|x| x.space != o.space);
        let Some(d) = l.board.display_of(o.space) else { return };
        let (key, shown) = (d.key.clone(), d.shown == o.space);
        // Its place of before may have been removed, or be on another screen by now.
        let others = d.spaces.iter().map(|s| s.id).filter(|&s| s != o.space && !l.is_own(s));
        let to = Some(o.from).filter(|&s| l.board.display_of(s).is_some()).or_else(|| others.clone().next());
        let to = to.or_else(|| l.board.create(&key, ""));
        let Some(to) = to else { return };
        for m in l.board.members_of(o.space).collect::<Vec<_>>() {
            if o.from == 0 && matches!(m, Member::Window(_)) && !self.settings.screens.every_window {
                // It belonged to no Space: visible everywhere, as before.
                l.board.forget(m);
            } else {
                l.board.assign(m, to);
            }
        }
        if shown {
            l.board.show_alone(to);
        }
        if l.board.remove(o.space).is_ok() {
            self.diary.note("a full screen is over: its Space went away");
        }
    }

    /// Goes between the full screen and what the user left for it, on the screen aimed at. Without one there, takes the
    /// last one used.
    pub(super) fn toggle_full(&mut self, key: &str) -> Ran {
        let Some(l) = &self.local else { return Err(local::off().into()) };
        let shown = l.board.display(key).map_or(0, |d| d.shown);
        let to = match l.own.iter().find(|o| o.space == shown) {
            Some(o) => {
                let d = l.board.display(key);
                let near = || d?.spaces.iter().map(|s| s.id).find(|&s| !l.is_own(s));
                Some(o.from).filter(|&s| l.board.display_of(s).is_some_and(|d| d.key == key)).or_else(near)
            }
            None => {
                let here = |o: &&Own| l.board.display_of(o.space).is_some_and(|d| d.key == key);
                let last = l.own.iter().find(|o| o.space == l.last_own);
                last.filter(here).or(l.own.iter().rfind(here)).or(last).or(l.own.last()).map(|o| o.space)
            }
        };
        match to {
            Some(to) => self.show_local(to),
            None => Err(tr!("full-screens.none-left").into()),
        }
    }

    /// The list of these applications changed: those that are no longer in it lose their Space.
    pub(super) fn full_changed(&mut self) {
        let Some(l) = &self.local else { return };
        let kept =
            |o: &Own| l.board.members_of(o.space).filter_map(|m| self.lead_of_member(m)).any(|w| self.wants_full(w));
        let gone: Vec<Own> = l.own.iter().filter(|o| !kept(o)).copied().collect();
        let any = !gone.is_empty();
        for o in gone {
            self.end_own(o);
        }
        if any {
            self.arrange();
            self.keep_local();
        }
        self.arm_shared(Shared::Full, ENTER_MS);
    }
}

/// Moves and ends of the windows of a process.
fn hook_full(pid: u32) -> HWINEVENTHOOK {
    let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
    let (first, last) = (EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE);
    // SAFETY: out-of-context callback, so run on this thread by its message loop.
    unsafe { SetWinEventHook(first, last, ptr::null_mut(), Some(on_full_event), pid, 0, flags) }
}

unsafe extern "system" fn on_full_event(_: HWINEVENTHOOK, ev: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    let told = matches!(ev, EVENT_OBJECT_DESTROY | EVENT_OBJECT_HIDE | EVENT_OBJECT_SHOW | EVENT_OBJECT_LOCATIONCHANGE);
    if told && object == 0 && child == 0 && !h.is_null() {
        dispatch(Event::Full(Win::from_hwnd(h)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spaces_of_full_screens_are_read_beside_those_of_the_board() {
        let text = "tabspace-spaces 1\nlinked false\nscreen\tA\t2\tMain\nfull\t2\t1\nfull\tx\t1\nfull\t3\nwindow\t1\t2\t3\t4\t2\n";
        assert_eq!(read_own(text), [Own { space: 2, from: 1 }]);
    }
}
