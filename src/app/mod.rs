//! Contrôleur : relie les événements de Windows aux groupes d'onglets.
//!
//! Principe : chaque application garde sa propre fenêtre, indépendante. Les fenêtres d'un groupe
//! sont empilées au même endroit et la barre se place juste derrière la fenêtre active.
//! Aucune n'est cachée, rattachée ni modifiée de l'intérieur.

mod bar;
mod commands;
mod groups;
mod menu;
mod picker;
mod placement;

use crate::model::geom::{Rect, filled, fit_below_bar, scale, tab_rects};
use crate::model::tabs::{Step, Tabs};
use crate::platform::gfx::{Align, Canvas, Face, IconId, Theme};
use crate::platform::window::{self as win, Monitor, Win, ZOrder, wide};
use crate::recovery;
use crate::recovery::journal::{Journal, journal_path};
use crate::spaces::Helper;
use picker::Picker;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, mem, ptr};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, ReleaseCapture, SetCapture, TME_LEAVE,
    TRACKMOUSEEVENT, TrackMouseEvent, VK_LEFT, VK_RIGHT,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON,
    SHGetFileInfoW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CREATESTRUCTW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
    EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZESTART, GA_ROOTOWNER, GWL_STYLE,
    GetAncestor, GetMessageW, GetWindowLongPtrW, IDC_ARROW, IDI_APPLICATION, KillTimer, LoadCursorW, LoadIconW,
    MA_NOACTIVATE, MF_GRAYED, MF_SEPARATOR, MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SW_HIDE, SW_SHOWNOACTIVATE, SetTimer, ShowWindow, TPM_NONOTIFY, TPM_RETURNCMD,
    TrackPopupMenu, TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_ACTIVATE, WM_APP,
    WM_CAPTURECHANGED, WM_COPYDATA, WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_THICKFRAME,
};

/// Hauteur visible de la barre, en pixels logiques.
const BAR: i32 = 36;
/// Partie de la barre glissée sous la fenêtre, pour remplir ses coins arrondis.
const TUCK: i32 = 10;
/// Attente après le dernier mouvement avant de réaligner, en millisecondes.
const SETTLE_MS: u32 = 120;
/// Intervalle minimal entre deux redimensionnements des fenêtres du dessous.
const FOLLOW_MS: u32 = 40;
/// Durée pendant laquelle une annonce de premier plan peut encore concerner l'onglet précédent.
const STALE: Duration = Duration::from_millis(400);
const TRAY: u32 = WM_APP + 1;
const DRAIN: u32 = WM_APP + 2;
pub const CONTROL_CLASS: &str = "TabSpaceControle";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Timer {
    Settle = 0,
    Verify = 1,
    Follow = 2,
}

#[derive(Debug)]
enum Event {
    Win(u32, Win),
    Bar(u32, Win, i32, i32),
    Captured(u32),
    Timer(usize),
    Hotkey(usize),
    Command(String),
    /// Réveille la file sans rien demander d'autre.
    Nothing,
    Tray(u32),
    TaskbarCreated,
    Theme,
    Picker(u32, usize, i32, i32),
    Chosen(Menu, usize),
}

