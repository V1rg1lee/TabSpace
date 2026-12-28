//! Plan of a restoration: which open window takes which place of a profile, and what is missing.
//!
//! Pure and deterministic: the same windows and the same profile give the same plan. Nothing moves until the user has seen
//! it. What is not certain is said rather than guessed.

use crate::model::app_id::{App, AppId, Fit};
use crate::model::profile::{Profile, Set};
use crate::model::session::Space;
use std::collections::{HashMap, HashSet};

/// Open window that could be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub win: isize,
    pub id: AppId,
    /// Desktop, 0 if unknown.
    pub space: u128,
    /// Its group, `None` outside any.
    pub group: Option<Owner>,
    /// Why it cannot be moved now.
    pub blocked: Option<Blocked>,
}

/// Group of an open window.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Owner {
    pub id: u32,
    /// Given by the user, empty if none.
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocked {
    Elevated,
    Excluded,
    FullScreen,
    Hung,
    /// Shown on all desktops by the user.
    Pinned,
}

impl Blocked {
    pub fn reason(self) -> &'static str {
        match self {
            Self::Elevated => tr!("windows.why.administrator"),
            Self::Excluded => tr!("windows.why.excluded"),
            Self::FullScreen => tr!("windows.why.full-screen"),
            Self::Hung => tr!("windows.why.not-responding"),
            Self::Pinned => tr!("windows.why.all-desktops"),
        }
    }
}

/// What the user allows, decided again for each restoration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// Start the applications that are missing.
    pub launch: bool,
    /// Create the Spaces that are missing.
    pub create: bool,
    /// Take windows out of groups that have nothing to do with the profile.
    pub regroup: bool,
}

/// Where the groups of a room go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Where {
    /// The Space the user is on.
    Here,
    Known(u128),
    Create(String),
    /// Nowhere: it does not exist, and creating it is not allowed.
    Missing(String),
}

/// What fills a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seat {
    Open {
        win: isize,
        /// Other windows that would fit as well, in the order of preference: the user may prefer one of them.
        others: Vec<isize>,
    },
    /// Will be started.
    Launch,
    Missing(Lack),
}

/// Why nothing fills a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lack {
    /// Not open, and not to be started.
    Closed,
    Blocked(Blocked),
    /// Its only windows are in another group.
    OtherGroup,
    /// The Space it belongs to is missing.
    NoSpace,
    /// The user took it out of the plan.
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub room: usize,
    pub set: usize,
    pub to: Where,
    /// One per application of the set, in the order of the tabs.
    pub seats: Vec<Seat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub targets: Vec<Target>,
}

/// Numbers shown before and after.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    pub reused: usize,
    pub launched: usize,
    pub missing: usize,
    /// Places where another window would fit as well.
    pub ambiguous: usize,
    pub spaces: usize,
}

impl Plan {
    pub fn tally(&self) -> Tally {
        let mut t = Tally::default();
        let mut created: Vec<usize> = Vec::new();
        for target in &self.targets {
            if matches!(target.to, Where::Create(_)) && !created.contains(&target.room) {
                created.push(target.room);
            }
            for seat in &target.seats {
                match seat {
                    Seat::Open { others, .. } => {
                        t.reused += 1;
                        t.ambiguous += usize::from(!others.is_empty());
                    }
                    Seat::Launch => t.launched += 1,
                    Seat::Missing(_) => t.missing += 1,
                }
            }
        }
        t.spaces = created.len();
        t
    }

    /// Gives a place to the next window that fits, instead of the present one. The other places do not change, unless one of
    /// them had that window: they are then exchanged.
    pub fn next_choice(&mut self, target: usize, seat: usize) -> bool {
        let Some(Seat::Open { win, others }) = self.targets.get_mut(target).and_then(|t| t.seats.get_mut(seat)) else {
            return false;
        };
        if others.is_empty() {
            return false;
        }
        let (old, new) = (*win, others.remove(0));
        others.push(old);
        *win = new;
        let all = self.targets.iter_mut().enumerate();
        for (at, s) in all.flat_map(|(t, x)| x.seats.iter_mut().enumerate().map(move |(i, s)| ((t, i), s))) {
            if let Seat::Open { win, others } = s
                && at != (target, seat)
            {
                if *win == new {
                    *win = old;
                }
                // The same windows are still offered, never the one already here.
                for o in others.iter_mut().filter(|o| **o == *win) {
                    *o = if *win == old { new } else { old };
                }
            }
        }
        true
    }
}

