//! Mission Control: every Space, its groups, their tabs and the other windows, on one screen.
//!
//! An ordinary window, made when it is asked for and destroyed when it loses the keyboard: closed, nothing runs and
//! nothing is kept. TabSpace draws the cards; DWM composes the live images over them. TabSpace never reads, keeps or
//! stores what the windows show. A window without an image keeps its icon and its title, and opens like the others.
//!
//! This file knows what is shown and what was asked. The picture itself is made in `overview_view.rs`.

use super::*;
use crate::model::bar::reveal;
use crate::model::look::Tint;
use crate::model::overview::{Entry, fit, search};
use crate::model::selection::Pick;
use crate::model::settings::Screen;
use crate::model::split::Split;
use crate::model::text;
use crate::platform::icon::Icon;
use crate::spaces;
use errand::Goal;
use overview_view::{self as view, Shot, View};
use pages::Page;
use space::{Destination, Reply, precise};
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::System::SystemServices::{MK_CONTROL, MK_SHIFT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_BACK, VK_DELETE, VK_ESCAPE, VK_F2, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SetWindowTextW, SystemParametersInfoW, WA_INACTIVE, WM_CHAR, WM_CLOSE, WS_EX_TOPMOST,
};

/// Wait after an event before reading everything again: they come in bursts.
pub(super) const REFRESH_MS: u32 = 40;
/// Time between two steps of an animation.
pub(super) const FRAME_MS: u32 = 10;
/// Length of the transitions.
pub(super) const FADE: Duration = Duration::from_millis(110);
/// Opacity of the first picture.
const OPENING: f64 = 0.35;
/// Time over a Space, with something in hand, before its contents are shown.
const SPRING_MS: u32 = 450;
/// Movement below which a press is a click, in logical pixels.
const SLACK: i32 = 6;
/// Virtual keys of letters are their capitals.
const KEY_S: u16 = b'S' as u16;
const KEY_O: u16 = b'O' as u16;
/// Longest text of a search.
const LONGEST: usize = 60;

/// A window on offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Tile {
    pub win: Win,
    pub app: String,
    pub title: String,
    /// Given by the user, empty if none.
    pub name: String,
    pub pinned: bool,
    pub tint: Option<Tint>,
    /// Where it is on the desktop, `None` if minimized.
    pub at: Option<Rect>,
    pub stack: Option<InStack>,
}

/// Stack of a tab, as Mission Control shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InStack {
    pub id: u32,
    pub name: String,
    pub tint: Option<Tint>,
}

impl Tile {
    /// Its name if it has one, else its title.
    pub fn called(&self) -> &str {
        if self.name.is_empty() { &self.title } else { &self.name }
    }
}

/// A group, or a window outside any group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CardOf {
    pub gid: Option<u32>,
    pub name: String,
    pub tabs: Vec<Tile>,
    pub active: usize,
    pub tint: Option<Tint>,
    pub sign: Option<Sign>,
    /// Tabs visible together, by their index, and the size of the group they share.
    pub layout: Option<(Split<usize>, (i32, i32))>,
}

impl CardOf {
    /// Tabs on the screen, the active one first.
    pub fn visible(&self) -> Vec<usize> {
        let split = self.layout.iter().filter(|l| !l.0.is_expanded()).flat_map(|l| l.0.panes());
        std::iter::once(self.active).chain(split.filter(|&t| t != self.active)).collect()
    }
    pub fn shows(&self, t: usize) -> bool {
        self.visible().contains(&t)
    }
    /// Where to draw what the group shows, in the room of its picture: every pane at its place, or tab `front` alone.
    pub fn stages(&self, front: usize, room: Rect, gap: i32) -> Vec<(usize, Rect)> {
        match &self.layout {
            Some((s, size)) if !s.is_expanded() && s.holds(front) => {
                // As large as the room allows: `fit` never makes anything larger than it is.
                s.places(fit(*size, room), gap)
            }
            _ => vec![(front, room)],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SpaceOf {
    pub id: u128,
    pub name: String,
    /// The groups first.
    pub cards: Vec<CardOf>,
    /// A Space of a screen, on that screen now.
    pub shown: bool,
}

impl SpaceOf {
    /// "2 groups, 5 windows"
    pub fn count(&self) -> String {
        let (groups, wins) = (self.groups(), self.cards.iter().map(|c| c.tabs.len()).sum());
        match (groups, wins) {
            (_, 0) => tr!("mission-control.empty").into(),
            (0, _) => ui_trn!("count.windows", wins),
            _ => text::list(&[ui_trn!("count.groups", groups), ui_trn!("count.windows", wins)]),
        }
    }
    fn groups(&self) -> usize {
        self.cards.iter().filter(|c| c.gid.is_some()).count()
    }
}

/// What a search found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hit {
    Space(usize),
    /// Space, card, tab.
    Tab(usize, usize, usize),
}

/// What the keyboard acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    /// The selected Space.
    Space,
    /// The button that makes a Space.
    New,
    /// Card of the selected Space, and its tab.
    Card(usize, usize),
    Hit(usize),
}

/// What is under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    Space(usize),
    New,
    Card(usize),
    Tab(usize, usize),
    Hit(usize),
    /// Buttons beside the name of the selected Space: saves it, or opens the workspaces.
    Save,
    Workspaces,
    /// Room of the selected Space, outside its cards.
    Room,
    Nothing,
}

/// What the mouse holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Load {
    Group(u32),
    /// A tab or a window outside any group.
    Window(Win),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Press {
    load: Load,
    /// Space it comes from.
    on: u128,
    from: (i32, i32),
    pub moving: bool,
}

/// What a release would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Onto {
    /// To this Space, alone if it was a tab.
    Space(u128),
    NewSpace,
    /// Into this card of the selected Space: joins the group, or makes one with the window. Two groups become one.
    Card(usize),
    /// At this place among the tabs of its own card.
    Slot(usize, usize),
}

/// Where the user asked to go: waiting for Windows to show the Space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Heading {
    Space(u128),
    Window(Win, u128),
}

#[derive(Debug)]
pub(super) struct Overview {
    pub win: Win,
    pub canvas: Canvas,
    /// Whole screen where it is.
    pub screen: Rect,
    pub spaces: Vec<SpaceOf>,
    pub current: u128,
    /// Selected Space, as an index of `spaces`.
    pub at: usize,
    pub focus: Focus,
    pub first_row: usize,
    pub query: String,
    pub hits: Vec<Hit>,
    pub hover: Spot,
    pub press: Option<Press>,
    /// Windows chosen together, as the controller knows them.
    pub chosen: Vec<Win>,
    /// Where the button went down: a click ends where it began, and Escape forgets it.
    down: Option<Spot>,
    pub drop: Option<Onto>,
    /// Said at the bottom instead of the help.
    pub note: Option<String>,
    /// Icons of the windows that no group knows.
    pub icons: HashMap<Win, Option<Icon>>,
    pub minis: Vec<Shot>,
    /// Live images still to place, then what the small ones must be.
    pub waiting: VecDeque<(Win, Rect)>,
    pub waiting_minis: VecDeque<(Win, Rect)>,
    pub planned_minis: Vec<(Win, Rect)>,
    pub shots: Vec<Shot>,
    /// Transition of the whole window, while it opens.
    opening: Option<Opening>,
    /// Start of the transition of the images, `None` once it is over.
    pub changed: Option<Instant>,
    pub animated: bool,
    /// Last place of the pointer: see `Navigator`.
    pointer: (i32, i32),
    /// Tells about the windows outside any group.
    others: HWINEVENTHOOK,
    /// Desktops of the windows outside any group that are not here.
    places: HashMap<Win, u128>,
    asked: HashSet<Win>,
    /// Window in use before.
    from: Win,
    heading: Option<Heading>,
    /// Empty Space whose removal waits for a second press of Delete.
    doomed: Option<u128>,
    /// Something changed since the last reading.
    pub stale: bool,
    /// Milliseconds before the first picture, for the bench.
    opened_in: f64,
}

impl Drop for Overview {
    fn drop(&mut self) {
        self.opening = None;
        // The images first: they belong to the window.
        self.minis.clear();
        self.shots.clear();
        // SAFETY: window and hook made by `open_overview`, given back only once, from the same thread.
        unsafe {
            UnhookWinEvent(self.others);
            DestroyWindow(self.win.hwnd());
        }
    }
}