/// Menu à ouvrir une fois le contrôleur libéré, car Windows y fait tourner sa propre boucle.
#[derive(Debug, Clone, Copy)]
enum Menu {
    Tray,
    Tab(u32, Win),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hit {
    Tab(usize),
    Close(usize),
    Plus,
    Empty,
}

#[derive(Debug, Clone, Copy)]
enum Drag {
    /// Bouton enfoncé sur un onglet, encore dans la barre.
    Tab { gid: u32, win: Win, x: i32, y: i32 },
    /// Onglet sorti de la barre : la fenêtre suit le pointeur.
    Torn { win: Win, dx: i32, dy: i32 },
    /// Zone vide de la barre : tout le groupe suit le pointeur.
    Group { gid: u32, x: i32, y: i32, from: Rect },
}

#[derive(Debug, Clone, Copy)]
struct Maximized {
    /// Fenêtre réellement agrandie au sens de Windows, s'il y en a une.
    owner: Option<Win>,
    before: Rect,
}

#[derive(Debug)]
struct Group {
    id: u32,
    tabs: Tabs<Win>,
    bar: Win,
    canvas: Option<Canvas>,
    /// Partie visible commune aux fenêtres du groupe.
    frame: Rect,
    maximized: Option<Maximized>,
    /// Fenêtre à qui l'on vient de demander de quitter l'état agrandi : son ancien état, encore
    /// visible un instant, ne doit pas passer pour un clic de l'utilisateur.
    unzooming: Option<Win>,
    /// Réalignement en cours : le cadre fait autorité et les positions lues sont provisoires.
    settling: bool,
    minimized: bool,
    fullscreen: bool,
    interactive: bool,
    following: bool,
    bar_shown: bool,
    tries: u8,
    hover: Option<Hit>,
    drop_hint: bool,
}

#[derive(Debug)]
struct Look {
    title: String,
    icon: IconId,
}

type Hooks = ([HWINEVENTHOOK; 3], usize);

/// Compteurs exposés au banc d'essai.
#[derive(Debug, Default)]
struct Stats {
    events: u64,
    renders: u64,
    switches: Vec<f64>,
}

#[derive(Debug)]
struct App {
    control: Win,
    groups: Vec<Group>,
    next_id: u32,
    looks: HashMap<Win, Look>,
    hooks: HashMap<(u32, u32), Hooks>,
    /// Fenêtres au format fixe : seule leur position est suivie.
    rigid: Vec<Win>,
    /// Applications (Electron surtout) qui refusent de laisser la place de la barre une fois
    /// agrandies : elles remplissent l'écran comme des fenêtres normales.
    stubborn: Vec<Win>,
    journal: Journal,
    /// Faux après un échec des interfaces internes : la commande est alors grisée.
    spaces_ok: bool,
    drag: Option<Drag>,
    picker: Option<Picker>,
    pending: Option<(Win, Instant)>,
    /// Onglet dont la croix vient d'être cliquée.
    closing: Option<Win>,
    trace: Option<PathBuf>,
    born: Instant,
    theme: Theme,
    stats: Stats,
}

thread_local! {
    static QUEUE: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Met un événement en file et la vide, sauf si le contrôleur est déjà au travail plus haut dans la pile.
fn dispatch(ev: Event) {
    QUEUE.with(|q| q.borrow_mut().push_back(ev));
    loop {
        let menu = APP.with(|cell| {
            let Ok(mut app) = cell.try_borrow_mut() else { return None };
            let app = app.as_mut()?;
            while let Some(ev) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
                if let Some(menu) = app.handle(ev) {
                    return Some((menu, app.control, app.spaces_ok));
                }
            }
            None
        });
        let Some((menu, control, can_move)) = menu else { return };
        let choice = menu::open_menu(menu, control, can_move);
        QUEUE.with(|q| q.borrow_mut().push_back(Event::Chosen(menu, choice)));
    }
}

unsafe extern "system" fn on_win_event(_: HWINEVENTHOOK, ev: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object == 0 && child == 0 && !h.is_null() {
        dispatch(Event::Win(ev, Win::from_hwnd(h)));
    }
}

const fn low(l: LPARAM) -> (i32, i32) {
    ((l & 0xffff) as i16 as i32, (l >> 16 & 0xffff) as i16 as i32)
}

unsafe extern "system" fn bar_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_MBUTTONUP | WM_RBUTTONUP | WM_MOUSELEAVE => {
            let (x, y) = low(l);
            dispatch(Event::Bar(m, Win::from_hwnd(h), x, y));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments reçus tels quels de Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

unsafe extern "system" fn picker_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_KEYDOWN | WM_MOUSEWHEEL | WM_ACTIVATE => {
            let (x, y) = low(l);
            dispatch(Event::Picker(m, w, x, y));
            return 0;
        }
        _ => {}
    }
    // SAFETY: arguments reçus tels quels de Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

unsafe extern "system" fn control_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    thread_local!(static CREATED: u32 = {
        // SAFETY: nom terminé par zéro.
        unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) }
    });
    match m {
        WM_MOUSEMOVE | WM_LBUTTONUP | WM_CAPTURECHANGED => dispatch(Event::Captured(m)),
        WM_TIMER => dispatch(Event::Timer(w)),
        WM_HOTKEY => dispatch(Event::Hotkey(w)),
        WM_SETTINGCHANGE => dispatch(Event::Theme),
        DRAIN => dispatch(Event::Nothing),
        TRAY => dispatch(Event::Tray(l as u32 & 0xffff)),
        WM_COPYDATA => {
            // SAFETY: pour WM_COPYDATA, `l` vise une COPYDATASTRUCT valide pendant le message.
            let bytes = unsafe {
                let d = &*(l as *const COPYDATASTRUCT);
                if d.lpData.is_null() {
                    &[]
                } else {
                    std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize)
                }
            };
            let line = String::from_utf8_lossy(bytes).into_owned();
            if line.starts_with("dump") {
                dispatch(Event::Command(line));
            } else {
                // Windows interdit les appels COM pendant un message synchrone d'un autre
                // programme : l'ordre est exécuté juste après, depuis notre propre boucle.
                QUEUE.with(|q| q.borrow_mut().push_back(Event::Command(line)));
                // SAFETY: message sans pointeur vers notre propre fenêtre.
                unsafe { PostMessageW(h, DRAIN, 0, 0) };
            }
            return 1;
        }
        _ if m == CREATED.with(|c| *c) => dispatch(Event::TaskbarCreated),
        // SAFETY: arguments reçus tels quels de Windows.
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    0
}

