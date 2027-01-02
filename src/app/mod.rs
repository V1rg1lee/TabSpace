//! Controller: links the events of Windows to the groups of tabs.
//!
//! Principle: every application keeps its own, independent window. The windows of a group are stacked at the
//! same place and the bar sits just behind the active one. None is hidden, reparented or modified from the
//! inside. During a drag, the inactive ones wait off-screen.

#[macro_use]
mod bidi;
mod automatic;
mod bar;
mod card;
mod choosing;
mod commands;
mod dock;
mod drag;
mod errand;
mod exchange;
mod full;
mod groups;
pub mod guard;
mod hiding;
mod hint;
mod hovering;
mod input_pages;
mod integration;
mod key_pages;
mod language_page;
mod launching;
mod line;
mod local;
pub mod locales;
mod manager;
mod menu;
mod menu_surface;
mod navigator;
mod overview;
mod overview_view;
mod own_size;
mod pages;
mod palette;
mod panes;
mod persist;
mod picker;
mod picture;
mod placement;
mod pointing;
mod preferences;
mod profiles;
mod registry;
mod rename;
mod resources;
mod restoring;
mod rule_pages;
mod run;
mod screen_pages;
mod scribe;
mod slide;
mod snap;
mod space;
mod stacks;
mod steer;
mod switcher;
mod themes;
mod tips;
mod tour;
mod watch;
mod widgets;
mod zones;

use crate::model::alt_tab::Tell;
use crate::model::bar::{BarLayout, BarSize, Caption, Edge, Hiding, Side, Stance};
use crate::model::bar_theme::{BarTheme, PRESETS};
use crate::model::command::{Arg, Call, Id};
use crate::model::geom::{Rect, bring_into, parking_spot, scale, under_pointer};
use crate::model::history::History;
use crate::model::input::Kind;
use crate::model::look::{self, Look, Marks, Tint, named};
use crate::model::selection::Selection;
use crate::model::session::{self, Awaited, SavedGroup, Slot};
use crate::model::settings::{Regroup, Settings, THEMES, ThemeChoice, Tip, Use};
use crate::model::shortcut::Shortcut;
use crate::model::split::Split;
use crate::model::tabs::{Goes, Step, Tabs};
use crate::platform::alt_tab::{self, AltTab};
use crate::platform::ask;
use crate::platform::dropping;
use crate::platform::files;
use crate::platform::gfx::{self, Align, Canvas, Face};
use crate::platform::icon;
use crate::platform::theme::Theme;
use crate::platform::window::{self as win, Identity, Monitor, Win, ZOrder, wide};
use crate::recovery;
use crate::recovery::diary::Diary;
use crate::recovery::isolation;
use crate::recovery::journal::{Journal, instance_name, journal_path, state_dir};
use crate::spaces::{Helper, Layout};
use automatic::Automatic;
use card::{Card, Picture};
use dock::{Docked, Goal, Home, Landed, Landing};
use drag::Guest;
use groups::Why;
use manager::Manager;
use menu::{Choice, Menu};
use navigator::Navigator;
use overview::Overview;
use palette::Palette;
use panes::{Carry, Divider, Grip};
use picker::Picker;
use picture::Sign;
use profiles::Draft;
use registry::{Asked, Member, Registry};
use rename::Rename;
use restoring::{Before, Restoring};
use run::Source;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, mem, ptr};
use steer::Steer;
use switcher::Switcher;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{COLOR_HIGHLIGHT, HBRUSH, ValidateRect};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::SetProcessShutdownParameters;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, ReleaseCapture, SetCapture, TME_LEAVE,
    TRACKMOUSEEVENT, TrackMouseEvent, UnregisterHotKey, VK_DOWN,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CREATESTRUCTW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_REORDER, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART,
    GA_ROOTOWNER, GetAncestor, GetDesktopWindow, GetMessageW, IDC_ARROW, KillTimer, LoadCursorW, MA_ACTIVATE,
    MA_NOACTIVATE, MSG, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SW_HIDE,
    SW_SHOWNOACTIVATE, SetTimer, ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD, TrackPopupMenu, TranslateMessage,
    WA_INACTIVE, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_ACTIVATE, WM_APP, WM_CAPTURECHANGED, WM_CHAR,
    WM_CLOSE, WM_COPYDATA, WM_DISPLAYCHANGE, WM_DWMCOLORIZATIONCOLORCHANGED, WM_ENDSESSION, WM_ERASEBKGND, WM_HOTKEY,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_PAINT, WM_QUERYENDSESSION, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_SYSCHAR,
    WM_SYSCOLORCHANGE, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

/// Part of the bar slipped under the window, to fill its rounded corners.
const TUCK: i32 = 10;
/// Wait after the last movement before realigning, in milliseconds.
const SETTLE_MS: u32 = 120;
/// Between two looks at a window that comes back from outside the screens, in milliseconds.
const RETURN_MS: u32 = 15;
/// Minimum interval between two resizes of the windows underneath.
const FOLLOW_MS: u32 = 40;
/// Time during which a foreground event may still be about the previous tab.
const STALE: Duration = Duration::from_millis(400);
/// Wait after a display change: Windows is still moving windows.
const DISPLAY_MS: u32 = 700;
/// Time left to Windows to announce the window in front, before looking.
const FRONT_MS: u32 = 15;
/// Time between two looks at an application that does not respond.
const FROZEN_MS: u32 = 250;
/// Longest wait for a dragged window to reach its last place, if its application responds.
const LANDING: Duration = Duration::from_millis(1000);
/// After a drag between screens of different densities, how long a size that the application gives itself is refused.
const RETURNED: Duration = Duration::from_millis(2000);
const TRAY: u32 = WM_APP + 1;
const DRAIN: u32 = WM_APP + 2;
/// Alt+Tab said something: see [`alt_tab::next_told`].
const ALT_TAB: u32 = WM_APP + 5;
/// Identifier of the first shortcut of the settings. Those before are taken for a moment, such as Escape.
const FIRST_KEY: usize = 16;
/// Class of the window that receives the orders of the command line.
pub fn control_class() -> String {
    instance_name("TabSpaceControl")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Timer {
    Settle = 0,
    Verify = 1,
    Follow = 2,
    Display = 3,
}

/// Number of the first group. The timers of the groups come after those of [`Shared`].
const FIRST_GROUP: u32 = 8;

/// Timers that belong to no group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shared {
    /// Place of a window just detached.
    Loose = 0,
    /// The pointer rests on a tab.
    Preview = 1,
    /// The active tabs are worth writing down.
    Active = 2,
    /// Something moved between the desktops.
    Space = 3,
    /// The order of the windows changed: Windows may have forgotten to say which one is in front.
    Front = 4,
    /// Something changed while Mission Control is open.
    Overview = 5,
    /// Next step of its transitions.
    Frame = 6,
    /// Something in hand rests on a Space.
    Spring = 7,
    /// Next step of a restoration.
    Restore = 8,
    /// New windows to look at.
    Rules = 9,
    /// The pointer rests on a hidden bar.
    Reveal = 10,
    /// The pointer left a bar that hides.
    Fold = 11,
    /// The user goes back through the tabs, with the keys still held.
    Walk = 12,
    /// Several windows were asked to close: one of them may ask a question.
    Asking = 13,
    /// An application was started, and its window is awaited.
    Launch = 14,
    /// Something carried by another program rests on a tab.
    Rest = 15,
    /// The words at the bottom of the screen were there long enough.
    Hint = 16,
    /// Next look at the place of the pointer.
    Pointer = 17,
    /// Same, during a gesture.
    Gesture = 18,
    /// Next look at the keys held for the switcher, and at what it shows.
    Switch = 19,
    /// A tab in hand rests near a side of its group.
    Zone = 20,
    /// The windows of a Space of a screen were asked to come or to leave.
    Local = 21,
    /// The screens changed: Windows is moving windows.
    Screens = 22,
    /// A window that may have a Space of its own for its full screen moved.
    Full = 23,
    Slide = 24,
    Snap = 25,
    Exchange = 26,
    /// A tip was on screen long enough.
    Tip = 27,
    /// A window comes back from outside the screens before it is asked to close.
    Closing = 28,
    /// The figures of the page "Resources" are old.
    Resources = 29,
}

