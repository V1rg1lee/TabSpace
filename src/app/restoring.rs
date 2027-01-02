//! Restoration of a workspace: carries out a plan that the user has seen.
//!
//! Each group is a job with its own steps, and every wait has an end. Windows change place through the same operations as
//! by hand: they are in the journal before anything moves, and a failed move to another Space brings them back. A timer
//! runs only while there is something to wait for.
//!
//! What the windows were before is kept, to undo the last restoration. That is a restoration too, of what was there.

#![forbid(unsafe_code)]

use super::*;
use crate::model::app_id::{App as Program, Fit};
use crate::model::profile::{OnScreen, Screen, Set, fit_frame, matching_screen};
use crate::model::restore::{Candidate, Lack, Seat, Where};
use crate::model::stack::{self, Stack};
use crate::platform::identity::{self, Failure};
use crate::platform::screens;
use crate::platform::window::Identity;
use crate::recovery::journal::{Entry, Show};
use overview::shown_name;
use profiles::Draft;
use space::{Destination, Reply};
use std::collections::HashSet;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWMAXIMIZED;

const TICK_MS: u32 = 100;
/// Longest wait for the window of an application that was started.
const START: Duration = Duration::from_secs(30);
/// Longest wait for a window to change Space, or to reach its place.
const STEP: Duration = Duration::from_secs(12);
/// A first window that does not look like the expected one may only announce the application.
const DOUBT: Duration = Duration::from_secs(3);
/// Applications started at the same time.
const TOGETHER: usize = 3;

/// Something that takes a place in a group.
#[derive(Debug, Clone)]
enum Place {
    Ready(Identity),
    /// To be started.
    Queued(Program),
    Starting(Program, Instant),
    Lost(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Waits for its Space and for its windows.
    Gather,
    /// On its way to its Space.
    Travel,
    /// Reaches its place.
    Settle,
    Done,
}

/// Where a job goes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Goal {
    On(u128),
    /// Space number `.0` of the profile, being created with this name.
    New(usize, String),
    Nowhere(String),
}

/// One group, or one window alone.
#[derive(Debug, Clone)]
struct Job {
    name: String,
    goal: Goal,
    places: Vec<(String, Place)>,
    active: usize,
    /// Visible tabs, by their place in `places`.
    split: Option<Split<usize>>,
    frame: Rect,
    /// Space of its screen.
    room: Option<OnScreen>,
    maximized: bool,
    /// Everything goes back to what it was.
    undoing: bool,
    /// Exact state to give back to a window alone, when undoing.
    exact: Option<Entry>,
    look: Look,
    /// What to give to each window.
    marks: Vec<Marks>,
    stacks: Vec<Stack>,
    gid: Option<u32>,
    step: Step,
    /// Times a window alone was put in place again.
    tries: u8,
    since: Instant,
}

/// Result for the user: what went well, or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Line {
    pub ok: bool,
    pub text: String,
}

#[derive(Debug)]
pub(super) struct Restoring {
    /// Name of the workspace, empty when undoing.
    pub name: String,
    jobs: Vec<Job>,
    /// Windows that were there before anything was started.
    before: HashSet<Win>,
    /// First sight of the windows that opened since.
    seen: HashMap<Win, Instant>,
    /// Space of the profile being created.
    creating: Option<usize>,
    cancelled: bool,
    pub lines: Vec<Line>,
    pub over: bool,
}