fn create_window(class: &str, ex: u32) -> Win {
    let class = wide(class);
    // SAFETY: classe enregistrée par `run`, chaînes vivantes pendant l'appel.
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
    // SAFETY: une fenêtre invalide donne null.
    Win::from_hwnd(unsafe { GetAncestor(w.hwnd(), GA_ROOTOWNER) })
}

fn stem(path: &str) -> &str {
    Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("?")
}

impl App {
    /// Trace de mise au point, active seulement si `TABSPACE_TRACE` désigne un fichier.
    fn note(&self, what: &str) {
        let Some(path) = &self.trace else { return };
        let mut line = format!("{:>8.1} {what}", self.born.elapsed().as_secs_f64() * 1000.0);
        for g in &self.groups {
            let a = g.tabs.active();
            let _ = write!(
                line,
                " | actif {} zoom={} v={:?} cadre={:?} max={:?} attente={:?} essais={} barre={}",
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
        match ev {
            Event::Win(ev, w) => self.on_window(ev, w),
            Event::Bar(m, bar, x, y) => return self.on_bar(m, bar, x, y),
            Event::Captured(m) => self.on_captured(m),
            Event::Timer(id) => self.on_timer(id),
            Event::Hotkey(id) => match id {
                1 => self.step(Step::Next),
                2 => self.step(Step::Previous),
                3 => self.open_picker(None),
                _ => self.quit(),
            },
            Event::Command(c) => self.command(&c),
            Event::Tray(m) if m == WM_RBUTTONUP => return Some(Menu::Tray),
            Event::Tray(m) if m == WM_LBUTTONUP => self.open_picker(None),
            Event::Tray(_) | Event::Nothing => {}
            Event::TaskbarCreated => {
                self.tray(NIM_ADD);
                self.spaces_ok = true;
            }
            Event::Theme => {
                let theme = Theme::current();
                if theme != self.theme {
                    self.theme = theme;
                    (0..self.groups.len()).for_each(|g| self.render(g));
                }
                // La zone de travail a pu changer (barre des tâches, écran).
                (0..self.groups.len()).for_each(|g| self.arm(g, Timer::Settle, SETTLE_MS));
            }
            Event::Picker(m, w, x, y) => self.on_picker(m, w, x, y),
            Event::Chosen(menu, choice) => self.on_choice(menu, choice),
        }
        None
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
        // SAFETY: minuterie rattachée à notre fenêtre de contrôle.
        unsafe { SetTimer(self.control.hwnd(), id, ms, None) };
    }

    // --- Événements --------------------------------------------------------------------------

    fn on_window(&mut self, ev: u32, w: Win) {
        if ev == EVENT_SYSTEM_FOREGROUND {
            if self.groups.iter().any(|g| g.tabs.items().iter().any(|t| !t.exists())) {
                self.sweep();
            }
            let w = root_owner(w);
            if let Some((_, t)) = self.pending.take_if(|p| p.0 == w) {
                self.stats.switches.push(t.elapsed().as_secs_f64() * 1000.0);
            } else if let Some((next, t)) = self.pending
                && t.elapsed() < STALE
                && self.group_of(next).is_some()
                && self.group_of(next) == self.group_of(w)
            {
                // Annonce en retard d'une fenêtre déjà remplacée ; `verify` tranchera en cas de doute.
                return;
            }
            if let Some(g) = self.group_of(w).filter(|&g| !self.groups[g].minimized) {
                self.groups[g].tabs.activate(w);
                self.follow_if_moved(g, w);
                self.refresh(g);
                self.stack_heir(g);
                // Windows peut annoncer la fenêtre avant de l'avoir remontée : on recontrôle après.
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
            return;
        }
        let Some(g) = self.group_of(w) else {
            if ev == EVENT_SYSTEM_MOVESIZEEND && w.is_application() {
                let (x, y) = win::cursor();
                if let Some(g) = self.bar_at(x, y) {
                    self.join(g, w);
                }
            }
            return;
        };
        let active = self.groups[g].tabs.active() == w;
        match ev {
            EVENT_OBJECT_DESTROY => self.leave(w),
            EVENT_OBJECT_HIDE if !w.visible() => self.leave(w),
            EVENT_OBJECT_LOCATIONCHANGE if active => self.follow(g),
            EVENT_OBJECT_NAMECHANGE => {
                let title = w.title();
                if self.looks.get(&w).is_some_and(|l| l.title != title) {
                    let look = self.look(w);
                    self.looks.insert(w, look);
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
                self.groups[g].interactive = true;
                self.groups[g].settling = false;
            }
            EVENT_SYSTEM_MOVESIZEEND if active => {
                self.groups[g].interactive = false;
                self.follow(g);
                self.settle(g);
            }
            EVENT_SYSTEM_MINIMIZESTART if !self.groups[g].minimized => {
                self.groups[g].minimized = true;
                self.show_bar(g, false);
                self.groups[g].tabs.items().iter().filter(|&&o| o != w).for_each(|o| o.minimize());
            }
            EVENT_SYSTEM_MINIMIZEEND if self.groups[g].minimized => {
                let gr = &mut self.groups[g];
                gr.minimized = false;
                // Une fenêtre agrandie puis réduite revient à l'état normal quand on la réaffiche
                // sans l'activer ; le groupe continue de remplir l'écran.
                if let Some(m) = gr.maximized.as_mut() {
                    m.owner = m.owner.filter(|&o| o == w && w.zoomed());
                }
                gr.tabs.activate(w);
                self.align(g);
                self.show_bar(g, true);
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
            _ => {}
        }
    }
}

fn hook(first: u32, last: u32, pid: u32, tid: u32) -> HWINEVENTHOOK {
    let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
    // SAFETY: rappel hors contexte, donc exécuté sur ce fil par sa boucle de messages.
    unsafe { SetWinEventHook(first, last, ptr::null_mut(), Some(on_win_event), pid, tid, flags) }
}

/// Fait tourner le prototype jusqu'à ce que l'utilisateur quitte.
pub fn run() {
    type Proc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
    let classes: [(&str, Proc); 3] =
        [("TabSpaceBarre", bar_proc), ("TabSpaceChoix", picker_proc), (CONTROL_CLASS, control_proc)];
    for (name, proc) in classes {
        let name = wide(name);
        // SAFETY: structure complète, nom vivant pendant l'appel.
        unsafe {
            let c = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: GetModuleHandleW(ptr::null()),
                hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                lpszClassName: name.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&c);
        }
    }
    let control = create_window(CONTROL_CLASS, WS_EX_TOOLWINDOW);
    let app = App {
        control,
        groups: Vec::new(),
        next_id: 1,
        looks: HashMap::new(),
        hooks: HashMap::new(),
        rigid: Vec::new(),
        stubborn: Vec::new(),
        journal: Journal::default(),
        spaces_ok: true,
        drag: None,
        picker: None,
        pending: None,
        closing: None,
        trace: std::env::var_os("TABSPACE_TRACE").map(PathBuf::from),
        born: Instant::now(),
        theme: Theme::current(),
        stats: Stats::default(),
    };
    app.tray(NIM_ADD);
    APP.with(|a| *a.borrow_mut() = Some(app));
    let _global = [
        hook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, 0, 0),
        hook(EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND, 0, 0),
        hook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, 0, 0),
    ];
    let mods = MOD_CONTROL | MOD_ALT;
    let keys = [
        (1, mods, VK_RIGHT),
        (2, mods, VK_LEFT),
        (3, mods | MOD_NOREPEAT, b'G'.into()),
        (4, mods | MOD_SHIFT | MOD_NOREPEAT, b'Q'.into()),
    ];
    let mut m = MSG::default();
    // SAFETY: boucle de messages standard ; `m` est valide en écriture.
    unsafe {
        for (id, mods, key) in keys {
            if RegisterHotKey(control.hwnd(), id, mods, key.into()) == 0 {
                eprintln!("raccourci {id} déjà pris par un autre programme");
            }
        }
        while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