fn place(space: Option<&Space>, here: u128, spaces: &[(u128, &str)], options: Options) -> Where {
    let Some(s) = space else { return Where::Here };
    match s.find(spaces) {
        Some(id) if id == here => Where::Here,
        Some(id) => Where::Known(id),
        None if options.create => Where::Create(s.name.clone()),
        None => Where::Missing(s.name.clone()),
    }
}

/// True if this group is what `set` describes: an earlier restoration, or what the profile was saved from. Without a name,
/// its applications tell.
fn is_home(owner: &Owner, set: &Set, open: &[Candidate]) -> bool {
    if set.apps.len() < 2 || owner.name != set.name {
        return false;
    }
    let mut inside = open.iter().filter(|c| c.group.as_ref().is_some_and(|o| o.id == owner.id));
    !owner.name.is_empty() || inside.all(|c| set.apps.iter().any(|a| a.id.fit(&c.id).is_some()))
}

/// Order of preference of a window for a place, the smallest first: how well it fits, not in its own group, in another
/// group, on another Space, less recent. Then the first place.
type Rank = (Fit, bool, bool, bool, usize, usize, usize);

/// Matches the profile with the open windows, given from the most recently used to the oldest.
pub fn plan(p: &Profile, open: &[Candidate], here: u128, spaces: &[(u128, &str)], options: Options) -> Plan {
    let places: Vec<(usize, usize, Where, &Set)> = p
        .rooms
        .iter()
        .enumerate()
        .flat_map(|(r, room)| {
            let to = place(room.space.as_ref(), here, spaces, options);
            room.sets.iter().enumerate().map(move |(s, set)| (r, s, to.clone(), set))
        })
        .collect();
    let homes: HashSet<(u32, usize)> = open
        .iter()
        .filter_map(|c| c.group.as_ref())
        .flat_map(|o| places.iter().enumerate().filter(|(_, x)| is_home(o, x.3, open)).map(|(t, _)| (o.id, t)))
        .collect();
    let at_home = |c: &Candidate, t: usize| c.group.as_ref().is_some_and(|o| homes.contains(&(o.id, t)));
    let ours = |c: &Candidate| c.group.as_ref().is_none_or(|o| homes.iter().any(|h| h.0 == o.id));
    let usable = |c: &Candidate| c.blocked.is_none() && (options.regroup || ours(c));

    // The best matches first, over the whole profile: a doubtful one never takes the window of a certain one.
    let mut ranks: Vec<Rank> = Vec::new();
    for (t, (_, _, to, set)) in places.iter().enumerate().filter(|(_, x)| !matches!(x.2, Where::Missing(_))) {
        let to = if let Where::Known(id) = to { *id } else { here };
        for (i, app) in set.apps.iter().enumerate() {
            let fits = open.iter().enumerate().filter(|(_, c)| usable(c));
            ranks.extend(fits.filter_map(|(n, c)| {
                Some((app.id.fit(&c.id)?, !at_home(c, t), c.group.is_some(), c.space != to, n, t, i))
            }));
        }
    }
    ranks.sort_unstable();
    let mut taken: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut filled: HashMap<(usize, usize), usize> = HashMap::new();
    for (.., n, t, i) in ranks {
        if !taken.contains_key(&n) && !filled.contains_key(&(t, i)) {
            taken.insert(n, (t, i));
            filled.insert((t, i), n);
        }
    }
    let seat = |t: usize, i: usize, app: &App, to: &Where| {
        let Some(&n) = filled.get(&(t, i)) else { return Seat::empty(app, to, open, options, &usable) };
        // Found in its own group: there is no doubt. Otherwise, any other free window of the application could do.
        let free = |(o, c): &(usize, &Candidate)| {
            !taken.contains_key(o) && usable(c) && app.id.fit(&c.id).is_some() && !at_home(&open[n], t)
        };
        Seat::Open { win: open[n].win, others: open.iter().enumerate().filter(free).map(|(_, c)| c.win).collect() }
    };
    let targets = places.iter().enumerate().map(|(t, (room, s, to, set))| Target {
        room: *room,
        set: *s,
        to: to.clone(),
        seats: set.apps.iter().enumerate().map(|(i, app)| seat(t, i, app, to)).collect(),
    });
    Plan { targets: targets.collect() }
}

