//! Saved workspaces: their files, what goes into them, and what a restoration would do.
//!
//! Nothing here moves or changes a window.

#![forbid(unsafe_code)]

use super::*;
use crate::model::app_id::{App as Program, AppId};
use crate::model::profile::{self, Fault, MAX_BYTES, Origin, Profile, Room, Set};
use crate::model::restore::{self as plan, Blocked, Candidate, Options, Owner, Plan, Seat};
use crate::platform::{identity, screens};
use space::{Reply, precise};
use std::collections::HashSet;

fn folder() -> PathBuf {
    state_dir().join("profiles")
}

fn path_of(stem: &str) -> PathBuf {
    folder().join(format!("{stem}.txt"))
}

pub(super) fn exists(stem: &str) -> bool {
    path_of(stem).is_file()
}

/// Saved profile, and the name of its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stored {
    pub stem: String,
    pub profile: Profile,
}

/// Reads a file that may be anything, without loading a huge one.
pub(super) fn read_file(path: &Path, origin: Origin) -> Result<Profile, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_BYTES as u64 {
        return Err(Fault::TooLarge.to_string());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| Fault::NotAProfile.to_string())?;
    Profile::parse(&text, origin).map_err(|e| e.to_string())
}

/// Every saved profile by name, and how many files could not be read. Those are left as they are.
pub(super) fn shelf() -> (Vec<Stored>, usize) {
    let (mut all, mut unreadable) = (Vec::new(), 0);
    for path in fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()) {
        let Some(stem) =
            path.file_stem().and_then(|s| s.to_str()).filter(|_| path.extension().is_some_and(|e| e == "txt"))
        else {
            continue;
        };
        match read_file(&path, Origin::Local) {
            Ok(profile) => all.push(Stored { stem: stem.to_owned(), profile }),
            Err(_) => unreadable += 1,
        }
    }
    all.sort_by_cached_key(|s| (s.profile.name.to_lowercase(), s.stem.clone()));
    (all, unreadable)
}

/// What is to be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Scope {
    Group(u32),
    Spaces(Vec<u128>),
}

/// Why the open windows are being looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Need {
    Save(Scope, String),
    Update(String),
    /// Shows what a restoration would do. `now`: does it at once, as the command line asks.
    Restore {
        stem: String,
        options: Options,
        now: bool,
    },
}

/// Restoration being prepared, as shown to the user.
#[derive(Debug)]
pub(super) struct Draft {
    pub profile: Profile,
    pub open: Vec<Candidate>,
    pub options: Options,
    pub plan: Plan,
}

impl App {
    /// Shows what the restoration of this workspace would do, with what its page allows.
    pub(super) fn prepare(&mut self, stem: String) {
        if let Some(p) = self.stored(&stem) {
            let options = Options { launch: p.launch, create: p.create_spaces, regroup: false };
            self.survey(Need::Restore { stem, options, now: false });
        }
    }

    /// Looks where every window is, then does what is needed. The answer comes later: see [`Self::surveyed`].
    pub(super) fn survey(&mut self, need: Need) {
        self.sweep();
        self.layout = Layout::read();
        let free = |w: &Win| self.group_of(*w).is_none() && isolation::may_touch(*w);
        let wins: Vec<Win> =
            win::applications().into_iter().chain(win::applications_elsewhere()).filter(free).collect();
        if !self.spaces_ok {
            return self.surveyed(need, None);
        }
        self.ask(move || {
            let at = Helper::locate(&wins);
            Reply::Surveyed(need, at.map(|at| wins.into_iter().zip(at).collect()))
        });
    }