impl Job {
    fn windows(&self) -> impl Iterator<Item = Win> {
        self.places.iter().filter_map(|p| if let Place::Ready(id) = &p.1 { Some(id.win) } else { None })
    }
    fn waits(&self) -> bool {
        self.places.iter().any(|p| matches!(p.1, Place::Queued(_) | Place::Starting(..)))
    }
    /// Window to be in front, and the Space where it is.
    fn front(&self) -> Option<(Win, u128)> {
        let Goal::On(to) = self.goal else { return None };
        let active = match self.places.get(self.active) {
            Some((_, Place::Ready(id))) => Some(id.win),
            _ => self.windows().next(),
        };
        Some((active?, to))
    }
    /// Tabs to show together, among the windows that are there.
    fn layout(&self) -> Option<Split<Win>> {
        self.split.as_ref()?.map(|i| match self.places.get(i) {
            Some((_, Place::Ready(id))) => Some(id.win),
            _ => None,
        })
    }
    fn go(&mut self, step: Step) {
        (self.step, self.since) = (step, Instant::now());
    }
    /// What is missing, and why. Alone, an application is already named by the label.
    fn losses(&self) -> String {
        let of = |(name, p): &(String, Place)| match p {
            Place::Lost(why) if self.name.is_empty() && self.places.len() == 1 => Some(why.clone()),
            Place::Lost(why) => Some(format!("{name} {why}")),
            _ => None,
        };
        self.places.iter().filter_map(of).collect::<Vec<_>>().join(", ")
    }
    fn label(&self) -> String {
        if self.name.is_empty() {
            self.places.first().map(|p| p.0.clone()).unwrap_or_default()
        } else {
            self.name.clone()
        }
    }
}

impl Restoring {
    /// How far it is: jobs done, and all of them.
    pub fn progress(&self) -> (usize, usize) {
        (self.jobs.iter().filter(|j| j.step == Step::Done).count(), self.jobs.len())
    }
    /// What is known of each application: found, lost, or nothing yet.
    pub fn status(&self) -> Vec<(Option<bool>, String)> {
        let of = |(name, p): &(String, Place)| match p {
            Place::Ready(_) => (Some(true), name.clone()),
            Place::Queued(_) => (None, ui_tr!("restoring.waiting-to-start", name = name)),
            Place::Starting(..) => (None, ui_tr!("restoring.starting", name = name)),
            Place::Lost(why) => (Some(false), format!("{name}: {why}")),
        };
        self.jobs.iter().flat_map(|j| j.places.iter().map(of)).collect()
    }
    fn say(&mut self, ok: bool, text: String) {
        self.lines.push(Line { ok, text });
    }
}

pub(super) fn lack(l: Lack) -> &'static str {
    match l {
        Lack::Closed => tr!("restoring.lost.not-open"),
        Lack::Blocked(b) => b.reason(),
        Lack::OtherGroup => tr!("restoring.lost.other-group"),
        Lack::NoSpace => tr!("restoring.lost.no-space"),
        Lack::Skipped => tr!("restoring.lost.left-out"),
    }
}

/// Puts the windows of a job without a group in place again, if they are not there. Between two screens of different
/// densities, an application gives itself another size once it has arrived. False if there was nothing to do.
fn correct_alone(j: &Job) -> bool {
    let mut any = false;
    for w in j.windows().filter(|w| !w.minimized()) {
        match &j.exact {
            Some(e) if e.show == Show::Normal && w.rect() != Some(e.rect) => win::put_back(e),
            None if !j.maximized && !w.visible_rect().is_some_and(|v| v.close_to(j.frame, 1)) => {
                w.place(j.frame, ZOrder::Keep);
            }
            _ => continue,
        }
        any = true;
    }
    any
}

impl App {
    /// True while windows are being put in place: nothing else may take them, or bring them to the front.
    pub(super) fn is_restoring(&self) -> bool {
        self.restoring.as_ref().is_some_and(|r| !r.over)
    }

