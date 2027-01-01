//! A visit of TabSpace: one tip for each feature, beside what it is about. It goes on by itself when the user does what the
//! tip says, and never stands in the way: a button goes on, another one stops.

use super::*;
use pages::Page;
use tips::{Answer, Words};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Group,
    Switch,
    Move,
    Windows,
    Menu,
    Split,
    Switcher,
    MissionControl,
    Palette,
    Workspaces,
    WayOut,
}

const STEPS: [Step; 11] = [
    Step::Group,
    Step::Switch,
    Step::Move,
    Step::Windows,
    Step::Menu,
    Step::Split,
    Step::Switcher,
    Step::MissionControl,
    Step::Palette,
    Step::Workspaces,
    Step::WayOut,
];

/// What changes by itself right after the last gesture of the user is not their answer to the new tip.
const CALM: Duration = Duration::from_millis(700);

/// What a group looked like when the tip appeared.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen {
    gid: u32,
    active: Win,
    frame: Rect,
    tabs: usize,
}

#[derive(Debug)]
pub(super) struct Tour {
    at: usize,
    since: Instant,
    groups: Vec<Seen>,
    /// What the tip is about was opened: the next tip comes once it is closed.
    opened: bool,
}

impl Step {
    /// Said beside the bar of a group. The others are said near the clock.
    const fn beside_group(self) -> bool {
        matches!(self, Self::Switch | Self::Move | Self::Windows | Self::Menu)
    }

    /// Command behind the button that shows the feature.
    const fn shows(self) -> Option<Id> {
        Some(match self {
            Self::Group => Id::NewGroup,
            Self::Switch => Id::NextTab,
            Self::Split => Id::SplitAcross,
            Self::Switcher => Id::Switcher,
            Self::MissionControl => Id::MissionControl,
            Self::Palette => Id::Palette,
            Self::Workspaces => Id::Workspaces,
            Self::Move | Self::Windows | Self::Menu | Self::WayOut => return None,
        })
    }

    /// Command whose keys are worth knowing.
    const fn keys(self) -> Option<Id> {
        match self {
            Self::WayOut => Some(Id::Quit),
            _ => self.shows(),
        }
    }

    fn words(self) -> (&'static str, Vec<&'static str>) {
        match self {
            Self::Group => (tr!("tour.group.title"), vec![tr!("tour.group.what")]),
            Self::Switch => (tr!("tour.switch.title"), vec![tr!("tour.switch.what")]),
            Self::Move => (tr!("tour.move.title"), vec![tr!("tour.move.what")]),
            Self::Windows => (tr!("tour.windows.title"), vec![tr!("tour.windows.add"), tr!("tour.windows.take-out")]),
            Self::Menu => (tr!("tour.menu.title"), vec![tr!("tour.menu.dots"), tr!("tour.menu.tab")]),
            Self::Split => (tr!("tour.split.title"), vec![tr!("tour.split.what"), tr!("tour.split.back")]),
            Self::Switcher => (tr!("tour.switcher.title"), vec![tr!("tour.switcher.what")]),
            Self::MissionControl => (tr!("tour.mission-control.title"), vec![tr!("tour.mission-control.what")]),
            Self::Palette => (tr!("tour.palette.title"), vec![tr!("tour.palette.what")]),
            Self::Workspaces => (tr!("tour.workspaces.title"), vec![tr!("tour.workspaces.what")]),
            Self::WayOut => (tr!("tour.way-out.title"), vec![tr!("tour.way-out.what"), tr!("tour.way-out.again")]),
        }
    }
}

impl App {
    /// At the very first start, near the clock: what TabSpace is for, how to begin, and how to leave.
    pub(super) fn greet(&mut self) {
        if !tips::wanted() || self.settings.has_seen(Tip::Welcome) || !self.groups.is_empty() {
            return;
        }
        let mut says = vec![tr!("tour.welcome.what").to_owned(), tr!("tour.way-out.what").to_owned()];
        says.extend(self.keys_line(Id::Quit));
        let words =
            Words { topic: "Welcome".into(), title: tr!("tour.welcome.title").into(), says, ..Words::default() };
        let answers = [
            (Answer::Tour, Id::Tour.get().title()),
            (Answer::MakeGroup, tr!("tour.make-group")),
            (Answer::Understood, tr!("tour.later")),
        ];
        self.say_near_clock(&words, &answers);
        self.settings.see(Tip::Welcome);
        self.save_settings();
    }

    /// From the start, whenever the user asks for it.
    pub(super) fn start_tour(&mut self) {
        self.close_manager();
        // Said again by the tour, in more words.
        self.settings.see(Tip::Welcome);
        self.settings.see(Tip::Group);
        self.save_settings();
        self.tip = None;
        // A group is there already: nothing to explain about making one.
        self.go_to_step(usize::from(!self.groups.is_empty()));
    }

    fn go_to_step(&mut self, at: usize) {
        self.tip = None;
        self.tour =
            (at < STEPS.len()).then(|| Tour { at, since: Instant::now(), groups: self.groups_now(), opened: false });
        self.mind_tour();
    }