    /// `at`: desktops of the windows outside any group, if Windows told them.
    pub(super) fn surveyed(&mut self, need: Need, at: Option<Vec<(Win, u128)>>) {
        let here = self.here();
        // Without an answer, only what is on screen is sure. A hidden window on no precise desktop is asleep.
        let at = at.unwrap_or_else(|| win::applications().into_iter().map(|w| (w, here)).collect());
        let sure = |&(w, d): &(Win, u128)| {
            let at = if d == 0 && !w.cloaked() { here } else { d };
            (at != 0 || !w.cloaked()).then_some((w, at))
        };
        let free: Vec<(Win, u128)> =
            at.iter().filter_map(sure).filter(|x| x.0.exists() && self.group_of(x.0).is_none()).collect();
        match need {
            Need::Save(scope, name) => {
                let rooms = self.rooms(&scope, &free);
                let rules = self.rules_about(&rooms);
                self.keep(None, Profile { name, rooms, rules, ..Profile::default() });
            }
            Need::Update(stem) => self.update(&stem, &free),
            Need::Restore { stem, options, now } => {
                let Some(profile) = self.stored(&stem) else { return };
                let open = self.candidates(&free);
                let draft = Draft { plan: self.planned(&profile, &open, options), profile, open, options };
                if now {
                    self.apply(draft);
                } else {
                    self.show_draft(draft);
                }
            }
        }
    }

    pub(super) fn stored(&self, stem: &str) -> Option<Profile> {
        match read_file(&path_of(stem), Origin::Local) {
            Ok(p) => Some(p),
            Err(e) => {
                self.notify(&tr!("workspaces.unreadable", why = e));
                None
            }
        }
    }

    /// Writes a profile, in its own file or in a new one with a name that no other has.
    pub(super) fn keep(&mut self, stem: Option<&str>, mut p: Profile) {
        if p.apps() == 0 {
            return self.notify(tr!("workspaces.nothing-to-save"));
        }
        let (all, _) = shelf();
        let others: Vec<&str> =
            all.iter().filter(|s| Some(s.stem.as_str()) != stem).map(|s| s.profile.name.as_str()).collect();
        p.name = profile::free_name(&p.name, &others);
        let new = stem.is_none();
        let stem = stem.map_or_else(|| profile::file_stem(&p.name, |n| path_of(n).exists()), str::to_owned);
        match persist::replace(&path_of(&stem), &p.to_text()) {
            Ok(()) => {
                self.diary.note(&format!("workspace saved: {} application(s)", p.apps()));
                self.shelf_changed(Some(&stem), new);
            }
            Err(e) => {
                self.diary.note(&format!("workspace cannot be saved: {e}"));
                self.notify(tr!("workspaces.not-saved"));
            }
        }
    }

    /// Changes a saved profile without looking at the windows.
    pub(super) fn edit(&mut self, stem: &str, change: impl FnOnce(&mut Profile)) {
        if let Some(mut p) = self.stored(stem) {
            change(&mut p);
            self.keep(Some(stem), p);
        }
    }

    pub(super) fn duplicate(&mut self, stem: &str) {
        if let Some(p) = self.stored(stem) {
            self.keep(None, p);
        }
    }

    /// Deletes the file of a profile. The user has confirmed it; no window is concerned.
    pub(super) fn delete_profile(&mut self, stem: &str) {
        if let Err(e) = fs::remove_file(path_of(stem)) {
            self.diary.note(&format!("workspace cannot be deleted: {e}"));
            self.notify(tr!("workspaces.not-deleted"));
        }
        if !exists(stem) {
            // Its shortcuts go with it: the next workspace of this name is another one.
            let stem = stem.to_owned();
            self.set(|s| s.forget_workspace(&stem));
        }
        self.shelf_changed(None, false);
    }

    /// Finds a profile by its name, as the command line gives it.
    pub(super) fn named_profile(&self, name: &str) -> Option<String> {
        let all = shelf().0;
        all.iter().find(|s| s.profile.name.eq_ignore_ascii_case(name.trim())).map(|s| s.stem.clone())
    }

    pub(super) fn import(&mut self, path: &Path) {
        match read_file(path, Origin::Imported) {
            Ok(p) => self.keep(None, p),
            Err(e) => self.notify(&tr!("workspaces.not-imported", why = e)),
        }
    }

