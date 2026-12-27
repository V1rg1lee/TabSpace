//! Applications started from the "+" button: the window that opens joins the group.
//!
//! A program that starts promises nothing. It may announce itself with another window first, show a window that was
//! already open, or show nothing. Only a window that was not there before, of that very application, is taken.

use super::*;
use crate::model::app_id::{App as Known, AppId, Fit};
use crate::platform::identity::{self, Failure};
use crate::platform::window::Identity;
use errand::Goal as Then;
use space::{Destination, Reply};
use std::collections::HashSet;

const TICK_MS: u32 = 120;
/// Longest wait for a window.
const LONGEST: Duration = Duration::from_secs(30);
/// Same, once the application has shown a window that was already open.
const SHOWN: Duration = Duration::from_secs(6);
/// A first window that does not look like the usual ones may only announce the application.
const DOUBT: Duration = Duration::from_secs(3);
/// Applications of the saved workspaces offered at most.
const OFFERED: usize = 16;

/// Application on its way.
#[derive(Debug)]
struct Launch {
    gid: u32,
    app: Known,
    /// Windows that were there before.
    before: HashSet<Win>,
    seen: HashMap<Win, Instant>,
    since: Instant,
    /// It came to the front with a window that was already open.
    already: bool,
}

#[derive(Debug, Default)]
pub(super) struct Launches {
    waiting: Vec<Launch>,
    /// How the last one ended.
    said: String,
}

impl Launches {
    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
    pub fn dump(&self, s: &mut String) {
        let _ = writeln!(s, "startup {:?}", crate::platform::startup::state());
        let _ = writeln!(s, "launches waiting={} last={}", self.waiting.len(), self.said);
    }
}

/// True if both are the same application, whatever the kind of window.
fn same(a: &AppId, b: &AppId) -> bool {
    a.fit(b).is_some()
}

impl App {
    /// Applications of the tabs of a group, then those of the saved workspaces.
    pub(super) fn known_apps(&self, g: usize) -> (Vec<Known>, Vec<Known>) {
        let add = |mut all: Vec<Known>, a: Known| {
            if !all.iter().any(|b| same(&b.id, &a.id)) {
                all.push(a);
            }
            all
        };
        let here = self.groups[g].tabs.items().iter().filter_map(|&w| identity::describe(w)).fold(Vec::new(), add);
        let saved = profiles::shelf().0.into_iter().flat_map(|s| s.profile.rooms).flat_map(|room| room.sets);
        let mut others = saved
            .flat_map(|g| g.apps)
            .filter(|a| a.id.is_usable() && !here.iter().any(|b| same(&b.id, &a.id)))
            .fold(Vec::new(), add);
        others.sort_by_key(|a| a.id.label().to_lowercase());
        others.truncate(OFFERED);
        (here, others)
    }

    /// Asks for a program, then opens it in group `gid`.
    pub(super) fn choose_program(&mut self, gid: u32) {
        self.ask(move || Reply::Program(gid, files::program()));
    }

    pub(super) fn program_chosen(&mut self, gid: u32, path: &Path) {
        let Some(program) = path.file_name().and_then(|n| n.to_str()) else { return };
        let id = AppId { program: program.to_owned(), ..AppId::default() };
        let place = path.to_string_lossy().into_owned();
        self.open_in(gid, Known { id, place, launch: true, marks: Marks::default() });
    }

    /// Starts an application whose window will join group `gid`.
    pub(super) fn open_in(&mut self, gid: u32, app: Known) {
        if self.index(gid).is_none() {
            return;
        }
        let name = app.id.label();
        if self.is_restoring() || self.launches.waiting.iter().any(|l| same(&l.app.id, &app.id)) {
            // Two at once: the window of one could be taken for the window of the other.
            return self.tell_launch(&format!("{name} is not started: one thing at a time"));
        }
        let Some(how) = identity::find(&app) else {
            return self.tell_launch(&format!("{name} was not found on this computer"));
        };
        self.diary.note(&format!("starting {} for group {gid}", app.id.program));
        let before = win::applications().into_iter().chain(win::applications_elsewhere()).collect();
        let key = app.id.clone();
        let (seen, since) = (HashMap::new(), Instant::now());
        self.launches.waiting.push(Launch { gid, app, before, seen, since, already: false });
        self.ask(move || Reply::Opened(key, identity::start(&how)));
        self.arm_shared(Shared::Launch, TICK_MS);
    }