    /// Carries out a plan.
    pub(super) fn apply(&mut self, d: Draft) {
        if self.is_restoring() {
            return self.notify(tr!("restoring.busy"));
        }
        let now = screens::all();
        let twins = |app: &Program| d.profile.sets().flat_map(|s| &s.apps).filter(|a| a.id == app.id).count() > 1;
        // A name says something about one document: not to be given to its neighbour.
        let marks = |app: &Program| {
            let Marks { pinned, size, stack, .. } = app.marks;
            let bare = Marks { pinned, size, stack, ..Marks::default() };
            if twins(app) { bare } else { app.marks.clone() }
        };
        let jobs: Vec<Job> = d
            .plan
            .targets
            .iter()
            .map(|t| {
                let set = &d.profile.rooms[t.room].sets[t.set];
                let place = |(seat, app): (&Seat, &Program)| {
                    let p = match seat {
                        Seat::Open { win, .. } => Identity::of(Win(*win))
                            .map_or_else(|| Place::Lost(tr!("restoring.lost.closed").into()), Place::Ready),
                        Seat::Launch => Place::Queued(app.clone()),
                        Seat::Missing(l) => Place::Lost(lack(*l).into()),
                    };
                    (shown_name(&app.id.label()), p)
                };
                Job {
                    name: set.name.clone(),
                    goal: match &t.to {
                        Where::Here => Goal::On(self.here()),
                        Where::Known(id) => Goal::On(*id),
                        Where::Create(name) => Goal::New(t.room, name.clone()),
                        Where::Missing(name) => Goal::Nowhere(name.clone()),
                    },
                    places: t.seats.iter().zip(&set.apps).map(place).collect(),
                    active: set.active,
                    split: set.split.clone(),
                    frame: self.frame_for(set, &now),
                    room: set.on_screen.clone(),
                    maximized: set.maximized,
                    undoing: false,
                    exact: None,
                    look: set.look.clone(),
                    marks: set.apps.iter().map(marks).collect(),
                    stacks: set.stacks.clone(),
                    gid: None,
                    step: Step::Gather,
                    tries: 0,
                    since: Instant::now(),
                }
            })
            .collect();
        self.draft = None;
        self.undo = self.present_state(&jobs, &d.open);
        self.diary.note(&format!("restoring a workspace: {} group(s) or window(s)", jobs.len()));
        self.begin(d.profile.name, jobs);
    }

    fn begin(&mut self, name: String, jobs: Vec<Job>) {
        let before = win::applications().into_iter().chain(win::applications_elsewhere()).collect();
        self.restoring = Some(Restoring {
            name,
            jobs,
            before,
            seen: HashMap::new(),
            creating: None,
            cancelled: false,
            lines: Vec::new(),
            over: false,
        });
        self.close_overview();
        // Those that wait with a Space come back first: nothing is put in place out of sight.
        let wins: Vec<Win> = self.restoring.iter().flat_map(|r| &r.jobs).flat_map(Job::windows).collect();
        self.come_back(&wins);
        self.step_restoration();
    }

    /// Place of a group on the screens there are now.
    fn frame_for(&self, set: &Set, now: &[Screen]) -> Rect {
        let at = matching_screen(&set.screen, now).map_or_else(|| screens::at(set.frame), |(i, _)| now[i].clone());
        let bar = (set.apps.len() > 1).then(|| self.settings.stance(&set.look).edge(at.dpi));
        fit_frame(set.frame, &set.screen, at.work, bar)
    }

    /// What the windows of these jobs are now, to come back to it.
    fn present_state(&self, jobs: &[Job], open: &[Candidate]) -> Vec<Before> {
        let wins: Vec<Win> = jobs.iter().flat_map(Job::windows).collect();
        let here = self.here();
        let groups = self.groups.iter().filter(|g| g.tabs.items().iter().any(|w| wins.contains(w))).map(|g| Before {
            name: g.name.clone(),
            space: if g.space == 0 { here } else { g.space },
            wins: g.tabs.items().iter().filter_map(|&w| Identity::of(w)).collect(),
            active: g.tabs.active_index(),
            split: self.saved(g).split,
            frame: g.maximized.map_or(g.frame, |m| m.before),
            room: self.on_screen(local::Member::Group(g.id)),
            maximized: g.maximized.is_some(),
            exact: None,
            look: g.look.clone(),
            marks: self.saved(g).slots.into_iter().map(|s| s.marks).collect(),
            stacks: g.tabs.stacks().to_vec(),
        });
        let alone = wins.iter().filter(|w| self.group_of(**w).is_none()).filter_map(|&w| {
            Some(Before {
                name: String::new(),
                space: open.iter().find(|c| c.win == w.0).map_or(here, |c| c.space),
                wins: vec![Identity::of(w)?],
                active: 0,
                split: None,
                frame: self.home_of(w).map_or_else(|| w.visible_rect(), |home| Some(w.margins().within(home)))?,
                room: self.on_screen(local::Member::Window(w)),
                maximized: w.zoomed(),
                exact: Some(self.entry_of(w)?),
                look: Look::default(),
                marks: Vec::new(),
                stacks: Vec::new(),
            })
        });
        groups.chain(alone).collect()
    }