/// The window becomes opaque, one step per picture of the screen. In another thread: taking the keyboard makes this one
/// wait for the application that had it.
#[derive(Debug)]
struct Opening {
    stop: Arc<AtomicBool>,
    steps: Option<JoinHandle<()>>,
}

impl Opening {
    fn start(w: Win) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let asked = stop.clone();
        let steps = std::thread::spawn(move || {
            let start = Instant::now();
            while !asked.load(Ordering::Relaxed) {
                let part = view::eased(start);
                view::set_opacity(w, OPENING + (1.0 - OPENING) * part);
                if part >= 1.0 {
                    break;
                }
                // SAFETY: call without argument; waits for the next picture of the screen.
                if unsafe { DwmFlush() } < 0 {
                    std::thread::sleep(Duration::from_millis(FRAME_MS.into()));
                }
            }
        });
        Self { stop, steps: Some(steps) }
    }
}

impl Drop for Opening {
    fn drop(&mut self) {
        // The window outlives the thread, by one picture at most.
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.steps.take() {
            let _ = t.join();
        }
    }
}

/// True if Windows shows its own animations.
pub(super) fn windows_animates() -> bool {
    let mut on = 1i32;
    // SAFETY: `on` is valid for writing, as this parameter requires.
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    on != 0
}

/// Only for navigation and reordering in Mission Control. Never remap window commands.
fn reading_key(key: u16, dir: text::Direction) -> u16 {
    match (dir, key) {
        (text::Direction::Rtl, VK_LEFT) => VK_RIGHT,
        (text::Direction::Rtl, VK_RIGHT) => VK_LEFT,
        _ => key,
    }
}

#[test]
fn only_horizontal_navigation_changes_with_reading_order() {
    use text::Direction::*;
    for key in [VK_UP, VK_DOWN, VK_TAB, VK_F2, VK_DELETE] {
        assert_eq!(reading_key(key, Rtl), key);
    }
    assert_eq!(reading_key(VK_LEFT, Rtl), VK_RIGHT);
    assert_eq!(reading_key(VK_RIGHT, Rtl), VK_LEFT);
    assert_eq!(reading_key(VK_LEFT, Ltr), VK_LEFT);
    assert_eq!(reading_key(VK_RIGHT, Ltr), VK_RIGHT);
}

impl Overview {
    pub fn space(&self) -> &SpaceOf {
        &self.spaces[self.at]
    }
    /// Tab in the hand of the user.
    pub fn held(&self) -> Option<Win> {
        self.press.and_then(|p| if let Load::Window(w) = p.load { Some(w) } else { None })
    }
    pub fn searching(&self) -> bool {
        !self.query.is_empty()
    }
    /// Tab shown large in card `i`: the one under the keyboard or the pointer, else the one in use.
    pub fn front(&self, i: usize) -> usize {
        match self.focus {
            Focus::Card(c, t) if c == i => t,
            _ => self.space().cards[i].active,
        }
    }
    pub fn tile(&self, h: Hit) -> Option<&Tile> {
        match h {
            Hit::Space(_) => None,
            Hit::Tab(s, c, t) => self.spaces.get(s)?.cards.get(c)?.tabs.get(t),
        }
    }
    /// Space where a window is shown.
    pub(super) fn space_of(&self, w: Win) -> Option<u128> {
        let has = |s: &&SpaceOf| s.cards.iter().any(|c| c.tabs.iter().any(|t| t.win == w));
        self.spaces.iter().find(has).map(|s| s.id)
    }
    fn focused(&self) -> Option<&Tile> {
        match self.focus {
            Focus::Card(c, t) => self.space().cards.get(c)?.tabs.get(t),
            Focus::Hit(i) => self.tile(*self.hits.get(i)?),
            Focus::Space | Focus::New => None,
        }
    }

    /// Shows the contents of another Space. Nothing moves on the desktop.
    pub(super) fn select(&mut self, at: usize) {
        if at != self.at && at < self.spaces.len() {
            self.at = at;
            self.first_row = 0;
            self.changed = self.animated.then(Instant::now);
        }
        self.focus = Focus::Space;
    }

    fn enter_cards(&mut self) {
        if let Some(c) = self.space().cards.first() {
            self.focus = Focus::Card(0, c.active);
        }
    }

    /// Searches again. The first result is ready for Enter.
    fn look(&mut self) {
        let mut all = Vec::new();
        let mut entries = Vec::new();
        // The Space on screen first, then the others in their order.
        let mut order: Vec<usize> = (0..self.spaces.len()).collect();
        order.sort_by_key(|&s| self.spaces[s].id != self.current);
        for s in order {
            let sp = &self.spaces[s];
            for (c, card) in sp.cards.iter().enumerate() {
                for (t, tab) in card.tabs.iter().enumerate() {
                    all.push(Hit::Tab(s, c, t));
                    let mut group = if card.gid.is_some() { card.name.clone() } else { String::new() };
                    if let Some(s) = &tab.stack {
                        group = format!("{group} {}", s.name);
                    }
                    let title =
                        if tab.name.is_empty() { tab.title.clone() } else { format!("{} {}", tab.name, tab.title) };
                    let (app, space) = (tab.app.clone(), sp.name.clone());
                    entries.push(Entry { app, title, group, space });
                }
            }
            all.push(Hit::Space(s));
            entries.push(Entry { app: sp.name.clone(), ..Entry::default() });
        }
        self.hits = search(&self.query, &entries).into_iter().map(|i| all[i]).collect();
    }

    fn typed(&mut self, query: String) {
        let was = self.searching();
        self.query = query;
        self.look();
        self.doomed = None;
        self.note = None;
        if self.searching() {
            self.focus = Focus::Hit(0);
        } else if was {
            self.focus = Focus::Space;
            self.enter_cards();
        }
        self.first_row = 0;
    }

    /// Arrows. Inside a group, left and right go through its tabs, then to the next card.
    fn walk(&mut self, key: u16, v: &View) {
        let cards = &self.space().cards;
        let edge = |c: usize, last: bool| Focus::Card(c, if last { cards[c].tabs.len() - 1 } else { 0 });
        let to = match (self.focus, key) {
            (Focus::Hit(i), VK_DOWN) => Focus::Hit((i + 1).min(self.hits.len().saturating_sub(1))),
            (Focus::Hit(i), VK_UP) => Focus::Hit(i.saturating_sub(1)),
            (Focus::Space, VK_LEFT) if self.at > 0 => return self.select(self.at - 1),
            (Focus::Space, VK_RIGHT) if self.at + 1 < self.spaces.len() => return self.select(self.at + 1),
            (Focus::Space, VK_RIGHT) => Focus::New,
            (Focus::New, VK_LEFT) => return self.select(self.spaces.len() - 1),
            (Focus::Space | Focus::New, VK_DOWN) => return self.enter_cards(),
            (Focus::Card(c, t), VK_LEFT) if t > 0 => Focus::Card(c, t - 1),
            (Focus::Card(c, t), VK_RIGHT) if t + 1 < cards[c].tabs.len() => Focus::Card(c, t + 1),
            (Focus::Card(c, _), VK_LEFT) if c > 0 => edge(c - 1, true),
            (Focus::Card(c, _), VK_RIGHT) if c + 1 < cards.len() => edge(c + 1, false),
            (Focus::Card(c, _), VK_UP) if c < v.grid.cols => Focus::Space,
            (Focus::Card(c, _), VK_UP) => Focus::Card(c - v.grid.cols, cards[c - v.grid.cols].active),
            (Focus::Card(c, _), VK_DOWN) if c / v.grid.cols + 1 < v.grid.rows() => {
                let c = (c + v.grid.cols).min(cards.len() - 1);
                Focus::Card(c, cards[c].active)
            }
            _ => return,
        };
        self.focus = to;
        self.reveal(v);
    }

    /// Scrolls so that the focused card is on screen.
    fn reveal(&mut self, v: &View) {
        if let Focus::Card(c, _) = self.focus {
            self.first_row = reveal(self.first_row, v.grid.shown, c / v.grid.cols);
        }
        self.first_row = self.first_row.min(v.grid.rows().saturating_sub(v.grid.shown));
    }