    pub(super) fn answer_tour(&mut self, answer: Answer) -> Option<Menu> {
        let at = self.tour.as_ref()?.at;
        match answer {
            Answer::Next => self.go_to_step(at + 1),
            Answer::Stop => self.go_to_step(STEPS.len()),
            Answer::Show => {
                let id = STEPS[at].shows()?;
                let ctx = match self.groups.last() {
                    // Another window is in front: what is shown is about the last group.
                    Some(g) if self.front_group().is_none() => self.context_of(g.tabs.active()),
                    _ => self.context(),
                };
                let ran = self.run(&id.into(), &ctx, run::Source::Menu);
                return self.after(ran);
            }
            _ => {}
        }
        None
    }

    fn groups_now(&self) -> Vec<Seen> {
        let seen = |g: &Group| Seen { gid: g.id, active: g.tabs.active(), frame: g.frame, tabs: g.tabs.len() };
        self.groups.iter().map(seen).collect()
    }

    /// The user did what the tip says.
    fn step_done(&self, tour: &Tour) -> bool {
        let now = self.groups_now();
        let pairs = || tour.groups.iter().filter_map(|a| now.iter().find(|b| b.gid == a.gid).map(|b| (a, b)));
        match STEPS[tour.at] {
            Step::Group => self.groups.iter().any(|g| g.bar_shown),
            Step::Switch => pairs().any(|(a, b)| a.active != b.active),
            Step::Move => pairs().any(|(a, b)| (a.frame.l, a.frame.t) != (b.frame.l, b.frame.t)),
            Step::Windows => pairs().any(|(a, b)| a.tabs != b.tabs) || now.len() != tour.groups.len(),
            Step::Split => self.groups.iter().any(|g| g.split.is_some()),
            Step::Menu | Step::Switcher | Step::MissionControl | Step::Palette | Step::Workspaces => tour.opened,
            Step::WayOut => false,
        }
    }

    /// After each event: goes on if the user did what the tip says, and keeps the tip at its place.
    pub(super) fn mind_tour(&mut self) {
        let Some(tour) = &self.tour else { return };
        let step = STEPS[tour.at];
        let shelf = self.manager.as_ref().is_some_and(|m| m.page == Page::List && m.win.visible());
        // They fill the screen, or close when something else is clicked.
        let covered = self.overview.is_some() || self.palette.is_some() || self.switcher.is_some();
        let open = match step {
            Step::Menu => self.menu_open,
            Step::Switcher => self.switcher.is_some(),
            Step::MissionControl => self.overview.is_some(),
            Step::Palette => self.palette.is_some(),
            Step::Workspaces => shelf,
            _ => false,
        };
        let busy =
            open || covered || self.menu_open || self.drag.is_some() || self.groups.iter().any(|g| g.interactive);
        let calm = tour.since.elapsed() < CALM && !busy && !tour.opened && step != Step::Group;
        let done = !busy && !calm && self.step_done(tour);
        let now = calm.then(|| self.groups_now());
        let at = tour.at;
        if let Some(t) = &mut self.tour {
            t.opened |= open;
            if let Some(now) = now {
                t.groups = now;
            }
        }
        if done {
            return self.go_to_step(at + 1);
        }
        if covered {
            self.tip = None;
        } else {
            self.show_step(at);
        }
    }

    fn show_step(&mut self, at: usize) {
        let step = STEPS[at];
        let beside = |g: &Group| step.beside_group() && g.bar_shown;
        let g =
            self.front_group().filter(|&g| beside(&self.groups[g])).or_else(|| self.groups.iter().rposition(beside));
        let gid = g.map_or(0, |g| self.groups[g].id);
        let topic = format!("Tour-{step:?}");
        if self.tip.as_ref().is_some_and(|t| t.is_about(&topic, gid)) {
            return;
        }
        let (title, says) = step.words();
        let mut says: Vec<String> = says.into_iter().map(str::to_owned).collect();
        says.extend(step.keys().and_then(|id| self.keys_line(id)));
        let over = Some(ui_tr!("tour.step", n = at + 1, total = STEPS.len()));
        let words = Words { topic, gid, over, title: title.into(), says };
        let mut answers = vec![(Answer::Next, tr!("tour.next"))];
        if step == Step::WayOut {
            answers[0].1 = tr!("tour.finish");
        } else {
            if step == Step::Group {
                // Without a group, there is little to see further on.
                answers.insert(0, (Answer::Show, tr!("tour.make-group")));
            } else if step.shows().is_some() {
                answers.push((Answer::Show, tr!("tour.show")));
            }
            answers.push((Answer::Stop, tr!("tour.stop")));
        }
        match g {
            Some(g) => self.say_beside(g, &words, &answers),
            None => self.say_near_clock(&words, &answers),
        }
        // It waits for the user, however long they try.
        // SAFETY: timer of our control window; without effect if it is not running.
        unsafe { KillTimer(self.control.hwnd(), Shared::Tip as usize) };
    }

    /// The keys of a command, if they work.
    fn keys_line(&self, id: Id) -> Option<String> {
        let keys = self.settings.shortcut(id).filter(|_| self.settings.hotkeys)?;
        Some(ui_tr!("tour.keys", keys = keys))
    }
}

#[test]
fn the_tour_ends_with_the_way_out_and_shows_each_step_once() {
    assert_eq!(STEPS.last(), Some(&Step::WayOut));
    for (i, s) in STEPS.iter().enumerate() {
        assert!(!STEPS[..i].contains(s), "{s:?} twice");
        let (title, says) = s.words();
        assert!(!title.is_empty() && !says.is_empty(), "{s:?} says nothing");
    }
}