    /// Puts the windows back where they were before the last restoration. What was started stays open.
    pub(super) fn undo_restoration(&mut self) {
        if self.is_restoring() || self.undo.is_empty() {
            return;
        }
        let jobs = mem::take(&mut self.undo).into_iter().map(|b| Job {
            name: b.name,
            goal: Goal::On(b.space),
            places: b
                .wins
                .into_iter()
                .map(|id| {
                    let p =
                        if id.verified() { Place::Ready(id) } else { Place::Lost(tr!("restoring.lost.closed").into()) };
                    (shown_name(&app_name(id.win)), p)
                })
                .collect(),
            active: b.active,
            split: b.split,
            frame: b.frame,
            room: b.room,
            maximized: b.maximized,
            undoing: true,
            exact: b.exact,
            look: b.look,
            marks: b.marks,
            stacks: b.stacks,
            gid: None,
            step: Step::Gather,
            tries: 0,
            since: Instant::now(),
        });
        let jobs = jobs.collect();
        self.diary.note("undoing the last restoration");
        self.begin(String::new(), jobs);
    }

    /// Stops waiting and starting. What is on its way arrives, and what was done can be undone.
    pub(super) fn cancel_restoration(&mut self) {
        let Some(r) = self.restoring.as_mut().filter(|r| !r.over) else { return };
        r.cancelled = true;
        for j in &mut r.jobs {
            for (_, p) in &mut j.places {
                match p {
                    Place::Queued(_) => *p = Place::Lost("cancelled".into()),
                    Place::Starting(..) => *p = Place::Lost(tr!("restoring.lost.cancelled").into()),
                    _ => {}
                }
            }
            if j.step == Step::Gather {
                j.go(Step::Done);
            }
        }
        r.say(false, tr!("restoring.cancelled").into());
        self.step_restoration();
    }

    /// One step for each job, then waits a little if one of them is not over.
    pub(super) fn step_restoration(&mut self) {
        // An answer may still come once it is over: the results stay.
        if !self.is_restoring() {
            return;
        }
        // Taken out while it works, and put back before anything can look for it: this is one single event.
        let Some(mut r) = self.restoring.take() else { return };
        self.create_spaces(&mut r);
        self.start_programs(&mut r);
        self.recognize(&mut r);
        self.restoring = Some(r);
        for i in 0..self.restoring.as_ref().map_or(0, |r| r.jobs.len()) {
            let Some(job) = self.restoring.as_ref().map(|r| r.jobs[i].clone()) else { return };
            let step = job.step;
            let (job, line) = self.advance(job);
            if job.step != step {
                self.note(&format!("restore {i} {step:?} -> {:?}", job.step));
            }
            let Some(r) = self.restoring.as_mut() else { return };
            r.jobs[i] = job;
            r.lines.extend(line);
        }
        let over = self.restoring.as_ref().is_some_and(|r| r.jobs.iter().all(|j| j.step == Step::Done));
        if over {
            self.end_restoration();
        } else {
            self.arm_shared(Shared::Restore, TICK_MS);
        }
        self.restoration_moved();
    }

    /// Creates the missing Spaces one after the other, only those the user allowed.
    fn create_spaces(&mut self, r: &mut Restoring) {
        if r.creating.is_some() || r.cancelled {
            return;
        }
        let next = r.jobs.iter().find_map(|j| match &j.goal {
            Goal::New(room, name) if j.step == Step::Gather => Some((*room, name.clone())),
            _ => None,
        });
        let Some((room, name)) = next else { return };
        r.creating = Some(room);
        self.ask(move || Reply::Made(room, Helper::create(&name)));
    }