    /// The program started, which says nothing yet, or could not.
    pub(super) fn program_opened(&mut self, id: &AppId, done: Result<(), Failure>) {
        let Err(why) = done else { return };
        self.launches.waiting.retain(|l| l.app.id != *id);
        let name = id.label();
        self.tell_launch(&match why {
            Failure::NeedsAdministrator => format!("{name} needs administrator rights: start it yourself"),
            Failure::Refused => format!("Windows could not start {name}"),
            Failure::NotForTests => format!("{name} is not started by a test"),
        });
    }

    /// Looks for the windows that are awaited.
    pub(super) fn step_launches(&mut self) {
        if self.is_restoring() {
            // It would take the same windows.
            self.launches.waiting.clear();
        }
        if self.launches.is_empty() {
            return;
        }
        let front = win::foreground();
        let new: Vec<Win> = win::applications().into_iter().filter(|w| isolation::may_touch(*w)).collect();
        let busy = self.drag.is_some() || self.overview.is_some() || win::mouse_held();
        let mut left = Vec::new();
        for mut l in mem::take(&mut self.launches.waiting) {
            let Some(g) = self.index(l.gid) else {
                self.launches.said = "the group is gone".into();
                continue;
            };
            for w in new.iter().filter(|w| !l.before.contains(w)) {
                l.seen.entry(*w).or_insert_with(Instant::now);
            }
            // A program chosen by its file: nothing is known about its windows.
            let fresh = l.app.id.class.is_empty();
            let fits = |w: &Win| {
                let Some(since) = l.seen.get(w) else { return false };
                let old = since.elapsed() > DOUBT;
                let sure = identity::app_of(*w)
                    .and_then(|id| l.app.id.fit(&id))
                    .is_some_and(|f| f == Fit::Same || old || fresh);
                sure && (old || w.resizable() || w.zoomed()) && self.group_of(*w).is_none()
            };
            let found = new.iter().copied().find(fits);
            let shows = |w: Win| l.before.contains(&w) && identity::app_of(w).is_some_and(|id| same(&l.app.id, &id));
            // The tab in use is in front before anything happens.
            l.already |= front != self.groups[g].tabs.active() && shows(front);
            let name = l.app.id.label();
            match found.and_then(Identity::of) {
                Some(_) if busy || self.is_busy(g) => left.push(l),
                Some(id) => self.take_started(l.gid, id.win, &name),
                None if l.since.elapsed() > if l.already { SHOWN } else { LONGEST } => self.tell_launch(&if l.already {
                    format!("{name} showed a window that was already open. \u{201c}Add open windows\u{201d} can bring it here")
                } else {
                    format!("{name} opened no new window")
                }),
                None => left.push(l),
            }
        }
        self.launches.waiting.extend(left);
        if !self.launches.is_empty() {
            self.arm_shared(Shared::Launch, TICK_MS);
        }
    }

    fn take_started(&mut self, gid: u32, w: Win, name: &str) {
        let (Some(g), here) = (self.index(gid), self.here()) else { return };
        let there = self.groups[g].space;
        if there != 0 && there != here {
            // The user went to another Space meanwhile.
            self.bring(w, here, Destination::Known(there), Then::Group(gid));
        } else {
            self.add_all(&[w], gid);
            if let Some(g) = self.group_of(w) {
                self.select(g, w);
            }
        }
        self.launches.said = format!("{name} joined");
        self.diary.note(&format!("window {} of the started application joins group {gid}", w.0));
    }

    fn tell_launch(&mut self, text: &str) {
        self.launches.said = text.to_owned();
        self.notify(&format!("{text}."));
    }
}