impl Seat {
    /// Nothing open takes this place: it is started, or missing for a reason.
    fn empty(app: &App, to: &Where, open: &[Candidate], options: Options, usable: &dyn Fn(&Candidate) -> bool) -> Self {
        if matches!(to, Where::Missing(_)) {
            return Self::Missing(Lack::NoSpace);
        }
        let same = || open.iter().filter(|c| app.id.fit(&c.id).is_some());
        // Starting an application that is open but cannot be used would only add a window beside it.
        if let Some(b) = same().find_map(|c| c.blocked) {
            return Self::Missing(Lack::Blocked(b));
        }
        if same().any(|c| !usable(c)) {
            return Self::Missing(Lack::OtherGroup);
        }
        if options.launch && app.launch { Self::Launch } else { Self::Missing(Lack::Closed) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::geom::Rect;
    use crate::model::look::Marks;
    use crate::model::profile::{Room, Set};

    fn app(program: &str) -> App {
        App { id: id(program), place: String::new(), launch: true, marks: Marks::default() }
    }
    fn id(program: &str) -> AppId {
        AppId { program: format!("{program}.exe"), model: String::new(), class: "W".into() }
    }
    fn set(name: &str, apps: &[&str]) -> Set {
        let apps = apps.iter().map(|a| app(a)).collect();
        Set { name: name.into(), frame: Rect::new(0, 0, 10, 10), apps, ..Set::default() }
    }
    fn room(space: Option<(u128, &str)>, sets: Vec<Set>) -> Room {
        Room { space: space.map(|(id, name)| Space { id, name: name.into() }), sets }
    }
    fn profile(rooms: Vec<Room>) -> Profile {
        Profile { name: "P".into(), rooms, ..Profile::default() }
    }
    fn free(win: isize, program: &str, space: u128) -> Candidate {
        Candidate { win, id: id(program), space, group: None, blocked: None }
    }
    fn grouped(win: isize, program: &str, group: &str) -> Candidate {
        let id = group.bytes().map(u32::from).sum();
        Candidate { group: Some(Owner { id, name: group.trim_end_matches('?').into() }), ..free(win, program, 1) }
    }
    const SPACES: [(u128, &str); 2] = [(1, "Home"), (2, "Work")];
    const NONE: Options = Options { launch: false, create: false, regroup: false };

    fn wins(p: &Plan) -> Vec<Option<isize>> {
        let win = |s: &Seat| if let Seat::Open { win, .. } = s { Some(*win) } else { None };
        p.targets.iter().flat_map(|t| t.seats.iter().map(win)).collect()
    }

    #[test]
    fn open_windows_are_reused_in_the_order_of_the_tabs() {
        let p = profile(vec![room(Some((2, "Work")), vec![set("Dev", &["code", "term", "web"])])]);
        let open = [free(7, "web", 1), free(8, "code", 2), free(9, "other", 1)];
        let got = plan(&p, &open, 1, &SPACES, NONE);
        assert_eq!(wins(&got), [Some(8), None, Some(7)]);
        assert_eq!(got.targets[0].to, Where::Known(2));
        assert_eq!(got.targets[0].seats[1], Seat::Missing(Lack::Closed));
        assert_eq!(got.tally(), Tally { reused: 2, missing: 1, ..Tally::default() });
        assert_eq!(got, plan(&p, &open, 1, &SPACES, NONE), "always the same");
    }

    #[test]
    fn nothing_starts_and_no_space_is_made_unless_asked() {
        let p = profile(vec![room(Some((9, "Study")), vec![set("", &["a", "b"])])]);
        let got = plan(&p, &[free(1, "a", 1)], 1, &SPACES, NONE);
        assert_eq!(got.targets[0].to, Where::Missing("Study".into()));
        assert!(got.targets[0].seats.iter().all(|s| *s == Seat::Missing(Lack::NoSpace)));
        let got = plan(&p, &[free(1, "a", 1)], 1, &SPACES, Options { launch: true, create: true, regroup: false });
        assert_eq!(got.targets[0].to, Where::Create("Study".into()));
        assert_eq!(got.targets[0].seats, [Seat::Open { win: 1, others: vec![] }, Seat::Launch]);
        assert_eq!(got.tally(), Tally { reused: 1, launched: 1, spaces: 1, ..Tally::default() });
        let mut p = p;
        p.rooms[0].sets[0].apps[1].launch = false;
        let got = plan(&p, &[free(1, "a", 1)], 1, &SPACES, Options { launch: true, create: true, regroup: false });
        assert_eq!(got.targets[0].seats[1], Seat::Missing(Lack::Closed), "not allowed for this application");
    }

    #[test]
    fn a_group_that_has_nothing_to_do_with_the_profile_is_left_alone() {
        let p = profile(vec![room(None, vec![set("Dev", &["code", "web"])])]);
        let open = [grouped(1, "code", "Music"), grouped(2, "code", ""), free(3, "web", 1)];
        let got = plan(&p, &open, 1, &SPACES, Options { launch: true, ..NONE });
        assert_eq!(got.targets[0].seats[0], Seat::Missing(Lack::OtherGroup), "and no second instance is started");
        let got = plan(&p, &open, 1, &SPACES, Options { regroup: true, ..NONE });
        assert_eq!(wins(&got), [Some(1), Some(3)]);
    }

    #[test]
    fn restoring_twice_keeps_every_window_where_it_is() {
        let p = profile(vec![room(None, vec![set("A", &["code", "web"]), set("B", &["web", "code"])])]);
        let open = [grouped(4, "web", "B"), grouped(1, "code", "A"), grouped(3, "code", "B"), grouped(2, "web", "A")];
        let got = plan(&p, &open, 1, &SPACES, NONE);
        assert_eq!(wins(&got), [Some(1), Some(2), Some(4), Some(3)]);
        assert_eq!(got.tally().ambiguous, 0);
    }

    #[test]
    fn a_group_without_a_name_is_recognized_by_its_applications() {
        let p = profile(vec![room(None, vec![set("", &["code", "web"])])]);
        let open = [grouped(1, "web", "?"), grouped(2, "code", "?"), free(3, "web", 1)];
        let got = plan(&p, &open, 1, &SPACES, NONE);
        assert_eq!((wins(&got), got.tally().ambiguous), (vec![Some(2), Some(1)], 0));
        let open = [grouped(1, "web", "?"), grouped(2, "music", "?")];
        assert_eq!(wins(&plan(&p, &open, 1, &SPACES, NONE)), [None, None], "another group, with another application");
    }

    #[test]
    fn several_windows_that_fit_are_told_and_the_choice_can_change() {
        let p = profile(vec![room(None, vec![set("", &["web", "web"])])]);
        let open = [free(1, "web", 1), free(2, "web", 2), free(3, "web", 1), free(4, "web", 1)];
        let mut got = plan(&p, &open, 1, &SPACES, NONE);
        assert_eq!(wins(&got), [Some(1), Some(3)], "on this Space first, then the most recent");
        assert_eq!(got.tally().ambiguous, 2);
        assert!(got.next_choice(0, 0));
        assert_eq!(wins(&got), [Some(2), Some(3)]);
        for turn in 0..12 {
            got.next_choice(0, turn % 2);
            let w = wins(&got);
            assert_ne!(w[0], w[1], "a window has only one place");
            for s in &got.targets[0].seats {
                let Seat::Open { win, others } = s else { panic!("still open") };
                assert!(!others.contains(win), "{got:?}");
            }
        }
        assert!(!got.next_choice(0, 9));
    }

    #[test]
    fn a_certain_match_is_never_given_to_a_doubtful_place() {
        let mut p = profile(vec![room(None, vec![set("", &["web", "web"])])]);
        p.rooms[0].sets[0].apps[0].id.class = "Dialog".into();
        let got = plan(&p, &[free(1, "web", 1)], 1, &SPACES, NONE);
        assert_eq!(wins(&got), [None, Some(1)]);
    }

    #[test]
    fn a_window_that_cannot_move_is_named_with_the_reason() {
        let p = profile(vec![room(None, vec![set("", &["game", "web"])])]);
        let open = [Candidate { blocked: Some(Blocked::FullScreen), ..free(1, "game", 1) }, free(2, "web", 1)];
        let got = plan(&p, &open, 1, &SPACES, Options { launch: true, ..NONE });
        assert_eq!(got.targets[0].seats[0], Seat::Missing(Lack::Blocked(Blocked::FullScreen)));
    }

    #[test]
    fn a_space_is_found_by_its_name_when_its_identifier_is_unknown() {
        let p = profile(vec![
            room(Some((0, "Work")), vec![set("", &["a", "b"])]),
            room(Some((0, "")), vec![set("", &["c", "d"])]),
        ]);
        let got = plan(&p, &[], 1, &SPACES, NONE);
        assert_eq!(got.targets[0].to, Where::Known(2));
        assert_eq!(got.targets[1].to, Where::Missing(String::new()), "nameless, from another computer");
        assert_eq!(plan(&p, &[], 2, &SPACES, NONE).targets[0].to, Where::Here);
    }

    #[test]
    fn a_large_plan_stays_quick() {
        let sets = (0..20).map(|i| set(&format!("g{i}"), &["a", "b", "c", "d"])).collect();
        let p = profile(vec![room(None, sets)]);
        let open: Vec<Candidate> = (0..120).map(|i| free(i, ["a", "b", "c", "e"][i as usize % 4], 1)).collect();
        let began = std::time::Instant::now();
        let got = plan(&p, &open, 1, &SPACES, NONE);
        assert_eq!(got.tally().reused, 60);
        assert!(began.elapsed().as_millis() < 2000, "{:?}", began.elapsed());
    }
}