    /// A Space of the profile exists, or could not be created.
    pub(super) fn space_made(&mut self, room: usize, id: Option<u128>) {
        self.layout = Layout::read();
        let Some(r) = self.restoring.as_mut() else { return };
        r.creating = None;
        for j in &mut r.jobs {
            if matches!(&j.goal, Goal::New(n, _) if *n == room) {
                j.goal = id.map_or_else(|| Goal::Nowhere(tr!("restoring.lost.not-created").into()), Goal::On);
            }
        }
        self.step_restoration();
    }

    /// Starts what the user agreed to start: a few at a time, and never the same application twice at once, or one
    /// window could be taken for the other.
    fn start_programs(&mut self, r: &mut Restoring) {
        let mut busy: Vec<String> = Vec::new();
        for (_, p) in r.jobs.iter().flat_map(|j| &j.places) {
            if let Place::Starting(app, _) = p {
                busy.push(app.id.program.to_lowercase());
            }
        }
        for (j, job) in r.jobs.iter_mut().enumerate().filter(|(_, j)| j.step == Step::Gather) {
            let ready = matches!(job.goal, Goal::On(_));
            for (i, (_, p)) in job.places.iter_mut().enumerate() {
                let Place::Queued(app) = p else { continue };
                let name = app.id.program.to_lowercase();
                if !ready || busy.len() >= TOGETHER || busy.contains(&name) {
                    continue;
                }
                let Some(how) = identity::find(app) else {
                    *p = Place::Lost(tr!("restoring.lost.not-found").into());
                    continue;
                };
                self.diary.note(&format!("starting {}", app.id.program));
                busy.push(name);
                *p = Place::Starting(app.clone(), Instant::now());
                self.ask(move || Reply::Started(j, i, identity::start(&how)));
            }
        }
    }

    pub(super) fn program_started(&mut self, job: usize, place: usize, done: Result<(), Failure>) {
        let Some(p) = self.restoring.as_mut().and_then(|r| r.jobs.get_mut(job)?.places.get_mut(place)) else { return };
        // A success says nothing yet: only a window counts.
        if let (Place::Starting(..), Err(why)) = (&p.1, done) {
            p.1 = Place::Lost(
                match why {
                    Failure::NeedsAdministrator => tr!("restoring.lost.administrator"),
                    Failure::Refused => tr!("restoring.lost.refused"),
                    Failure::NotForTests => tr!("restoring.lost.test"),
                }
                .into(),
            );
        }
        self.step_restoration();
    }

    /// Gives the windows that opened to the places that wait for them.
    fn recognize(&mut self, r: &mut Restoring) {
        if !r.jobs.iter().flat_map(|j| &j.places).any(|p| matches!(p.1, Place::Starting(..))) {
            return;
        }
        let mut taken: HashSet<Win> = r.jobs.iter().flat_map(Job::windows).collect();
        let new: Vec<Win> = win::applications()
            .into_iter()
            .filter(|w| !r.before.contains(w) && self.group_of(*w).is_none() && isolation::may_touch(*w))
            .collect();
        for &w in &new {
            r.seen.entry(w).or_insert_with(Instant::now);
        }
        for (_, p) in r.jobs.iter_mut().flat_map(|j| &mut j.places) {
            let Place::Starting(app, since) = p else { continue };
            let fits = |w: &Win| {
                let old = r.seen.get(w).is_some_and(|t| t.elapsed() > DOUBT);
                let sure = identity::app_of(*w).and_then(|id| app.id.fit(&id)).is_some_and(|f| f == Fit::Same || old);
                sure && (old || w.resizable() || w.zoomed()) && !taken.contains(w)
            };
            let since = *since;
            if let Some(id) = new.iter().copied().find(fits).and_then(Identity::of) {
                taken.insert(id.win);
                *p = Place::Ready(id);
            } else if since.elapsed() > START {
                *p = Place::Lost(tr!("restoring.lost.no-window").into());
            }
        }
    }