    pub(super) fn export(&self, stem: &str, to: &Path) {
        let Some(p) = self.stored(stem) else { return };
        if let Err(e) = fs::write(to, p.for_export().to_text()) {
            self.diary.note(&format!("workspace cannot be exported: {:?}", e.kind()));
            self.notify(tr!("workspaces.not-exported"));
        }
    }

    // --- What goes into a profile ---------------------------------------------------------------

    fn rooms(&self, scope: &Scope, free: &[(Win, u128)]) -> Vec<Room> {
        match scope {
            Scope::Group(gid) => {
                let set = self.index(*gid).and_then(|g| self.set_of(&self.groups[g]));
                set.map(|s| Room { space: None, sets: vec![s] }).into_iter().collect()
            }
            Scope::Spaces(ids) => ids.iter().map(|&id| self.room(id, free)).filter(|r| !r.sets.is_empty()).collect(),
        }
    }

    fn room(&self, id: u128, free: &[(Win, u128)]) -> Room {
        let here = self.here();
        let on = |space: u128| space == id || space == 0 && id == here;
        let groups = self.groups.iter().filter(|g| on(g.space)).filter_map(|g| self.set_of(g));
        let alone = free.iter().filter(|x| x.1 == id).filter_map(|x| self.set_alone(x.0));
        let named = self.layout.iter().flat_map(Layout::desktops).find(|d| d.id == id);
        Room {
            space: named.map(|d| session::Space { id: d.id, name: d.name.clone() }),
            sets: groups.chain(alone).collect(),
        }
    }

    /// The application of a tab, with what the user gave to it.
    fn described(&self, w: Win) -> Option<Program> {
        let mut app = identity::describe(w)?;
        app.marks = self.reg.get(w)?.marks();
        if let Some(g) = self.group_of(w) {
            app.marks.pinned = self.groups[g].tabs.is_pinned(w);
            app.marks.stack = self.groups[g].tabs.stack_of(w).map(|s| s.id);
        }
        Some(app)
    }

    fn set_of(&self, g: &Group) -> Option<Set> {
        let frame = g.maximized.map_or(g.frame, |m| m.before);
        let known: Vec<(Win, Program)> = g.tabs.items().iter().filter_map(|&w| Some((w, self.described(w)?))).collect();
        let active = known.iter().position(|k| k.0 == g.tabs.active()).unwrap_or(0);
        let split = g.split.as_ref().and_then(|s| s.map(|w| known.iter().position(|k| k.0 == w)));
        let apps: Vec<Program> = known.into_iter().map(|k| k.1).collect();
        (!apps.is_empty()).then(|| Set {
            name: g.name.clone(),
            look: g.look.clone(),
            frame,
            screen: screens::at(g.frame),
            on_screen: self.on_screen(local::Member::Group(g.id)),
            maximized: g.maximized.is_some(),
            active,
            split,
            stacks: g.tabs.stacks().to_vec(),
            apps,
        })
    }

    /// A window outside any group. Those that nobody could put back are left out.
    fn set_alone(&self, w: Win) -> Option<Set> {
        let pid = w.owner_ids().0;
        if self.settings.excludes(&win::process_path(pid)?) || win::is_elevated(pid) || w.fullscreen() {
            return None;
        }
        if self.is_full_space(local::Member::Window(w)) {
            return None;
        }
        // Minimized or maximized, it still knows its normal place.
        let frame = if w.minimized() || w.zoomed() {
            w.snapshot()?.normal
        } else {
            // Away with its Space, it still has a place on its screen.
            self.home_of(w).map_or_else(|| w.visible_rect(), |home| Some(w.margins().within(home)))?
        };
        let zoomed_at = self.home_of(w).or_else(|| w.visible_rect())?;
        Some(Set {
            name: String::new(),
            look: Look::default(),
            frame,
            screen: screens::at(if w.zoomed() { zoomed_at } else { frame }),
            on_screen: self.on_screen(local::Member::Window(w)),
            maximized: w.zoomed(),
            active: 0,
            split: None,
            stacks: Vec::new(),
            apps: vec![identity::describe(w)?],
        })
    }