#[derive(Debug)]
enum Event {
    /// Event, window, and the tick count when Windows raised it.
    Win(u32, Win, u32),
    /// The order of the windows on the desktop changed.
    Reordered,
    /// Mouse message of a bar: place in the bar, then on screen, at the time of the message, and the keys held.
    NativePress(Win, (i32, i32)),
    Bar(u32, Win, (i32, i32), (i32, i32), u32),
    Captured(u32, (i32, i32)),
    /// Mouse message of a separator between two visible tabs, and the place of the pointer on screen.
    Divider(u32, Win, (i32, i32)),
    /// The windows moved together reached their last places.
    Together,
    Timer(usize),
    /// Its number, and the keys that Windows saw.
    Hotkey(usize, u32),
    Command(String),
    /// Question of `tabspace-cli`, and the window that waits for the answer.
    Asked(String, Win),
    /// Another program carries something over the bars.
    Carried(dropping::Carried),
    /// The wheel turned on an edge of the screen.
    Rolled(i32),
    /// Wakes the queue up without asking for anything else.
    Nothing,
    /// The dragged window has moved.
    Moved,
    /// Its application is done with the request of this number.
    Answered(Win, usize),
    Tray(u32),
    TaskbarCreated,
    Theme,
    Picker(u32, usize, i32, i32),
    Navigator(u32, usize, i32, i32),
    /// Same, for the palette.
    Palette(u32, usize, i32, i32),
    /// Same, for the switcher.
    Switcher(u32, usize, i32, i32),
    /// A key read by the hook of Alt+Tab.
    AltTab(Tell),
    Manager(u32, usize, i32, i32),
    /// A window that belongs to no group appeared or went away while Mission Control is open.
    Around(u32, Win),
    /// Something moved in a process whose full screen has a Space of its own.
    Full(Win),
    /// Message of Mission Control, and the place of the mouse in it.
    Overview(u32, usize, (i32, i32)),
    /// Windows wants the card drawn again.
    PaintCard,
    /// End of the edition of a name, kept or not.
    Rename(bool),
    NameChanged(Win),
    /// Mouse wheel over a bar: up or down.
    Wheel(Win, i32),
    Chosen(Menu, Option<Choice>),
    Display,
    Guard(guard::News),
    /// The desktops changed.
    Desktops,
    Space(space::Reply),
    /// End of the Windows session announced (true) or cancelled (false).
    Ending(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hit {
    Caption(Caption),
    Tab(usize),
    Close(usize),
    /// Head of a stack, by its place among the stacks.
    Stack(usize),
    /// Name of the group.
    Name,
    /// List of all the tabs.
    More,
    Plus,
    /// Main actions of the group.
    Menu,
    Empty,
}

#[derive(Debug, Clone, Copy)]
enum Drag {
    /// Button pressed on a tab, which takes along the ones chosen with it. `moving` once the pointer really moved, `out`
    /// once it is away from the bar. `again`: second press in a row, released without moving to name the tab. `stack`: pressed
    /// on the head of this one, which comes with all its tabs, `win` being one of them.
    Tab { gid: u32, win: Win, stack: Option<u32>, x: i32, y: i32, moving: bool, out: bool, again: bool },
    /// Empty part of the bar: the whole group follows the pointer.
    /// It was at `from` when the pointer was at (x, y).
    Group { gid: u32, x: i32, y: i32, from: Rect, home: Home },
    /// Separator number `index` between two visible tabs, pressed at (x, y).
    Separator { gid: u32, index: usize, x: i32, y: i32 },
}

/// Window just detached, on its way to its place.
#[derive(Debug, Clone, Copy)]
struct Loose {
    win: Win,
    to: Rect,
    tries: u8,
}

#[derive(Debug, Clone, Copy)]
struct Maximized {
    /// Window really maximized in the sense of Windows, if there is one.
    owner: Option<Win>,
    before: Rect,
}

/// Shortcut of the settings, and what Windows made of it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Bound {
    keys: Shortcut,
    what: Use,
    /// Windows gives it to TabSpace. Otherwise another program has it, or another command of TabSpace.
    ours: bool,
}

#[derive(Debug)]
struct Group {
    id: u32,
    /// The same from one run to the next, unlike `id`: a shortcut remembers it.
    key: u64,
    /// Given by the user, empty if none.
    name: String,
    look: Look,
    /// How its bar stands: its look, completed by the settings.
    stance: Stance,
    group_close: bool,
    /// A bar that hides is entirely shown, over the windows if there is no room beside them.
    out: bool,
    /// Its Space is not on its screen: the windows wait outside the screens, and `frame` is where they come back.
    away: bool,
    /// Coming back: the places read are old ones, and every window is asked to take its own.
    returning: bool,
    /// Virtual desktop of its windows, 0 if unknown, or if they are shown on all desktops.
    space: u128,
    travel: Option<space::Travel>,
    tabs: Tabs<Win>,
    /// Tabs visible together. `None` for an ordinary group, which shows its active tab alone.
    split: Option<Split<Win>>,
    dividers: Vec<Divider>,
    /// Where everything was when the user took a visible tab by its own title bar or border.
    grip: Option<Grip>,
    /// Number of tabs scrolled away, when the bar is too short for all.
    first: usize,
    bar: Win,
    canvas: Option<Canvas>,
    drawn: Option<bar::Drawn>,
    /// Temporary space for the group editor, never persisted.
    editing_width: Option<i32>,
    /// Same for the editor of the name of a stack: its number, and the width of its head.
    editing_stack: Option<(u32, i32)>,
    /// Visible part shared by the windows of the group.
    frame: Rect,
    /// Tab whose size the group has, if each one keeps its own.
    fitted: Option<own_size::Fitted>,
    /// Frame it took when Windows snapped it.
    snapped: Option<Rect>,
    /// Last frame decided at the end of a movement.
    settled: Rect,
    maximized: Option<Maximized>,
    /// Window just asked to leave the maximized state: its old state, still visible for a moment, must
    /// not be taken for a click of the user.
    unzooming: Option<Win>,
    /// Realignment in progress: the frame is the authority and the positions read are temporary.
    settling: bool,
    /// The screens changed, and Windows is still moving windows: the group waits, then goes where its active window is.
    adapting: bool,
    activation: Option<placement::Activation>,
    zoom_focus: Option<placement::ZoomFocus>,
    minimized: bool,
    fullscreen: bool,
    interactive: bool,
    following: bool,
    /// Window being dragged, or frozen, while all the others wait off-screen.
    parked: Option<Win>,
    /// Bar released: the active window still has to reach its last place.
    landing: Option<Landing>,
    /// Where the last drag put it, if screens differ in density.
    landed: Option<Landed>,
    docked: Option<Docked>,
    /// Size to give the active window once it is no longer maximized: its borders are not the same before.
    regains: Option<(i32, i32)>,
    /// When the active application was seen to stop responding.
    froze: Option<Instant>,
    watch: Option<watch::Watch>,
    bar_shown: bool,
    tries: u8,
    hover: Option<Hit>,
    /// Text given to screen readers.
    spoken: String,
    /// Where something would be inserted if it were dropped now, and the stack it would join, by its place.
    mark: Option<(usize, Option<usize>)>,
}

/// Counters shown to the bench.
#[derive(Debug, Default)]
struct Stats {
    events: u64,
    renders: u64,
    switches: Vec<f64>,
    moves: Moves,
}

/// What a dragged window costs TabSpace, one entry per position change received.
#[derive(Debug, Default)]
struct Moves {
    /// Milliseconds between Windows raising the event and TabSpace starting on it (10 to 16 ms steps).
    delivery: Vec<f64>,
    /// Milliseconds spent on it.
    handling: Vec<f64>,
    /// Requests to reposition a window of another program.
    requests: u64,
}

impl Moves {
    fn record(&mut self, raised: u32, start: Instant) {
        if self.handling.len() < 20_000 {
            // SAFETY: call without arguments.
            let late = unsafe { GetTickCount() }.wrapping_sub(raised);
            let spent = start.elapsed().as_secs_f64() * 1000.0;
            self.delivery.push((f64::from(late as i32) - spent).max(0.0));
            self.handling.push(spent);
        }
    }
    fn summary(&self) -> String {
        let of = |v: &[f64]| {
            let mut v = v.to_vec();
            v.sort_by(f64::total_cmp);
            let at = |q: f64| v.get(((v.len().max(1) - 1) as f64 * q) as usize).copied().unwrap_or_default();
            format!("{:.2}/{:.2}/{:.2}", at(0.5), at(0.95), at(1.0))
        };
        let (n, a, b) = (self.handling.len(), of(&self.delivery), of(&self.handling));
        format!("moves n={n} delivery={a} handling={b} requests={}", self.requests)
    }
}

/// Files to write once several windows have left: see [`App::at_once`].
#[derive(Debug, Default)]
struct Late {
    /// How many of these works are under way, one inside the other.
    depth: u32,
    journal: Cell<bool>,
    session: bool,
}

#[derive(Debug)]
struct App {
    control: Win,
    groups: Vec<Group>,
    next_id: u32,
    reg: Registry,
    journal: Journal,
    late: Late,
    /// Windows that refused to share the button of their group in the taskbar. Not asked again.
    undressable: Vec<Identity>,
    /// Languages shown by the page that chooses one.
    languages: Vec<language_page::Offered>,
    diary: Diary,
    settings: Settings,
    /// Remembered groups that still miss some windows.
    waiting: Vec<Awaited>,
    /// Last state of the groups written to disk.
    written: Vec<SavedGroup>,
    /// Windows is ending the session, or we are quitting: remembered groups no longer change.
    ending: bool,
    /// Virtual desktops, `None` if Windows tells nothing about them.
    layout: Option<Layout>,
    /// False after a failure of the helper: the commands that need it are then greyed out.
    spaces_ok: bool,
    /// Spaces of each screen, if the user wants them.
    local: Option<local::Local>,
    drag: Option<Drag>,
    /// Tabs and stacks of the group when the button was pressed on one of them.
    order: Option<Tabs<Win>>,
    slide: Option<slide::Slide>,
    exchange: Option<exchange::Exchange>,
    /// Tabs chosen together: in one group at most, or anywhere in Mission Control.
    selected: Selection<Win>,
    /// Escape is borrowed from the application in front.
    escape: bool,
    /// Windows runs a menu of TabSpace.
    menu_open: bool,
    /// Group whose bar was brought out by the keyboard: it stays until the user is done with it.
    held: Option<u32>,
    /// Group whose hidden bar has the pointer on it.
    reveal: Option<u32>,
    /// Applications started from the "+" button.
    launches: launching::Launches,
    /// Where something carried by another program is.
    aim: Option<hovering::Aim>,
    /// Windows that the user is asked about before closing them, then those that were asked to close.
    to_close: Vec<Win>,
    /// Names and colors of the windows that left their group, the last one at the end.
    kept: VecDeque<(win::Identity, Marks)>,
    /// Window moved by `drag`, at the pace of its application.
    steer: Option<Steer>,
    /// Windows of a split group moved together.
    carry: Option<Carry>,
    /// Layout of the group when a separator was pressed.
    slid: Option<Split<Win>>,
    /// Layout of the group when the button was pressed on one of its tabs.
    parted: Option<Split<Win>>,
    /// Side of its own group where the tab in hand is.
    zone: Option<panes::Zone>,
    picker: Option<Picker>,
    navigator: Option<Navigator>,
    palette: Option<Palette>,
    switcher: Option<Switcher>,
    /// Hook of the keyboard, only if the user gave Alt+Tab to TabSpace.
    alt_tab: Option<AltTab>,
    /// What was used, the last one first. In memory only.
    history: History<Identity>,
    /// Commands that the palette shows first.
    recent: crate::model::recent::Recent,
    overview: Option<Overview>,
    /// Window outside any group being moved by the user.
    guest: Option<Guest>,
    /// Card of the dragged tab, or preview of the tab under the pointer.
    card: Option<Card>,
    /// Edge of the screen where the dragged group would go.
    dock: Option<dock::Preview>,
    loose: Option<Loose>,
    rename: Option<Rename>,
    /// Last group dissolved, or all those dissolved together, in case it was a mistake.
    dissolved: Vec<SavedGroup>,
    /// Shortcuts as they are now, from [`FIRST_KEY`].
    bound: Vec<Bound>,
    /// What the user was last told about them.
    told: Vec<String>,
    /// Window to show once Windows is on its desktop.
    bound_for: Option<(u128, win::Identity)>,
    hint: Option<hint::Hint>,
    /// What TabSpace costs, while its page is shown.
    meter: crate::platform::usage::Meter,
    tip: Option<tips::Bubble>,
    tour: Option<tour::Tour>,
    /// Corners, edges and gestures.
    pointing: pointing::Pointing,
    /// Workspace manager, while it is open.
    manager: Option<Manager>,
    /// What the name typed over the manager is for.
    naming: Option<pages::Field>,
    /// Automatic rules.
    auto: Automatic,
    /// Workspace being restored, or the last one, with its results.
    restoring: Option<Restoring>,
    /// What the last restoration changed.
    undo: Vec<Before>,
    /// Restoration shown before anything is done.
    draft: Option<Draft>,
    /// Bar whose name was last pressed, and when: two presses in a row rename the group.
    named: Option<(Win, Instant)>,
    empty_press: Option<(Win, Instant, (i32, i32))>,
    pending: Option<(Win, Instant)>,
    /// Last window known to be in front.
    front: Win,
    /// Tab whose close button was just clicked.
    closing: Option<Win>,
    /// Tab on whose close button the mouse is pressed.
    pressed: Option<Win>,
    caption_press: Option<(u32, Caption)>,
    snap: Option<snap::Flyout>,
    native_snap: Option<snap::Native>,
    trace: Option<PathBuf>,
    born: Instant,
    theme: Theme,
    stats: Stats,
}

thread_local! {
    static QUEUE: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Queues an event and empties the queue, unless the controller is already working higher in the stack.
fn dispatch(ev: Event) {
    QUEUE.with(|q| q.borrow_mut().push_back(ev));
    loop {
        let menu = APP.with(|cell| {
            let Ok(mut app) = cell.try_borrow_mut() else { return None };
            let app = app.as_mut()?;
            while let Some(ev) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
                // A menu stays alone.
                let menu = app.handle(ev).filter(|_| !app.menu_open);
                app.menu_open |= menu.is_some();
                app.borrow_escape();
                app.mind_tour();
                if let Some(menu) = menu {
                    return Some((
                        menu,
                        app.menu_items(menu),
                        app.menu_place(menu),
                        app.control,
                        app.theme,
                        app.settings.animations,
                    ));
                }
            }
            None
        });
        let Some((menu, items, at, control, theme, animations)) = menu else { return };
        let choice = if let Menu::Swatch(owner, initial) = menu {
            menu::pick_color(owner, initial).map(|t| Choice::Tint(menu::TintTarget::Application, Some(t)))
        } else {
            menu::open(&items, at, control, theme, menu, animations)
        };
        QUEUE.with(|q| q.borrow_mut().push_back(Event::Chosen(menu, choice)));
    }
}

extern "system" fn on_win_event(_: HWINEVENTHOOK, ev: u32, h: HWND, object: i32, child: i32, _: u32, at: u32) {
    if ev == EVENT_OBJECT_REORDER {
        // SAFETY: call without arguments.
        if h == unsafe { GetDesktopWindow() } {
            dispatch(Event::Reordered);
        }
    } else if object == 0 && child == 0 && !h.is_null() {
        dispatch(Event::Win(ev, Win::from_hwnd(h), at));
    }
}

const fn low(l: LPARAM) -> (i32, i32) {
    ((l & 0xffff) as i16 as i32, (l >> 16 & 0xffff) as i16 as i32)
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn bar_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => {
            let refuse = Win::from_hwnd(h).refuses_activation();
            return if refuse { MA_NOACTIVATE } else { MA_ACTIVATE } as LRESULT;
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_RBUTTONUP | WM_MOUSELEAVE => {
            let (x, y) = low(l);
            dispatch(Event::Bar(m, Win::from_hwnd(h), (x, y), win::message_cursor(), w as u32 & 0xffff));
            return 0;
        }
        WM_MOUSEWHEEL => {
            dispatch(Event::Wheel(Win::from_hwnd(h), (w >> 16) as i16 as i32));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn card_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            // Said to be done at once: if the controller is busy, the drawing waits in its queue.
            // SAFETY: call without rectangle on a window of this thread.
            unsafe { ValidateRect(h, ptr::null()) };
            dispatch(Event::PaintCard);
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn dock_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn navigator_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_KEYDOWN | WM_MOUSEWHEEL | WM_ACTIVATE => {
            let (x, y) = low(l);
            dispatch(Event::Navigator(m, w, x, y));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn palette_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL | WM_ACTIVATE => {
            let (x, y) = low(l);
            dispatch(Event::Palette(m, w, x, y));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn switcher_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            // SAFETY: window of this thread. The picture is copied whole.
            unsafe { ValidateRect(h, ptr::null()) };
            dispatch(Event::Switcher(m, w, 0, 0));
            return 0;
        }
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_KEYDOWN | WM_MOUSEWHEEL | WM_ACTIVATE => {
            let (x, y) = low(l);
            dispatch(Event::Switcher(m, w, x, y));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn manager_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // While new keys are awaited, those with Alt are for the page, not for the menu of the window.
    let alt = key_pages::listening() && matches!(m, WM_SYSKEYDOWN | WM_SYSKEYUP | WM_SYSCHAR);
    let left = m == WM_ACTIVATE && w as u32 & 0xffff == WA_INACTIVE;
    if alt
        || left
        || matches!(
            m,
            WM_MOUSEMOVE
                | WM_MOUSELEAVE
                | WM_LBUTTONDOWN
                | WM_LBUTTONUP
                | WM_KEYDOWN
                | WM_CHAR
                | WM_MOUSEWHEEL
                | WM_CLOSE
        )
    {
        let (x, y) = low(l);
        dispatch(Event::Manager(m, w, x, y));
        return 0;
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn overview_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            // As for the card.
            // SAFETY: call without rectangle on a window of this thread.
            unsafe { ValidateRect(h, ptr::null()) };
            dispatch(Event::Overview(m, w, (0, 0)));
            return 0;
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_KEYDOWN | WM_CHAR | WM_MOUSEWHEEL
        | WM_ACTIVATE | WM_CAPTURECHANGED | WM_CLOSE => {
            dispatch(Event::Overview(m, w, low(l)));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn picker_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_KEYDOWN | WM_MOUSEWHEEL | WM_ACTIVATE => {
            let (x, y) = low(l);
            dispatch(Event::Picker(m, w, x, y));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn control_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: forward original menu message parameters synchronously.
    if w == 0 && unsafe { menu_surface::handle(m, l) } {
        return 1;
    }
    thread_local!(static CREATED: u32 = {
        // SAFETY: zero-terminated name.
        unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) }
    });
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_CAPTURECHANGED => {
            dispatch(Event::Captured(m, win::message_cursor()))
        }
        WM_TIMER => dispatch(Event::Timer(w)),
        WM_HOTKEY => dispatch(Event::Hotkey(w, l as u32)),
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => dispatch(Event::Theme),
        WM_DISPLAYCHANGE => dispatch(Event::Display),
        guard::GUARD => dispatch(Event::Guard(guard::News::from_wparam(w))),
        space::CHANGED => dispatch(Event::Desktops),
        space::REPLY => {
            while let Some(r) = space::next_reply() {
                dispatch(Event::Space(r));
            }
        }
        WM_QUERYENDSESSION => {
            dispatch(Event::Ending(true));
            return 1;
        }
        WM_ENDSESSION => dispatch(Event::Ending(w != 0)),
        DRAIN => dispatch(Event::Nothing),
        watch::MOVED => dispatch(Event::Moved),
        panes::CARRIED => dispatch(Event::Together),
        ALT_TAB => {
            while let Some(t) = alt_tab::next_told() {
                dispatch(Event::AltTab(t));
            }
        }
        pointing::ROLLED => dispatch(Event::Rolled(w as i32)),
        TRAY => dispatch(Event::Tray(l as u32 & 0xffff)),
        WM_COPYDATA => {
            // SAFETY: parameter of the message being handled.
            let Some((mark, line)) = (unsafe { ask::text_of(l, crate::model::line::LONGEST) }) else { return 0 };
            if mark == ask::QUESTION {
                // As below. Whoever asks waits for the answer in its own loop.
                QUEUE.with(|q| q.borrow_mut().push_back(Event::Asked(line, Win(w as isize))));
                // SAFETY: message without pointer to our own window.
                unsafe { PostMessageW(h, DRAIN, 0, 0) };
                return 1;
            }
            if line.starts_with("dump") {
                dispatch(Event::Command(line));
            } else {
                // Windows forbids COM calls during a synchronous message of another program:
                // the order runs just after, from our own loop.
                QUEUE.with(|q| q.borrow_mut().push_back(Event::Command(line)));
                // SAFETY: message without pointer to our own window.
                unsafe { PostMessageW(h, DRAIN, 0, 0) };
            }
            return 1;
        }
        _ if m == CREATED.with(|c| *c) => dispatch(Event::TaskbarCreated),
        // SAFETY: arguments received as they are from Windows.
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    0
}

/// True if a notification or a Windows panel has the keyboard. Windows then refuses to activate the chosen
/// tab, unless the bar itself was activated by the click.
fn shell_panel_in_front() -> bool {
    win::foreground().class() == "Windows.UI.Core.CoreWindow"
}

fn create_window(class: &str, ex: u32) -> Win {
    let class = wide(class);
    // SAFETY: class registered by `run`, strings alive during the call.
    Win::from_hwnd(unsafe {
        CreateWindowExW(
            ex,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            ptr::null_mut(),
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null::<CREATESTRUCTW>().cast(),
        )
    })
}

fn root_owner(w: Win) -> Win {
    // SAFETY: an invalid window gives null.
    Win::from_hwnd(unsafe { GetAncestor(w.hwnd(), GA_ROOTOWNER) })
}

/// Keys held with a shortcut, as Windows numbers them.
fn modifiers(s: Shortcut) -> u32 {
    let held = [(s.ctrl, MOD_CONTROL), (s.alt, MOD_ALT), (s.shift, MOD_SHIFT), (s.win, MOD_WIN)];
    held.iter().filter(|h| h.0).fold(0, |all, h| all | h.1)
}

/// Name of the application of a window, for the user.
fn app_name(w: Win) -> String {
    win::process_path(w.owner_ids().0).as_deref().map_or("this window", stem).to_owned()
}

fn stem(path: &str) -> &str {
    Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("?")
}

impl App {
    /// Debug trace, active only if `TABSPACE_TRACE` names a file.
    fn note(&self, what: &str) {
        let Some(path) = &self.trace else { return };
        let mut line = format!("{:>8.1} {what}", self.born.elapsed().as_secs_f64() * 1000.0);
        for g in &self.groups {
            let a = g.tabs.active();
            let _ = write!(
                line,
                " | active {} zoom={} v={:?} frame={:?} max={:?} pending={:?} tries={} bar={}",
                a.0,
                a.zoomed(),
                a.visible_rect().unwrap_or_default(),
                g.frame,
                g.maximized.map(|m| m.owner),
                g.unzooming,
                g.tries,
                g.bar_shown
            );
        }
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{line}");
        }
    }

    fn handle(&mut self, ev: Event) -> Option<Menu> {
        self.stats.events += 1;
        if self.trace.is_some() {
            self.note(&format!("{ev:x?}"));
        }
        self.note_ours();
        // Its own messages say what they change. A burst of the others is read once.
        if let Some(o) = self.overview.as_mut()
            && !matches!(ev, Event::Overview(..) | Event::Timer(_) | Event::Command(_) | Event::Around(..))
            && !mem::replace(&mut o.stale, true)
        {
            self.arm_shared(Shared::Overview, overview::REFRESH_MS);
        }
        match ev {
            Event::Win(ev, w, at) => {
                let t = Instant::now();
                self.on_window(ev, w);
                if ev == EVENT_OBJECT_LOCATIONCHANGE {
                    self.stats.moves.record(at, t);
                }
            }
            Event::Reordered => self.arm_shared(Shared::Front, FRONT_MS),
            Event::NativePress(win, at) => self.native_press(win, at),
            Event::Bar(m, bar, at, screen, held) => return self.on_bar(m, bar, at, screen, held),
            Event::Captured(m, at) => self.on_captured(m, at),
            Event::Divider(m, win, at) => return self.on_divider(m, win, at),
            Event::Together => self.on_arrived(),
            Event::Timer(id) if id == Shared::Pointer as usize => return self.look_at_pointer(),
            Event::Timer(id) if id == Shared::Gesture as usize => return self.look_at_gesture(),
            Event::Timer(id) => self.on_timer(id),
            Event::Rolled(delta) => return self.on_rolled(delta),
            Event::Carried(c) => self.on_carried(c),
            Event::Hotkey(drag::ESCAPE, _) if self.drag.is_some() => self.cancel_drag(),
            Event::Hotkey(drag::ESCAPE, _) => self.unselect(),
            Event::Hotkey(pointing::ESCAPE, _) => return self.end_gesture(false),
            Event::Hotkey(id, keys) => {
                // The shortcuts may have changed since the keys were pressed: a number alone would run something else.
                let same = |b: &&Bound| u32::from(b.keys.key) == keys >> 16 && modifiers(b.keys) == keys & 0xffff;
                let bound = id.checked_sub(FIRST_KEY).and_then(|i| self.bound.get(i)).filter(same);
                let what = bound.map(|b| b.what.clone())?;
                match what {
                    Use::Command(call) => return self.run_by_keys(&call),
                    Use::TabNumber(n) => {
                        return self.run_by_keys(&Call::with(Id::GoToTab, Arg::Place(n as u8)));
                    }
                    Use::Gestures => self.begin_gesture(),
                }
            }
            Event::Command(c) => self.command(&c),
            Event::Asked(text, from) => return self.asked(&text, from),
            Event::Tray(m) if m == WM_RBUTTONUP => return Some(Menu::Tray),
            Event::Tray(m) if m == WM_LBUTTONUP => self.open_manager(pages::Page::GENERAL),
            Event::Tray(_) | Event::Nothing => {}
            Event::TaskbarCreated => {
                self.tray(NIM_ADD);
                self.spaces_ok = true;
                self.watch_spaces();
            }
            Event::Moved => {
                if let Some(g) = self.groups.iter().position(|g| g.watch.is_some()) {
                    self.groups[g].watch.iter().for_each(watch::Watch::seen);
                    self.follow(g);
                }
                if let Some(s) = self.steer.as_mut() {
                    self.stats.moves.requests += u64::from(s.push());
                }
            }
            Event::Answered(w, serial) => {
                if let Some(s) = self.steer.as_mut().filter(|s| s.win == w) {
                    s.answered(serial);
                    // Moves of the mouse may still wait behind this answer: ask for where it is now.
                    match self.drag {
                        Some(Drag::Group { .. }) => self.on_captured(WM_MOUSEMOVE, win::cursor()),
                        _ => self.stats.moves.requests += u64::from(s.push()),
                    }
                }
            }
            Event::Display => {
                self.close_overview();
                self.on_display();
                if self.local.is_some() {
                    self.arm_shared(Shared::Screens, DISPLAY_MS);
                }
                self.watch_pointer();
            }
            Event::Guard(news) => self.on_guard(news),
            Event::Desktops => self.on_desktops(),
            Event::Space(r) => self.on_reply(r),
            Event::Ending(on) => {
                if !self.ending {
                    self.save_session_and_wait();
                }
                self.ending = on;
                self.local_ends(on);
                self.shadows_changed();
                self.diary.note(if on { "Windows session ending" } else { "end of session cancelled" });
            }
            Event::Theme => {
                let theme = Theme::current(self.settings.theme);
                if theme != self.theme {
                    self.theme = theme;
                    self.refresh_manager();
                    (0..self.groups.len()).for_each(|g| self.render(g));
                }
                // The work area may have changed (taskbar, screen).
                (0..self.groups.len()).for_each(|g| self.arm(g, Timer::Settle, SETTLE_MS));
            }
            Event::Picker(m, w, x, y) => self.on_picker(m, w, x, y),
            Event::Navigator(m, w, x, y) => self.on_navigator(m, w, x, y),
            Event::Palette(m, w, x, y) => return self.on_palette(m, w, x, y),
            Event::Switcher(m, w, x, y) => self.on_switcher(m, w, x, y),
            Event::AltTab(t) => self.on_alt_tab(t),
            Event::Manager(m, w, x, y) => {
                self.on_manager(m, w, x, y);
                if !self.menu_open
                    && let Some(manager) = &self.manager
                    && let Some(request) = &manager.color_request
                {
                    let rgb = match request {
                        manager::ColorRequest::Preview(i) => {
                            manager.demo.tints[*i].map_or(self.theme.accent, |t| t.rgb(self.theme.is_dark()))
                        }
                        manager::ColorRequest::App(app) => {
                            self.settings.app_tint(app).map_or(self.theme.accent, |t| t.rgb(self.theme.is_dark()))
                        }
                        manager::ColorRequest::Theme(i) => {
                            let pages::Page::ThemeEditor(t) = &manager.page else {
                                return None;
                            };
                            *t.palette.0.get(*i)?
                        }
                    };
                    return Some(Menu::Swatch(manager.win, rgb));
                }
            }
            Event::Overview(m, w, at) => return self.on_overview(m, w, at),
            Event::Around(ev, w) => self.around(ev, w),
            Event::Full(w) => self.full_moved(w),
            Event::PaintCard => self.card.iter().for_each(Card::paint),
            Event::Rename(keep) => self.end_rename(keep),
            Event::NameChanged(field) => self.fit_group_name(field),
            Event::Wheel(bar, up) => self.scroll(bar, up),
            Event::Chosen(menu, choice) => {
                self.menu_open = false;
                return self.on_choice(menu, choice);
            }
        }
        None
    }

    /// Takes or gives back the keyboard shortcuts, depending on the settings.
    fn bind_keys(&mut self) {
        self.release_keys();
        // New keys are being chosen: they come back afterwards.
        if !self.settings.hotkeys || key_pages::listening() {
            return;
        }
        let (mut taken, mut twice) = (Vec::new(), Vec::new());
        for (keys, what) in self.settings.every_shortcut() {
            let kind = if what == Use::Gestures { Kind::Gestures } else { Kind::Shortcuts };
            if self.is_spared(kind) || kind == Kind::Gestures && self.pointing.paused {
                continue;
            }
            // Two commands for the same keys: the first one wins, and the user is told.
            let double = self.bound.iter().any(|b| b.keys == keys);
            // Kept pressed, the keys go through the tabs. Everything else happens once.
            let repeats = matches!(&what, Use::Command(c) if c.id.get().repeats);
            let ours = !double && self.take_keys((FIRST_KEY + self.bound.len()) as i32, keys, repeats);
            if double {
                twice.push(keys.to_string());
            } else if !ours {
                taken.push(keys.to_string());
            }
            self.bound.push(Bound { keys, what, ours });
        }
        let mut problems = Vec::new();
        for (keys, why) in [(taken, tr!("shortcuts.warn.taken")), (twice, tr!("shortcuts.warn.twice"))] {
            if keys.is_empty() {
                continue;
            }
            problems.push(format!("{why}: {}.", keys.join(", ")));
        }
        // Said once: the shortcuts are taken again each time something about them changes.
        for text in problems.iter().filter(|p| !self.told.contains(p)) {
            self.diary.note(text);
            // A second instance, for tests, always finds them taken.
            if !isolation::is_test() {
                self.notify(text);
            }
        }
        self.told = problems;
    }

    /// Gives every shortcut back to Windows.
    fn release_keys(&mut self) {
        for i in 0..self.bound.len() {
            // SAFETY: call without pointer on our window.
            unsafe { UnregisterHotKey(self.control.hwnd(), (FIRST_KEY + i) as i32) };
        }
        self.bound.clear();
    }

    /// Asks Windows for a shortcut. False if another program has it.
    fn take_keys(&self, id: i32, s: Shortcut, repeats: bool) -> bool {
        let mods = modifiers(s) | if repeats { 0 } else { MOD_NOREPEAT };
        // SAFETY: call without pointer on our window.
        unsafe { RegisterHotKey(self.control.hwnd(), id, mods, s.key.into()) != 0 }
    }

    fn group_of(&self, w: Win) -> Option<usize> {
        self.groups.iter().position(|g| g.tabs.position(w).is_some())
    }
    fn index(&self, gid: u32) -> Option<usize> {
        self.groups.iter().position(|g| g.id == gid)
    }
    fn arm(&mut self, g: usize, t: Timer, ms: u32) {
        self.groups[g].settling |= t == Timer::Verify;
        let id = (self.groups[g].id as usize) << 2 | t as usize;
        // SAFETY: timer attached to our control window.
        unsafe { SetTimer(self.control.hwnd(), id, ms, None) };
    }

    fn arm_shared(&self, t: Shared, ms: u32) {
        // SAFETY: timer attached to our control window.
        unsafe { SetTimer(self.control.hwnd(), t as usize, ms, None) };
    }

    // --- Events ------------------------------------------------------------------------------

    /// Windows sometimes gives the foreground without announcing it, for example when an application takes it back while
    /// windows open. It still announces that the order of the windows changed.
    fn check_front(&mut self) {
        let front = win::foreground();
        // The visible tabs of a split group have just been raised: its bar goes under the lowest one.
        if let Some(g) = self.group_of(root_owner(front)).filter(|&g| self.groups[g].split.is_some()) {
            self.refresh(g);
        }
        // Null for a moment between two windows. Our own ones are never announced.
        if front != self.front && front.0 != 0 && front.owner_ids().0 != std::process::id() {
            self.on_window(EVENT_SYSTEM_FOREGROUND, front);
        }
    }

    fn on_window(&mut self, ev: u32, w: Win) {
        if ev == EVENT_SYSTEM_FOREGROUND {
            let before = mem::replace(&mut self.front, w);
            self.mind_front();
            self.sweep();
            if self.front_moved(w, before) {
                return;
            }
            // An event may be late: another window had the keyboard just before the field opened.
            if self.rename.as_ref().is_some_and(|r| !r.has_keyboard()) {
                self.end_rename(true);
            }
            let w = root_owner(w);
            self.left_behind(self.group_of(w));
            if let Some(g) = self.group_of(w)
                && self.groups[g].keep_zoom_focus(w)
            {
                if !self.groups[g].settling {
                    self.arm(g, Timer::Settle, SETTLE_MS);
                }
                return;
            }
            self.note_used(w);
            if let Some((_, t)) = self.pending.take_if(|p| p.0 == w) {
                if self.stats.switches.len() < 1000 {
                    self.stats.switches.push(t.elapsed().as_secs_f64() * 1000.0);
                }
            } else if let Some((next, t)) = self.pending
                && t.elapsed() < STALE
                && self.group_of(next).is_some()
                && self.group_of(next) == self.group_of(w)
            {
                // Late event of a window already replaced; `verify` will settle any doubt.
                return;
            } else if self.group_of(w).is_some_and(|g| self.windows_chose(g, w)) {
                return;
            }
            if let Some(g) = self.group_of(w).filter(|&g| !self.groups[g].minimized) {
                self.groups[g].activate(w);
                self.fit_active(g);
                if self.groups[g].parked.is_some_and(|lead| lead != w) {
                    // Another tab was chosen in the middle of a drag.
                    self.groups[g].interactive = false;
                    self.groups[g].landing = None;
                    self.align(g);
                }
                self.follow_if_moved(g, w);
                self.raise_panes(g);
                self.refresh(g);
                self.stack_heir(g);
                // Windows may announce the window before raising it: check again afterwards.
                self.arm(g, Timer::Verify, SETTLE_MS);
            } else if self.group_of(w).is_none() {
                self.welcome(w);
                if self.group_of(w).is_none() {
                    self.consider(w);
                }
            }
            return;
        }
        let Some(g) = self.group_of(w) else {
            match ev {
                EVENT_SYSTEM_MOVESIZESTART => self.guest_starts(w),
                EVENT_OBJECT_LOCATIONCHANGE => self.guest_moves(w),
                EVENT_SYSTEM_MOVESIZEEND => self.guest_ends(w),
                _ => {}
            }
            return;
        };
        if ev == EVENT_OBJECT_LOCATIONCHANGE && !w.zoomed() && !w.minimized() && self.reg.unzoomed(w) {
            // Only now can it be asked to take its place.
            self.groups[g].tries = 0;
        }
        // The effect of our own requests, sometimes late, does not change the state of the group: the
        // window complies with it.
        if ev == EVENT_SYSTEM_MINIMIZESTART && self.reg.expected_minimize(w) {
            if !self.groups[g].minimized {
                self.reg.unminimize(w);
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
            return;
        }
        if ev == EVENT_SYSTEM_MINIMIZEEND && self.reg.expected_restore(w) {
            if self.groups[g].minimized {
                self.reg.minimize(w);
            }
            self.arm(g, Timer::Verify, SETTLE_MS);
            return;
        }
        if matches!(ev, EVENT_OBJECT_CLOAKED | EVENT_OBJECT_UNCLOAKED) {
            self.watch_spaces();
        }
        let active = self.groups[g].tabs.active() == w;
        match ev {
            EVENT_OBJECT_DESTROY => self.leave(w, Why::Destroyed),
            EVENT_OBJECT_HIDE => {
                self.sweep();
                self.on_freeze(w);
            }
            // A frozen application wakes up: Windows shows it again in front of the tab chosen meanwhile.
            EVENT_OBJECT_SHOW => self.arm(g, Timer::Verify, SETTLE_MS),
            EVENT_OBJECT_LOCATIONCHANGE if active => {
                self.follow(g);
                if self.groups[g].interactive {
                    self.hint_for_group(g);
                }
                if let Some(s) = self.steer.as_mut().filter(|s| s.win == w) {
                    self.stats.moves.requests += u64::from(s.push());
                }
            }
            // A tab that is not in use moved by itself: its place is not its own to choose.
            EVENT_OBJECT_LOCATIONCHANGE if self.strayed(g, w) => self.arm(g, Timer::Verify, SETTLE_MS),
            EVENT_OBJECT_NAMECHANGE => {
                if self.reg.reread(w) {
                    self.render(g);
                }
            }
            EVENT_OBJECT_CLOAKED if active && w.cloaked() => self.show_bar(g, false),
            EVENT_OBJECT_UNCLOAKED if active && !w.cloaked() => {
                let gr = &self.groups[g];
                if !gr.minimized && !gr.fullscreen {
                    self.show_bar(g, true);
                }
            }
            EVENT_SYSTEM_MOVESIZESTART if active => {
                self.groups[g].activation = None;
                self.groups[g].zoom_focus = None;
                self.groups[g].interactive = true;
                self.groups[g].settling = false;
                self.take_grip(g);
                self.park(g);
            }
            EVENT_SYSTEM_MOVESIZEEND if active && (self.dropped_by_title(g, w) || self.undocked_by_title(g, w)) => {}
            // The active tab may have changed during the drag.
            EVENT_SYSTEM_MOVESIZEEND if active || self.groups[g].interactive => self.drop_group(g),
            EVENT_SYSTEM_MINIMIZESTART if !self.groups[g].minimized => {
                self.groups[g].minimized = true;
                self.show_bar(g, false);
                for &o in self.groups[g].tabs.items().iter().filter(|&&o| o != w) {
                    self.reg.minimize(o);
                }
                self.groups[g].tries = 0;
                self.arm(g, Timer::Verify, SETTLE_MS * 2);
            }
            EVENT_SYSTEM_MINIMIZEEND if self.groups[g].minimized => {
                let gr = &mut self.groups[g];
                gr.minimized = false;
                // Those counted until now were about the minimization.
                gr.tries = 0;
                // A window maximized then minimized comes back to the normal state when shown
                // without being activated; the group keeps filling the screen.
                if let Some(m) = gr.maximized.as_mut() {
                    m.owner = m.owner.filter(|&o| o == w && w.zoomed());
                }
                gr.activate(w);
                // In this order: see `form`.
                self.show_bar(g, true);
                self.align(g);
                self.raise_panes(g);
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
            _ => {}
        }
    }
}

/// The hooks of the registry only follow the windows of the groups. This one lives as long as Mission Control.
extern "system" fn on_other_event(_: HWINEVENTHOOK, ev: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object == 0 && child == 0 && !h.is_null() {
        dispatch(Event::Around(ev, Win::from_hwnd(h)));
    }
}

/// Windows shown, hidden or destroyed, whatever their program.
fn hook_others() -> HWINEVENTHOOK {
    let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
    let (first, last) = (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE);
    // SAFETY: as in `hook`.
    unsafe { SetWinEventHook(first, last, ptr::null_mut(), Some(on_other_event), 0, 0, flags) }
}

fn hook(first: u32, last: u32, pid: u32, tid: u32) -> HWINEVENTHOOK {
    let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
    // SAFETY: out-of-context callback, so run on this thread by its message loop.
    unsafe { SetWinEventHook(first, last, ptr::null_mut(), Some(on_win_event), pid, tid, flags) }
}

/// Runs TabSpace until the user quits.
pub fn run() {
    type Proc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
    let control_class = control_class();
    let classes: [(&str, Proc); 15] = [
        ("TabSpaceManager", manager_proc),
        ("TabSpaceOverview", overview_proc),
        ("TabSpaceNavigator", navigator_proc),
        ("TabSpacePalette", palette_proc),
        ("TabSpaceSwitcher", switcher_proc),
        ("TabSpaceDock", dock_proc),
        ("TabSpaceBar", bar_proc),
        ("TabSpaceSnap", bar_proc),
        ("TabSpaceTip", bar_proc),
        ("TabSpaceNativeSnap", snap::native_proc),
        ("TabSpaceSplit", panes::divider_proc),
        ("TabSpaceCard", card_proc),
        ("TabSpacePicker", picker_proc),
        ("TabSpaceRename", rename::frame_proc),
        (&control_class, control_proc),
    ];
    for (name, proc) in classes {
        let name = wide(name);
        // SAFETY: complete structure, name alive during the call.
        unsafe {
            let c = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: GetModuleHandleW(ptr::null()),
                hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                // Seen only in the announced place of a group: the other windows are drawn entirely.
                hbrBackground: (COLOR_HIGHLIGHT + 1) as usize as HBRUSH,
                lpszClassName: name.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&c);
        }
    }
    let control = create_window(&control_class, WS_EX_TOOLWINDOW);
    let diary = Diary::new(state_dir());
    let first = diary.is_new();
    diary.note(&format!("TabSpace {} starting", env!("CARGO_PKG_VERSION")));
    hovering::prepare(&diary);
    let mut settings = persist::load_settings(&diary);
    if let Err(why) = locales::apply(&settings.language) {
        diary.note(&format!("the interface stays in English: {why}"));
    }
    let unknown = !crate::platform::system::is_supported() && !settings.has_seen(Tip::Windows);
    if unknown {
        crate::platform::system::warn(tr!("tips.windows"));
        settings.see(Tip::Windows);
    }
    let me = std::process::id();
    let auto = Automatic::load(&diary);
    let mut app = App {
        control,
        groups: Vec::new(),
        next_id: FIRST_GROUP,
        reg: Registry::default(),
        journal: Journal {
            owner: win::process_birth(me).map(|b| (me, b)),
            // What the last run could not put back is tried again with the first change.
            taskbar: Journal::load(&journal_path()).map(|j| j.taskbar).unwrap_or_default(),
            ..Journal::default()
        },
        late: Late::default(),
        undressable: Vec::new(),
        languages: Vec::new(),
        diary,
        theme: Theme::current(settings.theme),
        settings,
        waiting: Vec::new(),
        written: Vec::new(),
        ending: false,
        layout: Layout::read(),
        spaces_ok: true,
        local: None,
        drag: None,
        order: None,
        slide: None,
        exchange: None,
        selected: Selection::default(),
        escape: false,
        menu_open: false,
        held: None,
        reveal: None,
        launches: launching::Launches::default(),
        aim: None,
        to_close: Vec::new(),
        kept: VecDeque::new(),
        steer: None,
        carry: None,
        slid: None,
        parted: None,
        zone: None,
        picker: None,
        navigator: None,
        palette: None,
        switcher: None,
        alt_tab: None,
        history: History::default(),
        recent: palette::read_recent(),
        overview: None,
        guest: None,
        card: None,
        dock: None,
        loose: None,
        rename: None,
        dissolved: Vec::new(),
        tip: None,
        tour: None,
        bound: Vec::new(),
        told: Vec::new(),
        bound_for: None,
        hint: None,
        meter: Default::default(),
        pointing: pointing::Pointing::default(),
        manager: None,
        naming: None,
        auto,
        restoring: None,
        undo: Vec::new(),
        draft: None,
        named: None,
        empty_press: None,
        pending: None,
        front: win::foreground(),
        closing: None,
        pressed: None,
        caption_press: None,
        snap: None,
        native_snap: None,
        trace: std::env::var_os("TABSPACE_TRACE").map(PathBuf::from),
        born: Instant::now(),
        stats: Stats::default(),
    };
    guard::keep(control);
    if unknown {
        app.save_settings();
    }
    crate::spaces::watch(control, space::CHANGED);
    app.tray(NIM_ADD);
    app.bind_keys();
    app.mind_front();
    app.watch_pointer();
    app.mind_alt_tab();
    // SAFETY: call without pointer. Asks to be told about the end of the session before other programs:
    // otherwise remembered groups would empty as the applications leave.
    unsafe { SetProcessShutdownParameters(0x3ff, 0) };
    app.recall();
    app.mind_screens();
    app.known_to_rules();
    if first {
        app.greet();
    }
    APP.with(|a| *a.borrow_mut() = Some(app));
    // Handles the orders received while the groups were being restored.
    dispatch(Event::Nothing);
    // A test may ask not to hear who is in front, as happens at times on a real computer.
    let deaf = isolation::is_test() && std::env::var("TABSPACE_FAULT").as_deref() == Ok("silent-front");
    let announced = if deaf { EVENT_OBJECT_REORDER } else { EVENT_SYSTEM_FOREGROUND };
    let _global = [
        hook(announced, announced, 0, 0),
        hook(EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER, 0, 0),
        hook(EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND, 0, 0),
        hook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, 0, 0),
    ];
    let mut m = MSG::default();
    // SAFETY: standard message loop; `m` is valid for writing.
    unsafe {
        while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {
            if let Some(keep) = rename::verdict(&m) {
                dispatch(Event::Rename(keep));
                continue;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