    /// Next step of a job, and what there is to say about it.
    fn advance(&mut self, mut j: Job) -> (Job, Option<Line>) {
        let failed = |j: &Job, text: &str| Some(Line { ok: false, text: format!("{}: {text}", j.label()) });
        for (_, p) in &mut j.places {
            if matches!(p, Place::Ready(id) if !id.win.exists() || !id.holds()) {
                *p = Place::Lost(tr!("restoring.lost.closed").into());
            }
        }
        let late = j.since.elapsed() > STEP;
        match j.step {
            Step::Done => {}
            Step::Gather => {
                let to = match &j.goal {
                    Goal::On(id) => *id,
                    Goal::New(..) => return (j, None),
                    Goal::Nowhere(why) => {
                        let text = if why.is_empty() {
                            tr!("restoring.own-space-missing").to_owned()
                        } else {
                            tr!("restoring.space-missing", space = why)
                        };
                        let line = failed(&j, &text);
                        j.go(Step::Done);
                        return (j, line);
                    }
                };
                if j.waits() {
                    return (j, None);
                }
                let wins: Vec<Win> = j.windows().collect();
                match wins[..] {
                    [] => {
                        let line = failed(&j, &j.losses());
                        j.go(Step::Done);
                        return (j, line);
                    }
                    [w] => self.lone(w, to),
                    _ => j.gid = self.assemble(&j, &wins, to),
                }
                j.go(Step::Travel);
            }
            Step::Travel => {
                let arrived = match j.gid.and_then(|gid| self.index(gid)) {
                    Some(g) => self.groups[g].travel.is_none(),
                    // Known only for the time of its move.
                    None => j.windows().all(|w| self.reg.get(w).is_none()),
                };
                if !arrived && !late {
                    return (j, None);
                }
                self.put_in_place(&j);
                j.go(Step::Settle);
            }
            Step::Settle => {
                let calm = match j.gid.and_then(|gid| self.index(gid)) {
                    Some(g) => !self.groups[g].settling && !self.groups[g].minimized && self.groups[g].tries == 0,
                    None => j.since.elapsed() > Duration::from_millis(300),
                };
                if !calm && !late {
                    return (j, None);
                }
                if j.gid.is_none() && j.tries < 2 && correct_alone(&j) {
                    (j.tries, j.since) = (j.tries + 1, Instant::now());
                    return (j, None);
                }
                let line = self.result_of(&j);
                j.go(Step::Done);
                return (j, Some(line));
            }
        }
        (j, None)
    }

    /// Sends a window that stays alone to its Space.
    fn lone(&mut self, w: Win, to: u128) {
        if let Some(g) = self.group_of(w) {
            // It stands in a group of the profile whose other windows are gone, or that is being undone.
            if self.groups[g].travel.is_some() {
                return;
            }
            self.leave(w, Why::Detached);
        }
        let on = if w.cloaked() { 0 } else { self.here() };
        if to == 0 || on == to {
            return;
        }
        self.bring(w, on, Destination::Known(to), errand::Goal::Alone);
    }