    /// Describes again the Spaces of a profile, or its group. What is not there any more stays as it was.
    fn update(&mut self, stem: &str, free: &[(Win, u128)]) {
        let Some(mut p) = self.stored(stem) else { return };
        let old: HashSet<AppId> = p.sets().flat_map(|s| &s.apps).filter(|a| !a.launch).map(|a| a.id.clone()).collect();
        let desktops: Vec<(u128, &str)> =
            self.layout.iter().flat_map(Layout::desktops).map(|d| (d.id, d.name.as_str())).collect();
        let mut found = 0;
        for room in &mut p.rooms {
            let new = match &room.space {
                Some(s) => s.find(&desktops).map(|id| self.room(id, free)),
                None => {
                    let same = |g: &&Group| room.sets.iter().any(|s| !s.name.is_empty() && s.name == g.name);
                    let set = self.groups.iter().find(same).and_then(|g| self.set_of(g));
                    set.map(|s| Room { space: None, sets: vec![s] })
                }
            };
            if let Some(new) = new.filter(|n| !n.sets.is_empty()) {
                *room = new;
                found += 1;
            }
        }
        if found == 0 {
            return self.notify(tr!("workspaces.nothing-open"));
        }
        // The user had said not to start these.
        for a in p.rooms.iter_mut().flat_map(|r| &mut r.sets).flat_map(|s| &mut s.apps) {
            a.launch = !old.contains(&a.id);
        }
        self.keep(Some(stem), p);
    }

    // --- What a restoration would do ------------------------------------------------------------

    /// Every window that could take a place, from the most recently used.
    fn candidates(&self, free: &[(Win, u128)]) -> Vec<Candidate> {
        let here = self.here();
        let places: HashMap<Win, u128> = free.iter().copied().collect();
        let of = |w: Win| {
            let g = self.group_of(w).map(|g| &self.groups[g]);
            let space =
                g.map_or_else(|| places.get(&w).copied(), |g| Some(if g.space == 0 { here } else { g.space }))?;
            let pid = w.owner_ids().0;
            let blocked = if self.settings.excludes(&win::process_path(pid)?) {
                Some(Blocked::Excluded)
            } else if win::is_elevated(pid) {
                Some(Blocked::Elevated)
            } else if w.hung() {
                Some(Blocked::Hung)
            } else if w.fullscreen() {
                Some(Blocked::FullScreen)
            } else if space != 0 && !precise(space) {
                Some(Blocked::Pinned)
            } else {
                None
            };
            let group = g.map(|g| Owner { id: g.id, name: g.name.clone() });
            Some(Candidate { win: w.0, id: identity::app_of(w)?, space, group, blocked })
        };
        let all = win::applications().into_iter().chain(win::applications_elsewhere());
        all.filter(|w| isolation::may_touch(*w)).filter_map(of).collect()
    }

    pub(super) fn planned(&self, p: &Profile, open: &[Candidate], options: Options) -> Plan {
        let desktops: Vec<(u128, &str)> =
            self.layout.iter().flat_map(Layout::desktops).map(|d| (d.id, d.name.as_str())).collect();
        plan::plan(p, open, self.here(), &desktops, options)
    }

    /// One line per place of the plan, for the tests.
    pub(super) fn dump_draft(&self, s: &mut String) {
        let Some(d) = &self.draft else { return };
        for (t, target) in d.plan.targets.iter().enumerate() {
            for (i, seat) in target.seats.iter().enumerate() {
                let what = match seat {
                    Seat::Open { win, others } => format!("open={win} others={}", others.len()),
                    Seat::Launch => "launch".into(),
                    Seat::Missing(l) => format!("missing={l:?}").replace(' ', ""),
                };
                let app = &d.profile.rooms[target.room].sets[target.set].apps[i];
                let _ = writeln!(s, "seat {t} {i} {} {what}", app.id.program);
            }
        }
    }
}