    /// Takes new contents, and keeps the selection on what it was.
    fn update(&mut self, spaces: Vec<SpaceOf>, current: u128) {
        let (id, held) = (self.space().id, self.focused().map(|t| t.win));
        self.spaces = spaces;
        self.current = current;
        let of = |id| self.spaces.iter().position(|s| s.id == id);
        let at = of(id).or_else(|| of(current)).unwrap_or(0);
        let moved = at != self.at || self.spaces[at].id != id;
        self.at = at;
        if self.searching() {
            self.look();
            let last = self.hits.len().saturating_sub(1);
            let again = self.hits.iter().position(|&h| held.is_some() && self.tile(h).map(|t| t.win) == held);
            if let Focus::Hit(i) = self.focus {
                self.focus = Focus::Hit(again.unwrap_or(i).min(last));
            }
        } else if let Focus::Card(c, _) = self.focus {
            let cards = &self.space().cards;
            let find =
                |w| cards.iter().enumerate().find_map(|(i, c)| Some((i, c.tabs.iter().position(|t| t.win == w)?)));
            self.focus = match held.filter(|_| !moved).and_then(find) {
                Some((c, t)) => Focus::Card(c, t),
                None if cards.is_empty() => Focus::Space,
                None => {
                    let c = c.min(cards.len() - 1);
                    Focus::Card(c, cards[c].active)
                }
            };
        }
        // Forgotten with their windows.
        let alive: HashSet<Win> =
            self.spaces.iter().flat_map(|s| &s.cards).flat_map(|c| &c.tabs).map(|t| t.win).collect();
        self.icons.retain(|w, _| alive.contains(w));
    }

    /// Name of what the keyboard is on, for screen readers: they read the title of the window.
    fn say(&self) {
        let space = &self.space().name;
        let text = match self.focus {
            Focus::New => tr!("spaces.new").to_owned(),
            Focus::Space => {
                tr!("mission-control.spoken.space", space = bidi::name(space), content = self.space().count())
            }
            Focus::Card(c, _) => {
                let name = self
                    .space()
                    .cards
                    .get(c)
                    .filter(|c| c.gid.is_some())
                    .map_or(tr!("mission-control.spoken.no-group"), |c| &c.name);
                self.focused().map_or_else(String::new, |t| {
                    let mut parts = vec![bidi::name(t.called()).into_owned()];
                    parts.extend(t.pinned.then(|| tr!("tabs.spoken.pinned").to_owned()));
                    parts.extend(t.stack.as_ref().map(|s| tr!("stacks.spoken", stack = s.name)));
                    parts.extend(
                        self.chosen.contains(&t.win).then(|| tr!("mission-control.spoken.selected").to_owned()),
                    );
                    parts.push(ui_tr!(
                        "mission-control.spoken.place",
                        application = t.app,
                        group = name,
                        space = space
                    ));
                    text::list(&parts)
                })
            }
            Focus::Hit(i) => match self.hits.get(i) {
                None => tr!("common.nothing-found").to_owned(),
                Some(&Hit::Space(s)) => ui_tr!("mission-control.spoken.one-space", space = self.spaces[s].name),
                Some(&h) => self
                    .tile(h)
                    .map_or_else(String::new, |t| format!("{}, {}", bidi::name(t.called()), bidi::name(&t.app))),
            },
        };
        // SAFETY: zero-terminated text, alive during the call.
        unsafe { SetWindowTextW(self.win.hwnd(), wide(&text).as_ptr()) };
    }

    /// State for the bench: places to click, no title.
    pub fn dump(&self, s: &mut String) {
        let (sp, v) = (self.space(), View::of(self));
        let (l, t) = (self.screen.l, self.screen.t);
        let at = |r: Rect| format!("{},{},{},{}", r.l + l, r.t + t, r.r + l, r.b + t);
        let focus = self.focused().map_or(0, |t| t.win.0);
        let _ = writeln!(
            s,
            "overview win={} selected={:x} focus={focus} on={} query={} hits={} images={} minis={} opened={:.1} room={} chosen={}",
            self.win.0,
            sp.id,
            match self.focus {
                Focus::Space => "space",
                Focus::New => "new",
                Focus::Card(..) => "card",
                Focus::Hit(_) => "hit",
            },
            self.query.len(),
            self.hits.len(),
            self.shots.len(),
            self.minis.len(),
            self.opened_in,
            at(v.main),
            self.chosen.len(),
        );
        for (o, r) in self.spaces.iter().zip(&v.tiles) {
            let _ = writeln!(s, "ov-space {:x} {} cards={}", o.id, r.map_or("-".into(), at), o.cards.len());
        }
        let _ = writeln!(s, "ov-new {}", at(v.new));
        if let Some(note) = &self.note {
            let _ = writeln!(s, "ov-note {note}");
        }
        if !self.searching() {
            let _ = writeln!(s, "ov-save {}\nov-workspaces {}", at(v.save), at(v.workspaces));
        }
        for (i, c) in sp.cards.iter().enumerate().filter(|_| !self.searching()) {
            let Some(r) = v.card(i, self.first_row) else { continue };
            let _ = writeln!(s, "ov-card {} {}", c.gid.unwrap_or(0), at(r));
            for (t, r) in v.chips(self, i, r) {
                let _ = writeln!(s, "ov-tab {} {}", c.tabs[t].win.0, at(r));
            }
            for (t, r) in v.panes(self, i, r) {
                let _ = writeln!(s, "ov-pane {} {}", c.tabs[t].win.0, at(r));
            }
        }
        for (i, r) in v.hits(self) {
            let w = self.tile(self.hits[i]).map_or(0, |t| t.win.0);
            let _ = writeln!(s, "ov-hit {w} {}", at(r));
        }
    }
}