    /// Makes one group of these windows, or completes the one that is there already, then sends it to its Space.
    fn assemble(&mut self, j: &Job, wins: &[Win], to: u128) -> Option<u32> {
        let active = j.front().map_or(wins[0], |f| f.0);
        for w in wins.iter().filter(|w| w.minimized() && self.group_of(**w).is_none()) {
            w.unminimize();
        }
        let host = self.host(j, wins);
        let gid = if let Some(gid) = host {
            let late: Vec<Win> = wins.iter().copied().filter(|&w| self.index(gid) != self.group_of(w)).collect();
            for w in late {
                if self.group_of(w).is_some() {
                    self.transfer(w, gid, usize::MAX);
                } else if self.known_or_admitted(w)
                    && let Some(g) = self.index(gid)
                {
                    self.take_in(g, w, usize::MAX);
                }
            }
            gid
        } else {
            self.regroup(wins, Some(active), groups::InitialFrame::Placed(j.frame, j.maximized), j.look.clone());
            let g = self.group_of(active).or_else(|| wins.iter().find_map(|&w| self.group_of(w)))?;
            self.groups[g].id
        };
        let g = self.index(gid)?;
        for ((_, p), m) in j.places.iter().zip(&j.marks) {
            if let Place::Ready(id) = p
                && self.groups[g].tabs.position(id.win).is_some()
            {
                self.groups[g].tabs.pin(id.win, m.pinned);
                // Undoing gives everything back. A profile adds, and takes nothing away.
                let had = self.reg.get(id.win).map(Member::marks).unwrap_or_default();
                if j.undoing || had.is_plain() {
                    self.reg.mark(id.win, m);
                }
            }
        }
        let gr = &mut self.groups[g];
        // Tabs added by the user since the profile was saved stay, after the others.
        gr.tabs.set_order(wins);
        if j.undoing {
            gr.tabs.stacks().to_vec().iter().for_each(|s| gr.tabs.unstack(s.id));
        }
        // A stack that the user made since with some of these tabs stays as it is.
        let places = j.places.iter().zip(&j.marks);
        let members: Vec<(Win, Option<u32>)> = places
            .filter_map(|((_, p), m)| if let Place::Ready(id) = p { Some((id.win, m.stack)) } else { None })
            .filter(|m| gr.tabs.stack_of(m.0).is_none())
            .collect();
        gr.tabs.repack(&stack::packs(&j.stacks, &members));
        gr.tabs.activate(active);
        self.change_look(g, |l| *l = j.look.clone());
        self.set_name(g, &j.name);
        let here = self.here();
        let gr = &self.groups[g];
        let scattered = gr.space != to || gr.tabs.items().iter().any(|w| w.cloaked() == (to == here));
        if to != 0 && scattered {
            // Its windows may come from several desktops: all are asked for, and checked, together.
            self.groups[g].space = 0;
            self.send_to_space(g, Destination::Known(to));
        }
        Some(gid)
    }

    /// Group that is already what this job describes: the same windows, or the same name.
    fn host(&self, j: &Job, wins: &[Win]) -> Option<u32> {
        let inside = |g: &&Group| g.tabs.items().iter().any(|w| wins.contains(w)) && g.travel.is_none();
        let only = |g: &Group| g.tabs.items().iter().all(|w| wins.contains(w));
        let named = |g: &Group| !j.name.is_empty() && g.name == j.name;
        self.groups.iter().filter(inside).find(|g| named(g) || only(g)).map(|g| g.id)
    }

    /// Gives a group or a window its place, once it is on the right Space.
    fn put_in_place(&mut self, j: &Job) {
        let Some(g) = j.gid.and_then(|gid| self.index(gid)) else {
            for w in j.windows() {
                match j.exact {
                    Some(e) => drop(win::restore(&e)),
                    None => {
                        if w.minimized() || w.zoomed() {
                            w.unminimize();
                        }
                        w.place(j.frame, ZOrder::Keep);
                        // Maximizing activates: from another Space, it would take the user there.
                        if j.maximized && !w.cloaked() {
                            w.show_async(SW_SHOWMAXIMIZED);
                        }
                    }
                }
            }
            return;
        };
        let m = Monitor::at_rect(j.frame);
        let gr = &mut self.groups[g];
        let bar = gr.stance.edge(m.dpi);
        let active = gr.tabs.active();
        if gr.minimized {
            // The group follows when Windows announces it.
            active.unminimize();
        }
        // Use the saved choice even if the global default has changed.
        (gr.frame, gr.maximized) = groups::geometry(j.frame, bar, m.work, j.maximized);
        if let Some(max) = &mut gr.maximized {
            max.owner = Some(active).filter(|w| w.zoomed());
        }
        gr.protect_activation();
        gr.settled = gr.frame;
        gr.docked = None;
        gr.tries = 0;
        gr.split = None;
        // With a layout, no window is maximized: the group as a whole fills the screen.
        if !j.layout().is_some_and(|s| self.give_layout(g, s)) {
            self.align(g);
        }
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// What became of a job, checked on the windows themselves.
    fn result_of(&self, j: &Job) -> Line {
        let lost = j.losses();
        let g = j.gid.and_then(|gid| self.index(gid)).map(|g| &self.groups[g]);
        let wins: Vec<Win> = j.windows().collect();
        let to = if let Goal::On(id) = j.goal { id } else { 0 };
        let elsewhere = to != 0 && wins.iter().any(|w| w.cloaked() == (to == self.here()));
        let problem = if wins.len() > 1 && !g.is_some_and(|g| wins.iter().all(|w| g.tabs.position(*w).is_some())) {
            Some(tr!("restoring.not-grouped").to_owned())
        } else if elsewhere {
            Some(tr!("restoring.not-moved").to_owned())
        } else if lost.is_empty() {
            None
        } else {
            Some(lost)
        };
        match problem {
            Some(p) => Line { ok: false, text: format!("{}: {p}", j.label()) },
            None => Line { ok: true, text: ui_tr!("restoring.in-place", name = j.label()) },
        }
    }

    fn end_restoration(&mut self) {
        let Some(r) = self.restoring.as_mut() else { return };
        r.over = true;
        let undoing = r.name.is_empty();
        let bad = r.lines.iter().filter(|l| !l.ok).count();
        let goals: Vec<(Win, u128)> = r.jobs.iter().filter_map(Job::front).collect();
        self.diary.note(&format!("workspace in place, {bad} problem(s)"));
        // At once, layouts and active tabs included: a crash now must not bring back what was there before.
        self.written.clear();
        self.save_session();
        scribe::SCRIBE.settle();
        self.watch_spaces();
        self.known_to_rules();
        let rooms: Vec<(Win, Rect, OnScreen)> = self
            .restoring
            .iter()
            .flat_map(|r| &r.jobs)
            .filter_map(|j| Some((j.front()?.0, j.frame, j.room.clone()?)))
            .collect();
        self.give_rooms(rooms);
        // The user looks at the first group of the workspace. Undoing, they stay where they are.
        let here = self.here();
        // While the windows were moving, the one in front may have taken the place of the active tab of its group.
        for &(w, _) in goals.iter().filter(|x| x.1 == here && !self.is_away(x.0)).collect::<Vec<_>>() {
            if let Some(g) = self.group_of(w).filter(|&g| self.groups[g].tabs.active() != w) {
                self.select(g, w);
            }
        }
        match goals.iter().find(|x| x.1 == here && !self.is_away(x.0)).or(goals.first()) {
            Some(&(w, on)) if !undoing && on == here => match self.group_of(w) {
                Some(g) => self.select(g, w),
                None => drop(w.activate()),
            },
            Some(&(_, on)) if !undoing && on != 0 && self.settings.follow => self.go_to_space(on),
            _ => self.refocus(),
        }
    }

    /// State of the restoration, for the tests.
    pub(super) fn dump_restoration(&self, s: &mut String) {
        let Some(r) = &self.restoring else { return };
        let (done, all) = r.progress();
        let _ = writeln!(s, "restoration over={} done={done}/{all} undo={} name={}", r.over, self.undo.len(), r.name);
        for l in &r.lines {
            let _ = writeln!(s, "result {} {}", if l.ok { "ok" } else { "problem" }, l.text);
        }
    }
}

/// A group or a window as it was before a restoration.
#[derive(Debug)]
pub(super) struct Before {
    name: String,
    space: u128,
    wins: Vec<Identity>,
    active: usize,
    split: Option<Split<usize>>,
    frame: Rect,
    room: Option<OnScreen>,
    maximized: bool,
    exact: Option<Entry>,
    look: Look,
    marks: Vec<Marks>,
    stacks: Vec<Stack>,
}