impl App {
    /// Opens Mission Control, or closes it if it is there.
    pub(super) fn open_overview(&mut self) {
        if self.overview.is_some() {
            return self.close_overview();
        }
        let start = Instant::now();
        self.close_picker();
        self.navigator = None;
        self.palette = None;
        self.end_rename(true);
        self.cancel_drag();
        self.unselect();
        self.card = None;
        self.sweep();
        self.layout = Layout::read();
        let from = win::foreground();
        let m = match self.settings.screen {
            Screen::Active if from.exists() => Monitor::at_rect(from.visible_rect().unwrap_or_default()),
            _ => {
                let (x, y) = win::cursor();
                Monitor::at_point(x, y)
            }
        };
        let refused = isolation::is_test() && std::env::var("TABSPACE_FAULT").as_deref() == Ok("no-overview");
        let canvas = Canvas::try_new(m.full.w(), m.full.h(), m.dpi).filter(|_| !refused);
        let Some(canvas) = canvas else {
            // The small navigator needs far less, and goes everywhere too.
            self.diary.note("Mission Control could not be drawn: the navigator takes its place");
            return self.open_navigator();
        };
        let (spaces, current) = self.rooms_of(&HashMap::new(), m.full);
        let w = create_window("TabSpaceOverview", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        w.place_own(m.full, ZOrder::Keep);
        let at = spaces.iter().position(|s| s.id == current).unwrap_or(0);
        let mut o = Overview {
            win: w,
            canvas,
            screen: m.full,
            spaces,
            current,
            at,
            focus: Focus::Space,
            first_row: 0,
            query: String::new(),
            hits: Vec::new(),
            hover: Spot::Nothing,
            press: None,
            chosen: Vec::new(),
            down: None,
            drop: None,
            note: None,
            icons: HashMap::new(),
            minis: Vec::new(),
            waiting: VecDeque::new(),
            waiting_minis: VecDeque::new(),
            planned_minis: Vec::new(),
            shots: Vec::new(),
            opening: None,
            changed: None,
            animated: self.settings.animations && windows_animates(),
            pointer: win::cursor(),
            others: hook_others(),
            places: HashMap::new(),
            asked: HashSet::new(),
            from,
            heading: None,
            doomed: None,
            stale: false,
            opened_in: 0.0,
        };
        o.enter_cards();
        let used = root_owner(from);
        for (c, card) in o.spaces[o.at].cards.iter().enumerate() {
            if let Some(t) = card.tabs.iter().position(|t| t.win == used) {
                o.focus = Focus::Card(c, t);
            }
        }
        let v = View::of(&o);
        o.reveal(&v);
        o.draw(self.theme, &self.reg);
        view::set_opacity(w, if o.animated { OPENING } else { 1.0 });
        // SAFETY: window of this thread.
        unsafe { ShowWindow(w.hwnd(), SW_SHOWNOACTIVATE) };
        o.canvas.copy_to(w);
        o.opening = o.animated.then(|| Opening::start(w));
        o.place_images();
        w.activate();
        o.opened_in = start.elapsed().as_secs_f64() * 1000.0;
        o.say();
        self.overview = Some(o);
        self.arm_shared(Shared::Frame, FRAME_MS);
        // The rest may take longer: icons of other programs, desktops of the windows that are elsewhere.
        self.arm_shared(Shared::Overview, FRAME_MS);
    }

    /// Closes without going anywhere: the window in use before gets the keyboard back.
    pub(super) fn close_overview(&mut self) {
        let Some(o) = self.overview.take() else { return };
        self.end_carry();
        self.unselect();
        let (from, had_keyboard) = (o.from, win::foreground() == o.win);
        if had_keyboard && from.exists() && from.visible() && !from.cloaked() && !from.minimized() {
            from.activate();
        }
        drop(o);
        if had_keyboard {
            self.refocus();
        }
    }

    /// What there is to show, and the Space on screen. `places`: desktops of the windows that no group knows.
    pub(super) fn spaces_of(&self, places: &HashMap<Win, u128>) -> (Vec<SpaceOf>, u128) {
        // Without the list of the desktops, one Space holds what is on screen.
        let here = self.here();
        let mut spaces: Vec<SpaceOf> = self.layout.as_ref().map_or_else(
            || vec![SpaceOf { id: 0, name: tr!("spaces.this-desktop").into(), cards: Vec::new(), shown: false }],
            |l| {
                // In a test, the names given by the user stay out of the pictures.
                let shown = |id| !isolation::is_test() || isolation::may_change_desktop(id);
                let plain = |id| tr!("spaces.desktop-numbered", number = l.position(id).map_or(0, |p| p + 1));
                let name = |id| l.label(id).filter(|_| shown(id)).unwrap_or_else(|| plain(id));
                l.desktops()
                    .iter()
                    .map(|d| SpaceOf { id: d.id, name: name(d.id), cards: Vec::new(), shown: false })
                    .collect()
            },
        );
        let of = |id: u128| spaces.iter().position(|s| s.id == id);
        let now = of(here).unwrap_or(0);
        let mut cards: Vec<(usize, CardOf)> = Vec::new();
        for (g, gr) in self.groups.iter().enumerate() {
            let tile = |&w: &Win| {
                let m = self.reg.get(w);
                Tile {
                    win: w,
                    app: m.map_or_else(String::new, |m| shown_name(stem(&m.exe))),
                    title: m.map_or_else(String::new, |m| m.title.clone()),
                    name: m.map_or_else(String::new, |m| m.name.clone()),
                    pinned: gr.tabs.is_pinned(w),
                    tint: self.tint_of(w),
                    at: (!gr.minimized).then(|| gr.slot(w)),
                    stack: gr.tabs.stack_of(w).map(|s| InStack {
                        id: s.id,
                        name: self.stack_label(g, s),
                        tint: s.tint,
                    }),
                }
            };
            let tabs = gr.tabs.items().iter().map(tile).collect();
            let layout = gr.split.as_ref().and_then(|s| s.map(|w| gr.tabs.position(w)));
            let card = CardOf {
                gid: Some(gr.id),
                name: self.label(g),
                tabs,
                active: gr.tabs.active_index(),
                tint: gr.look.tint,
                sign: self.sign_of(g),
                layout: layout.map(|s| (s, (gr.frame.w(), gr.frame.h()))),
            };
            cards.push((of(gr.space).unwrap_or(now), card));
        }
        let loose = win::applications().into_iter().map(|w| (w, now));
        // Hidden while its desktop is on screen, or on no precise one: a window that Windows keeps asleep.
        let away = win::applications_elsewhere();
        let place = |w: Win| places.get(&w).filter(|&&p| p != here).and_then(|&p| of(p)).map(|s| (w, s));
        for (w, s) in loose.chain(away.into_iter().filter_map(place)) {
            if self.reg.get(w).is_some() || !isolation::may_touch(w) {
                continue;
            }
            let Some(exe) = win::process_path(w.owner_ids().0).filter(|e| !self.settings.excludes(e)) else { continue };
            let at = if w.minimized() { None } else { w.visible_rect() };
            let title = w.title();
            // Applications of the Store share one host, whose name says nothing.
            let host = stem(&exe).eq_ignore_ascii_case("ApplicationFrameHost");
            let app = if host { title.clone() } else { shown_name(stem(&exe)) };
            let name = app.clone();
            let tint = self.settings.app_tint(&exe);
            let tile = Tile { win: w, app, title, name: String::new(), pinned: false, tint, at, stack: None };
            cards.push((
                s,
                CardOf { gid: None, name, tabs: vec![tile], active: 0, tint: None, sign: None, layout: None },
            ));
        }
        for (s, c) in cards {
            spaces[s].cards.push(c);
        }
        (spaces, here)
    }

    /// Reads everything again, and draws only if something changed.
    pub(super) fn refresh_overview(&mut self) {
        if self.overview.is_none() {
            return;
        }
        let unknown: Vec<Win> = {
            let known = |w: &Win| self.reg.get(*w).is_some() || !isolation::may_touch(*w);
            win::applications_elsewhere().into_iter().filter(|w| !known(w)).collect()
        };
        let (places, screen) = self.overview.as_ref().map(|o| (o.places.clone(), o.screen)).unwrap_or_default();
        let (spaces, current) = self.rooms_of(&places, screen);
        let theme = self.theme;
        let Some(o) = self.overview.as_mut() else { return };
        o.stale = false;
        // Asked once per window: some are never on a precise desktop.
        let new: Vec<Win> = unknown.into_iter().filter(|w| o.asked.insert(*w)).collect();
        let icons = o.icons.len();
        for t in spaces.iter().flat_map(|s| &s.cards).filter(|c| c.gid.is_none()).flat_map(|c| &c.tabs) {
            o.icons.entry(t.win).or_insert_with(|| Icon::of(t.win));
        }
        if o.icons.len() != icons || o.spaces != spaces || o.current != current {
            o.update(spaces, current);
            o.chosen = self.selected.items().to_vec();
            let v = View::of(o);
            o.reveal(&v);
            o.draw(theme, &self.reg);
            o.canvas.copy_to(o.win);
            o.say();
            self.animate_overview();
        }
        if !new.is_empty() && self.spaces_ok {
            self.ask(move || {
                let at = Helper::locate(&new);
                Reply::Placed(at.map(|at| new.into_iter().zip(at).collect()))
            });
        }
    }

    /// Something happened to a window of another program. Most of them are parts of windows, and change nothing here.
    pub(super) fn around(&mut self, ev: u32, w: Win) {
        let Some(o) = self.overview.as_mut() else { return };
        let shown = |t: &Tile| t.win == w;
        let ours = o.spaces.iter().flat_map(|s| &s.cards).any(|c| c.tabs.iter().any(shown));
        let new = ev == EVENT_OBJECT_SHOW && !ours && w.is_application_somewhere();
        if (new || ours && ev != EVENT_OBJECT_SHOW) && !std::mem::replace(&mut o.stale, true) {
            self.arm_shared(Shared::Overview, REFRESH_MS);
        }
    }

    /// Desktops of the windows that no group knows.
    pub(super) fn windows_placed(&mut self, at: Vec<(Win, u128)>) {
        self.placed_for_switcher(&at);
        if let Some(o) = self.overview.as_mut() {
            o.places.extend(at.into_iter().filter(|x| precise(x.1)));
            self.refresh_overview();
        }
    }

    fn redraw_overview(&mut self) {
        if let Some(o) = self.overview.as_mut() {
            o.chosen = self.selected.items().to_vec();
            o.draw(self.theme, &self.reg);
            o.canvas.copy_to(o.win);
            o.say();
            self.animate_overview();
        }
    }

    /// One step of the transitions and of the live images. The timer stops with them.
    pub(super) fn animate_overview(&mut self) {
        let Some(o) = self.overview.as_mut() else { return };
        o.place_images();
        if o.moving() {
            self.arm_shared(Shared::Frame, FRAME_MS);
        }
    }

    pub(super) fn on_overview(&mut self, m: u32, w: usize, at: (i32, i32)) -> Option<Menu> {
        if m == WM_RBUTTONUP {
            return self.overview_menu(at);
        }
        self.overview_does(m, w, at);
        None
    }

    fn overview_does(&mut self, m: u32, w: usize, at: (i32, i32)) {
        let Some(o) = self.overview.as_mut() else { return };
        match m {
            WM_PAINT => return o.canvas.copy_to(o.win),
            WM_CLOSE => return self.close_overview(),
            // Its own name field, or its own menu, takes the keyboard for a moment.
            WM_ACTIVATE if w as u32 & 0xffff != WA_INACTIVE || self.rename.is_some() || self.menu_open => return,
            WM_ACTIVATE => return self.leave_overview(),
            WM_KEYDOWN => return self.overview_key(w as u16),
            WM_CHAR => {
                if let Some(c) = char::from_u32(w as u32).filter(|c| *c != ' ' || o.searching())
                    && let Some(query) = crate::model::search::append(&o.query, c, LONGEST, text::Direction::current())
                {
                    o.typed(query);
                    self.redraw_overview();
                }
                return;
            }
            WM_MOUSEWHEEL => {
                let v = View::of(o);
                let last = v.grid.rows().saturating_sub(v.grid.shown);
                let up = (w >> 16) as i16 > 0;
                if let Focus::Hit(_) = o.focus {
                    o.walk(if up { VK_UP } else { VK_DOWN }, &v);
                } else {
                    o.first_row = if up { o.first_row.saturating_sub(1) } else { (o.first_row + 1).min(last) };
                }
                return self.redraw_overview();
            }
            _ => {}
        }
        if self.rename.is_some() && m == WM_LBUTTONDOWN {
            self.end_rename(true);
        }
        match m {
            WM_MOUSEMOVE => self.overview_moved(at),
            WM_LBUTTONDOWN => self.overview_pressed(at, Pick::of(w as u32 & MK_CONTROL != 0, w as u32 & MK_SHIFT != 0)),
            WM_LBUTTONUP => self.overview_released(at),
            WM_CAPTURECHANGED if self.overview.as_ref().is_some_and(|o| o.press.is_some()) => {
                self.end_carry();
                self.redraw_overview();
            }
            _ => {}
        }
    }

    /// Another window has the keyboard: Mission Control goes, and touches nothing.
    fn leave_overview(&mut self) {
        self.end_carry();
        self.overview = None;
        self.unselect();
    }

    // --- Keyboard -----------------------------------------------------------------------------

    fn overview_key(&mut self, vk: u16) {
        let Some(o) = self.overview.as_mut() else { return };
        let v = View::of(o);
        let vk = reading_key(vk, v.direction);
        let doomed = o.doomed.take();
        if o.note.is_some() && o.heading.is_none() {
            o.note = None;
        }
        match vk {
            VK_LEFT | VK_RIGHT if win::ctrl_held() && o.focus == Focus::Space => {
                let id = o.space().id;
                return self.overview_shift(id, vk == VK_RIGHT);
            }
            VK_LEFT | VK_RIGHT if win::ctrl_held() => {
                if let Focus::Card(c, t) = o.focus {
                    let to = if vk == VK_LEFT { t.checked_sub(1) } else { Some(t + 1) };
                    let card = &o.space().cards[c];
                    if let (Some(to), Some(w)) =
                        (to.filter(|&to| to < card.tabs.len()), card.tabs.get(t).map(|t| t.win))
                    {
                        // The choice follows its window when the picture is made again.
                        return self.overview_reorder(w, to);
                    }
                }
                return;
            }
            KEY_S if win::ctrl_held() => return self.overview_workspaces(true),
            KEY_O if win::ctrl_held() => return self.overview_workspaces(false),
            VK_ESCAPE if o.press.is_some_and(|p| p.moving) => self.end_carry(),
            VK_ESCAPE if !self.selected.is_empty() => _ = self.selected.clear(),
            VK_SPACE if !o.searching() => {
                let Some(w) = o.focused().map(|t| t.win) else { return };
                self.selected.toggle(w);
            }
            VK_ESCAPE if o.searching() => o.typed(String::new()),
            VK_ESCAPE => return self.close_overview(),
            VK_RETURN => return self.overview_accept(),
            VK_BACK if o.searching() => {
                if let Some(query) = crate::model::search::backspace(&o.query, text::Direction::current()) {
                    o.typed(query);
                }
            }
            VK_TAB if !o.searching() => match o.focus {
                Focus::Card(..) => o.focus = Focus::Space,
                _ => o.enter_cards(),
            },
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => o.walk(vk, &v),
            VK_F2 => {
                let tab = o.focused().map(|t| t.win).filter(|_| win::shift_held());
                return self.overview_rename(tab);
            }
            VK_DELETE if o.focus == Focus::Space => self.overview_remove(doomed),
            _ => return,
        }
        self.redraw_overview();
    }

    fn overview_accept(&mut self) {
        let Some(o) = self.overview.as_ref() else { return };
        match o.focus {
            Focus::Space => self.overview_go(Heading::Space(o.space().id)),
            Focus::New => self.add_space(),
            Focus::Card(..) | Focus::Hit(_) => {
                let space = |s: usize| o.spaces[s].id;
                let to = match o.focus {
                    Focus::Hit(i) => match o.hits.get(i) {
                        Some(&Hit::Space(s)) => Some(Heading::Space(space(s))),
                        Some(&h @ Hit::Tab(s, ..)) => o.tile(h).map(|t| Heading::Window(t.win, space(s))),
                        None => None,
                    },
                    _ => o.focused().map(|t| Heading::Window(t.win, o.space().id)),
                };
                if let Some(to) = to {
                    self.overview_go(to);
                }
            }
        }
    }

    // --- Going somewhere ----------------------------------------------------------------------

    /// Goes to a Space or to a window. Mission Control hides everything until the right window is in front: no other
    /// tab and no other desktop is seen on the way.
    fn overview_go(&mut self, to: Heading) {
        let here = self.here();
        if let Heading::Space(id) = to
            && let Some(id) = local::screen_space(id)
        {
            return self.overview_to_local(id);
        }
        // The windows of the Spaces of the screens are all on this desktop.
        let to = if let Heading::Window(w, id) = to { Heading::Window(w, self.desktop_of(id)) } else { to };
        let (id, gone) = match to {
            Heading::Space(id) => (id, false),
            Heading::Window(w, id) => (id, !w.exists()),
        };
        if gone {
            return self.refresh_overview();
        }
        if id == here || id == 0 || !self.spaces_ok {
            return self.arrived(to);
        }
        let name = self.layout.as_ref().and_then(|l| l.label(id)).unwrap_or_default();
        let Some(o) = self.overview.as_mut() else { return };
        if o.heading.replace(to).is_none() {
            o.note = Some(ui_tr!("mission-control.going-to", name = name));
            self.ask(move || Reply::Switched(id, Helper::switch(id)));
            self.redraw_overview();
        }
    }

    /// Windows went to desktop `id`, or not. True if Mission Control had asked for it.
    pub(super) fn arrive(&mut self, id: u128, ok: bool) -> bool {
        let asked = |h: &mut Heading| matches!(*h, Heading::Space(s) | Heading::Window(_, s) if s == id);
        let Some(to) = self.overview.as_mut().and_then(|o| o.heading.take_if(asked)) else { return false };
        if ok || matches!(to, Heading::Window(..)) {
            // Without the helper, Windows goes by itself to the desktop of a window that becomes active.
            self.arrived(to);
        } else {
            self.leave_overview();
            self.go_by_a_window(id);
        }
        true
    }

    fn arrived(&mut self, to: Heading) {
        self.layout = Layout::read();
        match to {
            Heading::Space(id) if id == self.here() || id == 0 => {
                // The window in use before belongs to another Space, unless nothing changed.
                self.close_overview();
            }
            Heading::Space(id) => {
                self.leave_overview();
                self.go_by_a_window(id);
            }
            Heading::Window(w, _) => {
                // Behind Mission Control: nothing is seen on the way.
                if self.is_away(w) {
                    self.reveal(w);
                }
                match self.group_of(w) {
                    Some(g) => self.select(g, w),
                    None => {
                        if w.minimized() {
                            w.unminimize();
                        }
                        w.activate();
                    }
                }
                self.leave_overview();
            }
        }
    }

    // --- Spaces -------------------------------------------------------------------------------

    pub(super) fn overview_says(&mut self, text: String) {
        if let Some(o) = self.overview.as_mut() {
            o.note = Some(text);
            self.redraw_overview();
        }
    }

    /// The user moves something: the desktops are asked again even if they did not answer before, and what was said about
    /// the last move is over.
    fn ask_desktops_again(&mut self) {
        self.spaces_ok = true;
        if let Some(o) = self.overview.as_mut()
            && o.heading.is_none()
            && o.note.take().is_some()
        {
            self.redraw_overview();
        }
    }

    /// Makes a Space without going there.
    fn add_space(&mut self) {
        if let Some(id) = self.overview.as_ref().and_then(|o| local::screen_space(o.space().id)) {
            return self.add_local(id);
        }
        self.ask_desktops_again();
        self.ask(|| Reply::Added(Helper::create("")));
    }

    pub(super) fn space_added(&mut self, id: Option<u128>) {
        let Some(id) = id else {
            self.spaces_failed("creating a desktop");
            if !spaces::without_explorer() {
                self.say_why(tr!("mission-control.cannot-create"));
            }
            return;
        };
        self.layout = Layout::read();
        self.refresh_overview();
        if let Some(o) = self.overview.as_mut()
            && let Some(at) = o.spaces.iter().position(|s| s.id == id)
        {
            o.select(at);
            o.note = Some(tr!("spaces.new-hint").into());
            self.redraw_overview();
        }
    }

    /// Removes the selected Space if nothing is on it, at the second press.
    fn overview_remove(&mut self, doomed: Option<u128>) {
        let (here, ok) = (self.here(), self.spaces_ok);
        if let Some(id) = self.overview.as_ref().and_then(|o| local::screen_space(o.space().id)) {
            // Empty, and as easy to make again: nothing to confirm.
            if let Err(why) = self.remove_local(id)
                && let Some(o) = self.overview.as_mut()
            {
                o.note = Some(why);
            }
            return;
        }
        let Some(o) = self.overview.as_mut() else { return };
        let (id, name) = (o.space().id, o.space().name.clone());
        let why = if !ok {
            tr!("spaces.no-answer")
        } else if !o.space().cards.is_empty() {
            tr!("mission-control.only-empty")
        } else if id == here || id == 0 {
            tr!("mission-control.not-on-screen")
        } else if doomed != Some(id) {
            o.doomed = Some(id);
            o.note = Some(ui_tr!("mission-control.delete-again", name = name));
            return;
        } else {
            return self.ask(move || Reply::Removed(Helper::remove(&[id], here)));
        };
        o.note = Some(why.into());
    }

    pub(super) fn space_removed(&mut self, ok: bool) {
        if !ok {
            self.notify(tr!("mission-control.not-removed"));
        }
        self.layout = Layout::read();
        self.refresh_overview();
    }

    /// Opens the field on the name of tab `w`, else of the selected Space, or of the group under the keyboard.
    pub(super) fn overview_rename(&mut self, w: Option<Win>) {
        let Some(o) = self.overview.as_ref() else { return };
        let v = View::of(o);
        let dpi = o.canvas.dpi;
        let th = self.theme;
        let screen = |r: Rect| r.offset(o.screen.l, o.screen.t);
        let space_label = |r| rename::Label {
            centered: true,
            ..rename::Label::new(screen(v.space_name(r)), gfx::mix(th.bar, th.text, 8), th.text)
        };
        match o.focus {
            Focus::Space => {
                let id = o.space().id;
                if let (Some(r), Some(id)) = (v.tiles[o.at], local::screen_space(id)) {
                    let name = self.local_name(id);
                    return self.open_field(rename::Named::Local(id), space_label(r), dpi, &name);
                }
                let name = self.layout.iter().flat_map(Layout::desktops).find(|d| d.id == id).map(|d| d.name.clone());
                if let (Some(r), Some(name)) = (v.tiles[o.at], name) {
                    let at = space_label(r);
                    self.open_field(rename::Named::Space(id), at, dpi, &name);
                }
            }
            Focus::Card(c, t) if w.is_some() => {
                let Some((w, r)) = w.zip(v.card(c, o.first_row)) else { return };
                let Some((_, chip)) = v.chips(o, c, r).into_iter().find(|x| x.0 == t) else { return };
                if let Some(name) =
                    self.reg.get(w).filter(|_| self.group_of(w).is_some()).map(|m| m.called().to_owned())
                {
                    let tab = &o.space().cards[c].tabs[t];
                    let room = v.chip_name(chip, tab.pinned);
                    let mut label = rename::Label::new(
                        screen(Rect { t: room.t + scale(3, dpi), b: room.b - scale(3, dpi), ..room }),
                        th.accent,
                        th.on_accent,
                    );
                    if tab.name.is_empty() {
                        label.face = Face::Text;
                    }
                    self.open_field(rename::Named::Tab(w), label, dpi, &name);
                }
            }
            Focus::Card(c, _) => {
                let place = v.card(c, o.first_row).zip(o.space().cards[c].gid);
                if let Some((r, gid)) = place
                    && let Some(g) = self.index(gid)
                {
                    let card = &o.space().cards[c];
                    let side = o.canvas.measure(&view::counted(card), Face::Text);
                    let room = v.title_name(r, card.sign.is_some(), side);
                    let at = rename::Label::new(screen(room), th.tab, th.text);
                    let name = self.groups[g].name.clone();
                    self.open_field(rename::Named::Group(gid), at, dpi, &name);
                }
            }
            _ => {}
        }
    }

    /// The name field is closed: the keyboard comes back here, or was taken by another program.
    pub(super) fn back_to_overview(&mut self, had_keyboard: bool) {
        match &self.overview {
            Some(o) if had_keyboard => {
                o.win.activate();
                self.arm_shared(Shared::Overview, REFRESH_MS);
            }
            Some(o) if win::foreground() != o.win => self.leave_overview(),
            _ => {}
        }
    }

    // --- Mouse --------------------------------------------------------------------------------

    fn overview_moved(&mut self, at: (i32, i32)) {
        let Some(o) = self.overview.as_mut() else { return };
        // Windows also says that the pointer moves when a window appears under it.
        if std::mem::replace(&mut o.pointer, win::cursor()) == o.pointer && o.press.is_none() {
            return;
        }
        let v = View::of(o);
        let spot = v.spot(o, at);
        let before = (o.hover, o.focus, o.drop);
        let entered = std::mem::replace(&mut o.hover, spot) != spot;
        if let Some(mut p) = o.press {
            let slack = scale(SLACK, o.canvas.dpi);
            p.moving |= (at.0 - p.from.0).abs() > slack || (at.1 - p.from.1).abs() > slack;
            o.press = Some(p);
            if p.moving {
                return self.overview_carry(p, spot, entered);
            }
        } else {
            match spot {
                Spot::Tab(c, t) => o.focus = Focus::Card(c, t),
                Spot::Card(c) => {
                    let known = matches!(o.focus, Focus::Card(f, _) if f == c);
                    let active = (!known).then(|| o.space().cards[c].active);
                    o.focus = v.pane(o, c, at).or(active).map_or(o.focus, |t| Focus::Card(c, t));
                }
                Spot::Hit(i) => o.focus = Focus::Hit(i),
                _ => {}
            }
        }
        if (o.hover, o.focus, o.drop) != before {
            self.redraw_overview();
        }
    }

    fn overview_pressed(&mut self, at: (i32, i32), pick: Option<Pick>) {
        let Some(o) = self.overview.as_mut() else { return };
        let on = o.space().id;
        let cards = &o.space().cards;
        let spot = View::of(o).spot(o, at);
        let load = match spot {
            Spot::Tab(c, t) => Some(Load::Window(cards[c].tabs[t].win)),
            Spot::Card(c) => Some(cards[c].gid.map_or(Load::Window(cards[c].tabs[0].win), Load::Group)),
            _ => None,
        };
        if let (Some(pick), Some(Load::Window(w)), Spot::Tab(c, _) | Spot::Card(c)) = (pick, load, spot) {
            let card = &cards[c];
            let order: Vec<Win> = card.tabs.iter().map(|t| t.win).collect();
            match pick {
                // Nothing here is "in use" yet: only what is pressed is chosen.
                Pick::Toggle => self.selected.toggle(w),
                _ => self.selected.pick(pick, &order, order[card.active], w),
            }
            return self.redraw_overview();
        }
        if !matches!(load, Some(Load::Window(w)) if self.selected.contains(w)) && self.selected.clear() {
            o.chosen.clear();
        }
        o.down = Some(spot);
        o.press = load.map(|load| Press { load, on, from: at, moving: false });
        if o.press.is_some() {
            // SAFETY: window of this thread; it receives the mouse until the release.
            unsafe { SetCapture(o.win.hwnd()) };
        }
    }

    fn overview_released(&mut self, at: (i32, i32)) {
        let Some(o) = self.overview.as_mut() else { return };
        let (press, drop, down) = (o.press, o.drop, o.down);
        let spot = View::of(o).spot(o, at);
        self.end_carry();
        if let Some(p) = press.filter(|p| p.moving) {
            if let Some(d) = drop {
                self.overview_drop(p, d);
            }
            return self.redraw_overview();
        }
        let Some(o) = self.overview.as_mut().filter(|_| down == Some(spot)) else { return };
        match spot {
            // The first click shows what is there, the second one goes there.
            Spot::Space(i) if i == o.at => {
                let id = o.space().id;
                self.overview_go(Heading::Space(id));
            }
            Spot::Space(i) => {
                o.select(i);
                self.redraw_overview();
            }
            Spot::New => self.add_space(),
            Spot::Save => self.overview_workspaces(true),
            Spot::Workspaces => self.overview_workspaces(false),
            Spot::Card(_) | Spot::Tab(..) if press.is_some() => {
                let (c, t) = match spot {
                    Spot::Tab(c, t) => (c, t),
                    Spot::Card(c) => (c, View::of(o).pane(o, c, at).unwrap_or_else(|| o.front(c))),
                    _ => return,
                };
                o.focus = Focus::Card(c, t);
                self.overview_accept();
            }
            Spot::Hit(i) => {
                o.focus = Focus::Hit(i);
                self.overview_accept();
            }
            _ => {}
        }
    }

    /// Something is in hand: shows it beside the pointer, with what a release would do.
    fn overview_carry(&mut self, p: Press, spot: Spot, entered: bool) {
        let Some(o) = self.overview.as_mut() else { return };
        let grouped = |w: Win| self.groups.iter().any(|g| g.tabs.position(w).is_some());
        let shown = o.space();
        if let Load::Window(w) = p.load
            && self.selected.len() > 1
            && self.selected.contains(w)
        {
            return self.overview_carry_many(w, spot, entered);
        }
        let lone = matches!(p.load, Load::Window(w) if !grouped(w));
        let drop = match (spot, p.load) {
            (Spot::Space(i), _) => (o.spaces[i].id != p.on).then_some(Onto::Space(o.spaces[i].id)),
            (Spot::New, _) => Some(Onto::NewSpace),
            (Spot::Tab(c, t), Load::Window(w)) if shown.cards[c].tabs.iter().any(|t| t.win == w) => {
                (shown.cards[c].tabs[t].win != w).then_some(Onto::Slot(c, t))
            }
            // The rest of its own card means "leave it there".
            (Spot::Card(c) | Spot::Tab(c, _), Load::Window(w)) if !shown.cards[c].tabs.iter().any(|t| t.win == w) => {
                Some(Onto::Card(c))
            }
            // From another Space, a group first comes to this one: a second drop joins the two.
            (Spot::Card(c) | Spot::Tab(c, _), Load::Group(gid)) if shown.id == p.on => {
                (shown.cards[c].gid != Some(gid)).then_some(Onto::Card(c))
            }
            (Spot::Room, Load::Window(_)) if !lone => Some(Onto::Space(shown.id)),
            (Spot::Room | Spot::Card(_) | Spot::Tab(..), _) if shown.id != p.on => Some(Onto::Space(shown.id)),
            _ => None,
        };
        let name = |id: u128| o.spaces.iter().find(|s| s.id == id).map_or("", |s| &s.name);
        let note = match drop {
            Some(Onto::Space(id)) if id == p.on => tr!("mission-control.drop.take-out").to_owned(),
            Some(Onto::Space(id)) => ui_tr!("mission-control.drop.move-to", space = name(id)),
            Some(Onto::NewSpace) => tr!("mission-control.drop.move-to-new").to_owned(),
            Some(Onto::Slot(..)) => String::new(),
            Some(Onto::Card(c)) if matches!(p.load, Load::Group(_)) => {
                ui_tr!("mission-control.drop.join", window = shown.cards[c].name)
            }
            Some(Onto::Card(c)) if shown.cards[c].gid.is_some() => {
                ui_tr!("mission-control.drop.into", group = shown.cards[c].name)
            }
            Some(Onto::Card(c)) => ui_tr!("mission-control.drop.new-group", window = shown.cards[c].name),
            None => String::from(tr!("mission-control.drop.nowhere")),
        };
        if entered && matches!(spot, Spot::Space(i) if i != o.at) {
            self.arm_shared(Shared::Spring, SPRING_MS);
        }
        let Some(o) = self.overview.as_mut() else { return };
        let changed = std::mem::replace(&mut o.drop, drop) != drop || entered;
        let win = match p.load {
            Load::Window(w) => Some(w),
            Load::Group(gid) => self.index(gid).map(|g| self.groups[g].tabs.active()),
        };
        if matches!(drop, Some(Onto::Slot(..))) {
            // As in the bar of a group: its image would hide the mark that shows where the tab goes.
            self.card = None;
        } else if let Some(w) = win {
            self.carry(w, note, win::cursor(), Picture::Live);
        }
        if changed {
            self.redraw_overview();
        }
    }

    /// Same with several windows in hand.
    fn overview_carry_many(&mut self, w: Win, spot: Spot, entered: bool) {
        let held = self.chosen(w);
        let Some(o) = self.overview.as_ref() else { return };
        let (shown, n) = (o.space(), held.len());
        // Windows of another Space first come to this one: a second drop puts them in a group.
        let here = held.iter().all(|&w| o.space_of(w) == Some(shown.id));
        let one_group = self.group_of(held[0]).is_some_and(|g| held.iter().all(|&w| self.group_of(w) == Some(g)));
        let holds_all = |c: usize| held.iter().all(|&w| shown.cards[c].tabs.iter().any(|t| t.win == w));
        let drop = match spot {
            Spot::Space(i) if held.iter().any(|&w| o.space_of(w) != Some(o.spaces[i].id)) => {
                Some(Onto::Space(o.spaces[i].id))
            }
            Spot::New if one_group => Some(Onto::NewSpace),
            Spot::Card(c) | Spot::Tab(c, _) if here && !holds_all(c) => Some(Onto::Card(c)),
            Spot::Room | Spot::Card(_) | Spot::Tab(..) if !here => Some(Onto::Space(shown.id)),
            Spot::Room if held.iter().any(|&w| self.group_of(w).is_some()) => Some(Onto::Space(shown.id)),
            _ => None,
        };
        let name = |id: u128| o.spaces.iter().find(|s| s.id == id).map_or("", |s| &s.name);
        let note = match drop {
            Some(Onto::Space(id)) if here && id == shown.id => ui_trn!("mission-control.drop.many.take-out", n),
            Some(Onto::Space(id)) => ui_trn!("mission-control.drop.many.move-to", n, space = name(id)),
            Some(Onto::NewSpace) => ui_trn!("mission-control.drop.many.move-to-new", n),
            Some(Onto::Card(c)) if shown.cards[c].gid.is_some() => {
                ui_trn!("mission-control.drop.many.into", n, group = shown.cards[c].name)
            }
            Some(Onto::Card(c)) => ui_trn!("mission-control.drop.many.new-group", n, window = shown.cards[c].name),
            _ => ui_trn!("mission-control.drop.many.nowhere", n),
        };
        if entered && matches!(spot, Spot::Space(i) if i != o.at) {
            self.arm_shared(Shared::Spring, SPRING_MS);
        }
        let Some(o) = self.overview.as_mut() else { return };
        let changed = std::mem::replace(&mut o.drop, drop) != drop || entered;
        self.carry(w, note, win::cursor(), Picture::Live);
        if changed {
            self.redraw_overview();
        }
    }

    fn overview_drop_many(&mut self, w: Win, d: Onto) {
        self.ask_desktops_again();
        let held = self.chosen(w);
        self.selected.clear();
        if self.drop_on_screen(&held, d) {
            return self.arm_shared(Shared::Overview, REFRESH_MS);
        }
        let Some(o) = self.overview.as_mut() else { return };
        o.places.retain(|w, _| !held.contains(w));
        o.asked.retain(|w| !held.contains(w));
        let shown = o.space().id;
        let on: Vec<(Win, u128)> = held.iter().map(|&w| (w, o.space_of(w).unwrap_or(shown))).collect();
        let on: Vec<(Win, u128)> = on.into_iter().map(|(w, id)| (w, self.desktop_of(id))).collect();
        let Some(o) = self.overview.as_ref() else { return };
        match d {
            Onto::NewSpace => self.send_tabs(&held, Destination::New(String::new())),
            Onto::Space(to) if on.iter().all(|x| x.1 == to) => self.detach_all(&held),
            Onto::Space(to) => {
                let mut left = on;
                // The tabs of one group travel together, and stay together.
                while let Some(&(w, from)) = left.first() {
                    let gid = self.group_of(w).map(|g| self.groups[g].id);
                    let same = |x: &(Win, u128)| x.0 == w || gid.is_some() && self.group_of(x.0) == self.group_of(w);
                    let (now, later): (Vec<(Win, u128)>, _) = left.iter().copied().partition(same);
                    let now: Vec<Win> = now.into_iter().map(|x| x.0).collect();
                    left = later;
                    if from == to {
                        continue;
                    }
                    match gid {
                        Some(_) => self.send_tabs(&now, Destination::Known(to)),
                        None => self.bring(w, from, Destination::Known(to), Goal::Alone),
                    }
                }
            }
            Onto::Card(c) => {
                let card = &o.space().cards[c];
                match (card.gid, card.tabs[0].win) {
                    (Some(gid), _) => self.add_all(&held, gid),
                    (None, host) => self.pair(host, &held, w),
                }
            }
            Onto::Slot(..) => {}
        }
        self.arm_shared(Shared::Overview, REFRESH_MS);
    }

    /// The menu of the tab under the pointer: the same as in the bars.
    fn overview_menu(&mut self, at: (i32, i32)) -> Option<Menu> {
        let o = self.overview.as_mut().filter(|o| !o.searching() && o.press.is_none())?;
        let v = View::of(o);
        let (c, t) = match v.spot(o, at) {
            Spot::Tab(c, t) => (c, t),
            Spot::Card(c) => (c, v.pane(o, c, at).unwrap_or(o.space().cards[c].active)),
            _ => return None,
        };
        o.focus = Focus::Card(c, t);
        let (gid, w) = (o.space().cards[c].gid?, o.space().cards[c].tabs[t].win);
        if !self.selected.contains(w) {
            self.selected.clear();
        }
        self.redraw_overview();
        Some(Menu::Mission(gid, w))
    }

    /// The menu is closed: the keyboard comes back, unless the choice led elsewhere.
    pub(super) fn menu_closed_over_overview(&mut self) {
        if self.rename.is_none()
            && let Some(o) = &self.overview
        {
            if win::foreground() == self.control || win::foreground() == o.win {
                o.win.activate();
                self.refresh_overview();
                self.redraw_overview();
                // Windows that close or move take a moment.
                self.arm_shared(Shared::Overview, REFRESH_MS);
            } else {
                self.leave_overview();
            }
        }
    }

    /// The pointer rested on a Space with something in hand: shows its cards, to drop into one of them.
    pub(super) fn overview_spring(&mut self) {
        let Some(o) = self.overview.as_mut() else { return };
        if let (Some(p), Spot::Space(i)) = (o.press.filter(|p| p.moving), o.hover) {
            o.select(i);
            self.redraw_overview();
            self.overview_carry(p, Spot::Space(i), false);
        }
    }

    /// Lets go of what the mouse holds, without doing anything.
    fn end_carry(&mut self) {
        if let Some(o) = self.overview.as_mut() {
            let held = o.press.take().is_some();
            o.drop = None;
            o.down = None;
            if held {
                self.card = None;
                // SAFETY: call without argument, without effect if the mouse was already given back.
                unsafe { ReleaseCapture() };
            }
        }
    }

    fn overview_drop(&mut self, p: Press, d: Onto) {
        self.ask_desktops_again();
        if let Load::Window(w) = p.load
            && self.chosen(w).len() > 1
        {
            return self.overview_drop_many(w, d);
        }
        let held = match p.load {
            Load::Group(gid) => self.index(gid).map_or_else(Vec::new, |g| self.groups[g].tabs.items().to_vec()),
            Load::Window(w) => vec![w],
        };
        if self.drop_on_screen(&held, d) {
            return self.arm_shared(Shared::Overview, REFRESH_MS);
        }
        let Some(o) = self.overview.as_ref() else { return };
        let (shown, to) = (self.desktop_of(o.space().id), |id| Destination::Known(id));
        let p = Press { on: self.desktop_of(p.on), ..p };
        match (p.load, d) {
            (Load::Group(gid), Onto::Space(id)) => self.overview_send(gid, to(id)),
            (Load::Group(gid), Onto::NewSpace) => self.overview_send(gid, Destination::New(String::new())),
            (Load::Group(gid), Onto::Card(c)) => {
                let card = &o.space().cards[c];
                match card.gid {
                    Some(into) => self.merge(gid, into, usize::MAX),
                    // A window alone: the group takes it, and stays where it is.
                    None => self.bring(card.tabs[0].win, p.on, to(p.on), Goal::Group(gid)),
                }
            }
            (Load::Window(w), Onto::Slot(_, t)) => return self.overview_reorder(w, t),
            (Load::Group(_), Onto::Slot(..)) => {}
            (Load::Window(w), Onto::Space(id)) => self.bring(w, p.on, to(id), Goal::Alone),
            (Load::Window(w), Onto::NewSpace) => {
                self.bring(w, p.on, Destination::New(String::new()), Goal::Alone);
            }
            (Load::Window(w), Onto::Card(c)) => {
                let card = &o.space().cards[c];
                let goal = card.gid.map_or(Goal::With(card.tabs[0].win), Goal::Group);
                self.bring(w, p.on, to(shown), goal);
            }
        }
        // The places of the windows outside any group are no longer sure.
        if let (Some(o), Load::Window(w)) = (self.overview.as_mut(), p.load) {
            o.places.remove(&w);
            o.asked.remove(&w);
        }
        self.arm_shared(Shared::Overview, REFRESH_MS);
    }

    /// Gives a tab another place in its group.
    fn overview_reorder(&mut self, w: Win, to: usize) {
        if let Some(g) = self.group_of(w)
            && self.groups[g].tabs.reorder(w, to)
        {
            self.render(g);
            self.save_session();
            self.refresh_overview();
        }
    }

    /// The selected Space of a screen changes places with its neighbour.
    fn overview_shift(&mut self, id: u128, right: bool) {
        match local::screen_space(id) {
            Some(id) if self.shift_local(id, right) => self.refresh_overview(),
            Some(_) => {}
            None => self.overview_says(tr!("mission-control.order-is-windows").into()),
        }
    }

    /// Leaves for the workspaces: to save the selected Space, or to see them all.
    fn overview_workspaces(&mut self, save: bool) {
        let Some(id) = self.overview.as_ref().map(|o| o.space().id) else { return };
        let page = if save { self.save_of(self.desktop_of(id)) } else { Page::List };
        self.close_overview();
        self.open_manager(page);
    }

    fn overview_send(&mut self, gid: u32, to: Destination) {
        if let Some(g) = self.index(gid) {
            self.send_to_space(g, to);
        }
    }
}

/// Name of an executable, as a name: "firefox" is written "Firefox".
pub(super) fn shown_name(stem: &str) -> String {
    let mut c = stem.chars();
    c.next().map_or_else(String::new, |first| first.to_uppercase().chain(c).collect())
}
