//! Contrôleur : relie les événements de Windows aux groupes d'onglets.
//!
//! Principe : chaque application garde sa propre fenêtre, indépendante. Les fenêtres d'un groupe
//! sont empilées au même endroit et la barre se place juste derrière la fenêtre active.
//! Aucune n'est cachée, rattachée ni modifiée de l'intérieur.

use crate::geom::{Rect, filled, fit_below_bar, scale, tab_rects};
use crate::gfx::{Align, Canvas, Face, IconId, Theme};
use crate::journal::{Journal, journal_path};
use crate::model::{Step, Tabs};
use crate::picker::{Outcome, Picker, Row};
use crate::spaces::Helper;
use crate::win::{self, Monitor, Win, ZOrder, wide};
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
    TRACKMOUSEEVENT, TrackMouseEvent, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT,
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
    TrackPopupMenu, TranslateMessage, WA_INACTIVE, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_ACTIVATE, WM_APP,
    WM_CAPTURECHANGED, WM_COPYDATA, WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_THICKFRAME,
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
        let choice = open_menu(menu, control, can_move);
        QUEUE.with(|q| q.borrow_mut().push_back(Event::Chosen(menu, choice)));
    }
}

fn open_menu(menu: Menu, control: Win, can_move: bool) -> usize {
    let space = if can_move { MF_STRING } else { MF_GRAYED };
    let items: &[(usize, u32, &str)] = match menu {
        Menu::Tray => &[
            (1, MF_STRING, "Nouveau groupe…\tCtrl+Alt+G"),
            (0, MF_SEPARATOR, ""),
            (9, MF_STRING, "Tout restaurer et quitter\tCtrl+Alt+Maj+Q"),
        ],
        Menu::Tab(..) => &[
            (2, MF_STRING, "Détacher cette fenêtre"),
            (3, MF_STRING, "Ajouter des fenêtres…"),
            (4, space, "Envoyer le groupe vers un nouveau bureau"),
            (5, MF_STRING, "Dissoudre le groupe"),
            (0, MF_SEPARATOR, ""),
            (6, MF_STRING, "Fermer cette fenêtre"),
        ],
    };
    let (x, y) = win::cursor();
    // SAFETY: le menu est créé, affiché et détruit ici ; les textes vivent pendant chaque ajout.
    unsafe {
        let m = CreatePopupMenu();
        for &(id, flags, text) in items {
            AppendMenuW(m, flags, id, wide(text).as_ptr());
        }
        control.activate();
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, x, y, 0, control.hwnd(), ptr::null());
        DestroyMenu(m);
        r as usize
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

/// Rend chaque fenêtre à sa place et à son état d'origine, puis à son bureau virtuel.
///
/// L'ordre compte : la première partie n'emploie que des appels documentés et réussit même si
/// l'Explorateur est arrêté.
pub fn recover(journal: &Journal) -> usize {
    let n = win::restore_all(&journal.entries);
    if !journal.desktops.is_empty() {
        let moved: Vec<(Win, u128)> =
            journal.entries.iter().filter(|e| e.desktop != 0 && e.win.exists()).map(|e| (e.win, e.desktop)).collect();
        if !moved.is_empty() {
            Helper::send(&moved);
        }
        Helper::remove(&journal.desktops, moved.first().map_or(0, |m| m.1));
    }
    n
}

impl Group {
    fn monitor(&self) -> Monitor {
        Monitor::at_rect(self.frame)
    }
    /// Zone sensible de la barre dans ses propres coordonnées.
    fn strip(&self) -> (Rect, u32) {
        let dpi = self.monitor().dpi;
        let w = self.canvas.as_ref().map_or(0, |c| c.w);
        (Rect::new(0, 0, w, scale(BAR, dpi)), dpi)
    }
    fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        let (strip, dpi) = self.strip();
        if !strip.contains(x, y) {
            return None;
        }
        let tabs = tab_rects(self.tabs.len(), strip, dpi);
        if let Some(i) = tabs.iter().position(|r| r.contains(x, y)) {
            let close = x >= tabs[i].r - scale(28, dpi) && tabs[i].w() > scale(80, dpi);
            return Some(if close { Hit::Close(i) } else { Hit::Tab(i) });
        }
        let end = tabs.last().map_or(0, |r| r.r);
        Some(if x < end + scale(40, dpi) && x >= end { Hit::Plus } else { Hit::Empty })
    }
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

    // --- Vie des groupes ---------------------------------------------------------------------

    /// Prépare une fenêtre à entrer dans un groupe. Le journal est écrit avant tout changement.
    fn adopt(&mut self, w: Win) -> bool {
        let (pid, tid) = w.owner_ids();
        if !w.exists() || self.group_of(w).is_some() || pid == std::process::id() || win::is_elevated(pid) {
            return false;
        }
        let Some(entry) = w.snapshot() else { return false };
        self.journal.entries.retain(|e| e.win != w);
        self.journal.entries.push(entry);
        if self.journal.save(&journal_path()).is_err() {
            self.journal.entries.pop();
            return false;
        }
        let hooks = self.hooks.entry((pid, tid)).or_insert_with(|| {
            let hook = |a, b| hook(a, b, pid, tid);
            let set = [
                hook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
                hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE),
                hook(EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
            ];
            (set, 0)
        });
        hooks.1 += 1;
        let look = self.look(w);
        self.looks.insert(w, look);
        // SAFETY: lecture d'un style.
        if unsafe { GetWindowLongPtrW(w.hwnd(), GWL_STYLE) as u32 } & WS_THICKFRAME == 0 {
            self.rigid.push(w);
        }
        true
    }

    /// Oublie une fenêtre : crochets, icône et entrée du journal.
    fn release(&mut self, w: Win, ids: (u32, u32)) {
        self.looks.remove(&w);
        self.rigid.retain(|&r| r != w);
        self.stubborn.retain(|&r| r != w);
        self.journal.entries.retain(|e| e.win != w);
        // Un échec laisse une entrée en trop, sans danger : elle est vérifiée avant usage.
        let _ = self.journal.save(&journal_path());
        if let Some(h) = self.hooks.get_mut(&ids) {
            h.1 -= 1;
            if h.1 == 0 {
                // SAFETY: crochets posés par `adopt`, retirés une seule fois.
                h.0.iter().for_each(|&k| unsafe {
                    UnhookWinEvent(k);
                });
                self.hooks.remove(&ids);
            }
        }
    }

    fn look(&self, w: Win) -> Look {
        let mut icon = w.icon();
        if icon.is_null()
            && let Some(path) = win::process_path(w.owner_ids().0)
        {
            let mut info = SHFILEINFOW::default();
            let size = mem::size_of::<SHFILEINFOW>() as u32;
            // SAFETY: chemin terminé par zéro, `info` de la taille annoncée. L'icône vit autant que nous.
            unsafe {
                SHGetFileInfoW(
                    wide(&path).as_ptr(),
                    FILE_ATTRIBUTE_NORMAL,
                    &mut info,
                    size,
                    SHGFI_ICON | SHGFI_SMALLICON,
                );
            }
            icon = info.hIcon;
        }
        Look { title: w.title(), icon: IconId(icon as isize) }
    }

    fn create(&mut self, wins: &[Win]) {
        let taken: Vec<Win> = wins.iter().copied().filter(|&w| self.adopt(w)).collect();
        let Some(tabs) = Tabs::new(&taken) else { return };
        let frame = taken
            .iter()
            .find(|w| !w.minimized() && !w.zoomed() && !w.fullscreen())
            .and_then(|w| w.visible_rect())
            .unwrap_or_else(|| {
                let m = Monitor::at_rect(tabs.active().rect().unwrap_or_default());
                let (dx, dy) = (m.work.w() / 8, m.work.h() / 8);
                Rect::new(m.work.l + dx, m.work.t + dy, m.work.r - dx, m.work.b - dy)
            });
        let m = Monitor::at_rect(frame);
        let id = self.next_id;
        self.next_id += 1;
        self.groups.push(Group {
            id,
            tabs,
            bar: create_window("TabSpaceBarre", WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW),
            canvas: None,
            frame: fit_below_bar(frame, m.work, scale(BAR, m.dpi)),
            maximized: None,
            unzooming: None,
            settling: false,
            minimized: false,
            fullscreen: false,
            interactive: false,
            following: false,
            bar_shown: false,
            tries: 0,
            hover: None,
            drop_hint: false,
        });
        let g = self.groups.len() - 1;
        let active = self.groups[g].tabs.active();
        active.activate();
        self.align(g);
        self.show_bar(g, true);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    fn join(&mut self, g: usize, w: Win) {
        if self.adopt(w) {
            self.groups[g].tabs.push(w);
            self.select(g, w);
            self.align(g);
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
    }

    /// Retire une fenêtre de son groupe et la laisse vivre. Un groupe d'une seule fenêtre disparaît.
    fn leave(&mut self, w: Win) {
        let Some(g) = self.group_of(w) else { return };
        // Le processus peut être mort : on retrouve ses identifiants dans les crochets.
        let ids = self.ids(w);
        let was_active = self.groups[g].tabs.active() == w;
        if self.groups[g].tabs.len() > 1 {
            self.groups[g].tabs.remove(w);
        }
        let rest = self.groups[g].tabs.items().to_vec();
        self.release(w, ids);
        match rest.as_slice() {
            [last] => {
                let last = *last;
                if last != w {
                    let ids = self.ids(last);
                    self.release(last, ids);
                }
                let gone = self.groups.remove(g);
                // SAFETY: barre créée par `create`, détruite une seule fois.
                unsafe { DestroyWindow(gone.bar.hwnd()) };
            }
            _ => {
                // Fermée par notre croix, nous avons le droit de choisir la suite. Sinon Windows a
                // déjà choisi : forcer un autre premier plan séparerait l'image et le clavier.
                let next = self.groups[g].tabs.active();
                if was_active && self.closing.take_if(|c| *c == w).is_some() && !self.groups[g].minimized {
                    self.select(g, next);
                } else {
                    let front = root_owner(win::foreground());
                    self.groups[g].tabs.activate(front);
                }
                self.groups[g].tries = 0;
                self.refresh(g);
                self.arm(g, Timer::Settle, SETTLE_MS);
            }
        }
    }

    fn ids(&self, w: Win) -> (u32, u32) {
        let live = w.owner_ids();
        if live.0 != 0 {
            return live;
        }
        let pid = self.journal.entries.iter().find(|e| e.win == w).map_or(0, |e| e.pid);
        self.hooks.keys().copied().find(|k| k.0 == pid).unwrap_or((pid, 0))
    }

    fn dissolve(&mut self, g: usize) {
        for w in self.groups[g].tabs.items().to_vec() {
            self.leave(w);
        }
    }

    /// Écarte les fenêtres mortes ou cachées par leur application.
    fn sweep(&mut self) {
        let gone: Vec<Win> =
            self.groups.iter().flat_map(|g| g.tabs.items()).copied().filter(|w| !w.visible()).collect();
        gone.into_iter().for_each(|w| self.leave(w));
    }

    // --- Placement ---------------------------------------------------------------------------

    fn select(&mut self, g: usize, w: Win) {
        let before = self.groups[g].tabs.active();
        let gr = &mut self.groups[g];
        let frame = gr.frame;
        if gr.tabs.activate(w) || win::foreground() != w {
            self.pending = Some((w, Instant::now()));
        }
        if gr.minimized || w.minimized() {
            w.unminimize();
        } else if !self.rigid.contains(&w) && w.visible_rect() != Some(frame) {
            w.place(frame, ZOrder::Keep);
        }
        if !w.activate() && win::foreground() != w {
            // Windows réserve le premier plan au programme que l'utilisateur vient d'utiliser. En cas
            // de refus, la barre ne doit pas annoncer un onglet qui n'est pas affiché.
            self.pending = None;
            self.groups[g].tabs.activate(before);
        }
        self.refresh(g);
    }

    fn step(&mut self, s: Step) {
        let front = root_owner(win::foreground());
        if let Some(g) = self.group_of(front) {
            let next = self.groups[g].tabs.neighbour(s);
            self.select(g, next);
        }
    }

    /// Pose toutes les fenêtres du groupe sur son cadre, sous la barre.
    fn align(&mut self, g: usize) {
        let gr = &mut self.groups[g];
        let (frame, active, max) = (gr.frame, gr.tabs.active(), gr.maximized);
        if gr.minimized {
            return;
        }
        if active.zoomed() && max.is_none() {
            gr.unzooming = Some(active);
        }
        let gr = &self.groups[g];
        for &w in gr.tabs.items() {
            if w.hung() {
                continue;
            }
            // Les bordures ne sont justes qu'une fois l'état normal atteint : `verify` placera ensuite.
            if w.minimized() || (w.zoomed() && (max.is_none() || gr.unzooming == Some(w))) {
                w.unminimize();
                continue;
            }
            let target = if self.rigid.contains(&w) {
                let Some(v) = w.visible_rect() else { continue };
                Rect::new(frame.l, frame.t, frame.l + v.w(), frame.t + v.h())
            } else {
                frame
            };
            if w.visible_rect() != Some(target) {
                w.place(target, if w == active { ZOrder::Keep } else { ZOrder::Below(gr.bar) });
            }
        }
        self.refresh(g);
    }

    /// Réagit à un déplacement de la fenêtre active : la barre et les autres fenêtres suivent.
    fn follow(&mut self, g: usize) {
        let active = self.groups[g].tabs.active();
        if active.minimized() || self.groups[g].minimized {
            return;
        }
        let Some(v) = active.visible_rect() else { return };
        let full = active.fullscreen();
        if full != self.groups[g].fullscreen {
            self.groups[g].fullscreen = full;
            self.show_bar(g, !full);
        }
        if full {
            return;
        }
        if self.still_unzooming(g, active) {
            return;
        }
        let owner = self.groups[g].maximized.and_then(|m| m.owner);
        if active.zoomed() != (owner == Some(active)) {
            return self.settle(g);
        }
        let rigid = self.rigid.contains(&active);
        let gr = &mut self.groups[g];
        let old = gr.frame;
        // Agrandie, la fenêtre passe par des positions transitoires et peut déborder d'un pixel
        // (Firefox) : seul `settle` décide alors du cadre.
        let still =
            (gr.settling && !gr.interactive) || owner == Some(active) || (gr.maximized.is_some() && v.close_to(old, 1));
        gr.frame = if still {
            old
        } else if rigid {
            old.offset(v.l - old.l, v.t - old.t)
        } else {
            v
        };
        let (now, bar, resized) = (gr.frame, gr.bar, (gr.frame.w(), gr.frame.h()) != (old.w(), old.h()));
        if now != old {
            if resized && gr.interactive {
                if !mem::replace(&mut gr.following, true) {
                    self.arm(g, Timer::Follow, FOLLOW_MS);
                }
            } else {
                for &w in self.groups[g].tabs.items() {
                    if w != active && !w.hung() && !self.rigid.contains(&w) {
                        w.place(now, ZOrder::Below(bar));
                    }
                }
            }
            self.refresh(g);
        }
        if !self.groups[g].interactive && !self.groups[g].settling {
            self.arm(g, Timer::Settle, SETTLE_MS);
        }
    }

    fn still_unzooming(&mut self, g: usize, w: Win) -> bool {
        let waiting = self.groups[g].unzooming == Some(w);
        if waiting && !w.zoomed() {
            self.groups[g].unzooming = None;
        }
        waiting && w.zoomed()
    }

    /// Fin d'un mouvement : agrandissement, place pour la barre, alignement.
    fn settle(&mut self, g: usize) {
        let gr = &self.groups[g];
        let active = gr.tabs.active();
        if gr.minimized || gr.interactive || active.minimized() || active.fullscreen() {
            return;
        }
        if self.still_unzooming(g, active) {
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        let gr = &self.groups[g];
        let Some(v) = active.visible_rect() else { return };
        let m = Monitor::at_rect(v);
        let (bar, zoomed) = (scale(BAR, m.dpi), active.zoomed());
        let full = filled(m.work, bar);
        let mut leaving = None;
        let (maximized, frame) = match gr.maximized {
            None if zoomed => {
                let owner = Some(active).filter(|w| !self.stubborn.contains(w));
                if owner.is_none() {
                    leaving = Some(active);
                    active.unminimize();
                }
                (Some(Maximized { owner, before: gr.frame }), full)
            }
            // Un autre onglet est agrandi alors que le groupe l'est déjà : le bouton sert à revenir.
            Some(x) if zoomed && x.owner != Some(active) => (None, x.before),
            Some(x) if zoomed => (Some(x), full),
            // Seul l'onglet agrandi sait revenir en arrière ; un autre onglet, simplement étiré, reste étiré.
            Some(x) if x.owner != Some(active) && v.close_to(full, 1) => (Some(x), full),
            _ if self.rigid.contains(&active) => (None, gr.frame),
            _ if gr.settling => (None, gr.frame),
            _ => (None, fit_below_bar(v, m.work, bar)),
        };
        let gr = &mut self.groups[g];
        gr.unzooming = leaving;
        gr.maximized = maximized;
        if mem::replace(&mut gr.frame, frame) != frame {
            gr.tries = 0;
        }
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    /// Contrôle une fois le résultat : certaines applications refusent une taille ou réagissent au DPI.
    fn verify(&mut self, g: usize) {
        self.sweep();
        let Some(gr) = self.groups.get_mut(g) else { return };
        gr.settling = false;
        if gr.minimized || gr.interactive || gr.fullscreen {
            return;
        }
        // Le premier plan réel fait foi si une annonce s'est perdue.
        let front = root_owner(win::foreground());
        if gr.tabs.activate(front) {
            self.pending = None;
        }
        let frame = gr.frame;
        let off: Vec<(Win, Rect)> = gr
            .tabs
            .items()
            .iter()
            .filter(|w| !self.rigid.contains(w) && !w.hung())
            .filter_map(|&w| w.visible_rect().filter(|v| !v.close_to(frame, 1)).map(|v| (w, v)))
            .collect();
        if let Some(m) = gr.maximized.as_mut()
            && let Some(w) = m.owner.take_if(|o| off.iter().any(|x| x.0 == *o))
        {
            self.stubborn.push(w);
            gr.unzooming = Some(w);
            w.unminimize();
            return self.arm(g, Timer::Verify, SETTLE_MS);
        }
        if off.is_empty() {
            gr.tries = 0;
            self.refresh(g);
            return self.stack_heir(g);
        }
        gr.tries += 1;
        // (À deux pixels près : Windows arrondit la place des applications qui ignorent le DPI.)
        // Au bon endroit mais à une autre taille : l'application a répondu, et refusé la taille.
        // Inutile de patienter comme pour une application lente.
        let answered = off.iter().all(|(_, v)| (v.l - frame.l).abs() <= 2 && (v.t - frame.t).abs() <= 2);
        if answered && (2..4).contains(&gr.tries) {
            gr.tries = 4;
        }
        let tries = gr.tries;
        match tries {
            // Une application lente (Calculatrice en veille) a besoin de plus d'une demi-seconde.
            1..=3 => {}
            // Une taille minimale plus grande que le cadre : tout le groupe s'y adapte.
            4 if gr.maximized.is_none() => {
                let w = off.iter().map(|o| o.1.w()).fold(frame.w(), i32::max);
                let h = off.iter().map(|o| o.1.h()).fold(frame.h(), i32::max);
                gr.frame = Rect::new(frame.l, frame.t, frame.l + w, frame.t + h);
            }
            // Taille plafonnée par l'application : on n'insiste plus.
            5.. if gr.maximized.is_none() => {
                self.rigid.extend(off.iter().map(|o| o.0));
                return self.refresh(g);
            }
            6.. => {
                gr.unzooming = None;
                return self.refresh(g);
            }
            _ => {}
        }
        self.align(g);
        self.arm(g, Timer::Verify, SETTLE_MS << if answered { 1 } else { tries.min(3) });
    }

    // --- Barre -------------------------------------------------------------------------------

    fn show_bar(&mut self, g: usize, shown: bool) {
        self.groups[g].bar_shown = shown;
        let bar = self.groups[g].bar;
        if shown {
            self.refresh(g);
        }
        // SAFETY: fenêtre de ce fil.
        unsafe { ShowWindow(bar.hwnd(), if shown { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        if shown {
            self.refresh(g);
        }
    }

    /// Replace la barre juste derrière la fenêtre active et la redessine si sa taille a changé.
    fn refresh(&mut self, g: usize) {
        let gr = &self.groups[g];
        if !gr.bar_shown {
            return;
        }
        let active = gr.tabs.active();
        let mut under = gr.frame;
        if self.rigid.contains(&active)
            && let Some(v) = active.visible_rect()
        {
            under = v;
        }
        let dpi = gr.monitor().dpi;
        let r = Rect::new(under.l, under.t - scale(BAR, dpi), under.r, under.t + scale(TUCK, dpi));
        let resized = gr.canvas.as_ref().is_none_or(|c| (c.w, c.h) != (r.w(), r.h()));
        gr.bar.place_own(r, ZOrder::Below(active));
        if resized {
            self.groups[g].canvas = Some(Canvas::new(r.w(), r.h(), dpi));
        }
        self.render(g);
    }

    /// Garde l'onglet voisin juste sous l'actif : si l'application active disparaît, Windows le
    /// choisit de lui-même, sans qu'on ait à lui demander le premier plan.
    fn stack_heir(&self, g: usize) {
        let gr = &self.groups[g];
        if let Some(w) = gr.tabs.heir().filter(|w| gr.bar_shown && !w.minimized()) {
            w.stack_below(gr.bar);
        }
    }

    fn render(&mut self, g: usize) {
        let th = self.theme;
        let gr = &mut self.groups[g];
        let (strip, dpi) = gr.strip();
        let s = |v| scale(v, dpi);
        let square = gr.maximized.is_some();
        let Some(c) = gr.canvas.as_mut() else { return };
        self.stats.renders += 1;
        let whole = Rect::new(0, 0, c.w, c.h);
        c.fill(whole, 0, 0, if gr.drop_hint { th.accent } else { th.bar });
        let rects = tab_rects(gr.tabs.len(), strip, dpi);
        let active = gr.tabs.active_index();
        for (i, (r, w)) in rects.iter().zip(gr.tabs.items()).enumerate() {
            let hover = matches!(gr.hover, Some(Hit::Tab(h) | Hit::Close(h)) if h == i);
            if i == active {
                c.fill(Rect::new(r.l, r.t + s(5), r.r, c.h), s(8), 0, th.tab);
            } else if hover {
                c.fill(Rect::new(r.l + s(2), r.t + s(6), r.r - s(2), r.b - s(3)), s(6), s(6), th.hover);
            } else if i + 1 != active {
                c.fill(Rect::new(r.r - 1, r.t + s(12), r.r, r.b - s(9)), 0, 0, th.line);
            }
            let Some(look) = self.looks.get(w) else { continue };
            let mid = r.t + s(5) + (r.h() - s(5)) / 2;
            c.icon(look.icon, r.l + s(12), mid - s(8), s(16));
            let cross = r.w() > s(80) && (hover || i == active);
            let end = if cross { r.r - s(28) } else { r.r - s(8) };
            let ink = if i == active { th.text } else { th.dim };
            c.text(&look.title, Rect::new(r.l + s(36), r.t + s(5), end, r.b), Face::Text, Align::Left, ink);
            if cross {
                let x = Rect::new(r.r - s(26), mid - s(10), r.r - s(6), mid + s(10));
                if gr.hover == Some(Hit::Close(i)) {
                    c.fill(x, s(4), s(4), th.line);
                }
                c.text("\u{e711}", x, Face::Symbol, Align::Center, ink);
            }
        }
        let end = rects.last().map_or(0, |r| r.r);
        let plus = Rect::new(end + s(6), s(8), end + s(32), s(33));
        if gr.hover == Some(Hit::Plus) {
            c.fill(plus, s(5), s(5), th.hover);
        }
        c.text("\u{e710}", plus, Face::Symbol, Align::Center, th.dim);
        c.present(gr.bar, whole, if square { 0 } else { s(8) }, 0);
    }

    fn on_bar(&mut self, m: u32, bar: Win, x: i32, y: i32) -> Option<Menu> {
        let g = self.groups.iter().position(|g| g.bar == bar)?;
        let hit = self.groups[g].hit(x, y);
        let gid = self.groups[g].id;
        let tab = |i: usize| self.groups[g].tabs.items()[i];
        match (m, hit) {
            (WM_MOUSEMOVE | WM_MOUSELEAVE, _) => {
                let hover = if m == WM_MOUSELEAVE { None } else { hit };
                if self.groups[g].hover.is_none() && hover.is_some() {
                    let size = mem::size_of::<TRACKMOUSEEVENT>() as u32;
                    let mut t =
                        TRACKMOUSEEVENT { cbSize: size, dwFlags: TME_LEAVE, hwndTrack: bar.hwnd(), dwHoverTime: 0 };
                    // SAFETY: structure complète, fenêtre de ce fil.
                    unsafe { TrackMouseEvent(&mut t) };
                }
                if self.groups[g].hover != hover {
                    self.groups[g].hover = hover;
                    self.render(g);
                }
            }
            (WM_LBUTTONDOWN, Some(Hit::Close(i))) => {
                let w = tab(i);
                self.closing = Some(w);
                w.request_close();
            }
            (WM_LBUTTONDOWN, Some(Hit::Plus)) => self.open_picker(Some(gid)),
            (WM_LBUTTONDOWN, Some(h)) => {
                let (cx, cy) = win::cursor();
                self.drag = Some(if let Hit::Tab(i) = h {
                    let win = tab(i);
                    self.select(g, win);
                    Drag::Tab { gid, win, x: cx, y: cy }
                } else {
                    let active = self.groups[g].tabs.active();
                    self.select(g, active);
                    Drag::Group { gid, x: cx, y: cy, from: self.groups[g].frame }
                });
                // SAFETY: fenêtre de ce fil ; elle reçoit la souris jusqu'au relâchement.
                unsafe { SetCapture(self.control.hwnd()) };
            }
            (WM_MBUTTONUP, Some(Hit::Tab(i) | Hit::Close(i))) => tab(i).request_close(),
            (WM_RBUTTONUP, Some(Hit::Tab(i) | Hit::Close(i))) => return Some(Menu::Tab(gid, tab(i))),
            (WM_RBUTTONUP, _) => return Some(Menu::Tab(gid, self.groups[g].tabs.active())),
            _ => {}
        }
        None
    }

    fn bar_at(&self, x: i32, y: i32) -> Option<usize> {
        self.groups.iter().position(|g| g.bar_shown && g.bar.rect().is_some_and(|r| r.contains(x, y)))
    }

    fn hint(&mut self, target: Option<usize>) {
        for g in 0..self.groups.len() {
            if self.groups[g].drop_hint != (Some(g) == target) {
                self.groups[g].drop_hint = Some(g) == target;
                self.render(g);
            }
        }
    }

    fn on_captured(&mut self, m: u32) {
        let Some(drag) = self.drag else { return };
        let (cx, cy) = win::cursor();
        if m != WM_MOUSEMOVE {
            self.drag = None;
            // SAFETY: rend la souris ; sans effet si elle est déjà rendue.
            unsafe { ReleaseCapture() };
            self.hint(None);
            match drag {
                Drag::Torn { win, .. } => {
                    if let Some(g) = self.bar_at(cx, cy) {
                        self.join(g, win);
                    }
                }
                Drag::Group { gid, .. } => {
                    if let Some(g) = self.index(gid) {
                        self.groups[g].interactive = false;
                        self.settle(g);
                    }
                }
                Drag::Tab { .. } => {}
            }
            return;
        }
        match drag {
            Drag::Tab { gid, win, x, y } => {
                let Some(g) = self.index(gid) else { return };
                let (strip, dpi) = self.groups[g].strip();
                if (cy - y).abs() > scale(BAR, dpi) {
                    let frame = self.groups[g].frame;
                    let dx = (x - frame.l).clamp(0, frame.w() - 1);
                    self.leave(win);
                    win.activate();
                    self.drag = Some(Drag::Torn { win, dx, dy: scale(14, dpi) });
                    return self.on_captured(WM_MOUSEMOVE);
                }
                let local = cx - self.groups[g].frame.l;
                let rects = tab_rects(self.groups[g].tabs.len(), strip, dpi);
                if let Some(to) = rects.iter().position(|r| local >= r.l && local < r.r)
                    && (cx - x).abs() > scale(6, dpi)
                    && self.groups[g].tabs.reorder(win, to)
                {
                    self.render(g);
                }
            }
            Drag::Torn { win, dx, dy } => {
                if let Some(v) = win.visible_rect() {
                    win.place(Rect::new(0, 0, v.w(), v.h()).offset(cx - dx.min(v.w() - 1), cy - dy), ZOrder::Keep);
                }
                self.hint(self.bar_at(cx, cy));
            }
            Drag::Group { gid, x, y, from } => {
                let Some(g) = self.index(gid) else { return };
                if self.groups[g].maximized.is_none() && (cx, cy) != (x, y) {
                    self.groups[g].interactive = true;
                    self.groups[g].frame = from.offset(cx - x, cy - y);
                    self.align(g);
                }
            }
        }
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

    /// Une fenêtre choisie par Alt+Tab ou la barre des tâches reprend le cadre du groupe.
    fn follow_if_moved(&mut self, g: usize, w: Win) {
        let gr = &self.groups[g];
        if !gr.fullscreen && !self.rigid.contains(&w) && w.visible_rect() != Some(gr.frame) {
            self.align(g);
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
    }

    fn on_timer(&mut self, id: usize) {
        // SAFETY: minuterie posée par `arm` sur cette fenêtre.
        unsafe { KillTimer(self.control.hwnd(), id) };
        let Some(g) = self.index((id >> 2) as u32) else { return };
        match id & 3 {
            x if x == Timer::Settle as usize => self.settle(g),
            x if x == Timer::Verify as usize => self.verify(g),
            _ => {
                self.groups[g].following = false;
                self.align(g);
            }
        }
    }

    fn open_picker(&mut self, target: Option<u32>) {
        self.close_picker();
        let rows: Vec<Row> = win::applications()
            .into_iter()
            .filter(|&w| self.group_of(w).is_none())
            .map(|w| {
                let pid = w.owner_ids().0;
                let Look { title, icon } = self.look(w);
                let app = win::process_path(pid).map_or_else(|| "?".into(), |p| stem(&p).to_owned());
                Row { win: w, title, app, icon, allowed: !win::is_elevated(pid) }
            })
            .collect();
        let w = create_window("TabSpaceChoix", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        self.picker = Some(Picker::open(w, rows, target));
        // SAFETY: fenêtre de ce fil.
        unsafe { ShowWindow(w.hwnd(), SW_SHOWNOACTIVATE) };
        w.activate();
    }

    fn close_picker(&mut self) {
        if let Some(p) = self.picker.take() {
            // SAFETY: fenêtre créée par `open_picker`, détruite une seule fois.
            unsafe { DestroyWindow(p.win.hwnd()) };
        }
    }

    fn on_picker(&mut self, m: u32, w: usize, x: i32, y: i32) {
        let Some(p) = self.picker.as_mut() else { return };
        let out = match m {
            WM_MOUSEMOVE => {
                p.moved(x, y);
                Outcome::Stay
            }
            WM_MOUSEWHEEL => {
                p.wheel((w >> 16) as i16 as i32);
                Outcome::Stay
            }
            WM_LBUTTONUP => p.click(x, y),
            WM_KEYDOWN if w == VK_ESCAPE as usize => Outcome::Cancel,
            WM_KEYDOWN if w == VK_RETURN as usize => p.accept(),
            WM_ACTIVATE if w as u32 & 0xffff == WA_INACTIVE => Outcome::Cancel,
            _ => Outcome::Stay,
        };
        let target = p.target;
        match out {
            Outcome::Stay => {}
            Outcome::Cancel => self.close_picker(),
            Outcome::Done(wins) => {
                self.close_picker();
                match target {
                    Some(gid) => wins.into_iter().for_each(|w| {
                        if let Some(g) = self.index(gid) {
                            self.join(g, w);
                        }
                    }),
                    None => self.create(&wins),
                }
            }
        }
    }

    fn on_choice(&mut self, menu: Menu, choice: usize) {
        match (menu, choice) {
            (Menu::Tray, 1) => self.open_picker(None),
            (Menu::Tray, 9) => self.quit(),
            (Menu::Tab(gid, w), c) => {
                let Some(g) = self.index(gid) else { return };
                match c {
                    2 => self.detach(w),
                    3 => self.open_picker(Some(gid)),
                    4 => self.send_to_new_space(g),
                    5 => self.dissolve(g),
                    6 => w.request_close(),
                    _ => {
                        self.groups[g].tabs.active().activate();
                    }
                }
            }
            _ => {}
        }
    }

    fn detach(&mut self, w: Win) {
        if let Some(g) = self.group_of(w) {
            let frame = self.groups[g].frame;
            self.leave(w);
            if w.zoomed() {
                w.unminimize();
            }
            w.place(frame.offset(48, 48), ZOrder::Keep);
            w.activate();
        }
    }

    /// Crée un bureau virtuel et y place le groupe entier. Dépend des interfaces non documentées.
    fn send_to_new_space(&mut self, g: usize) {
        let wins = self.groups[g].tabs.items().to_vec();
        let Some(p) = Helper::prepare(&wins) else {
            self.spaces_ok = false;
            return;
        };
        self.journal.desktops.push(p.desktop);
        for (w, &from) in wins.iter().zip(&p.origins) {
            if let Some(e) = self.journal.entries.iter_mut().find(|e| e.win == *w && e.desktop == 0) {
                e.desktop = from;
            }
        }
        if self.journal.save(&journal_path()).is_ok() {
            let moves: Vec<(Win, u128)> = wins.iter().map(|&w| (w, p.desktop)).collect();
            self.spaces_ok = Helper::send(&moves);
        }
    }

    fn tray(&self, action: u32) {
        let mut d = NOTIFYICONDATAW {
            cbSize: mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.control.hwnd(),
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            // SAFETY: icône du système, jamais libérée.
            hIcon: unsafe { LoadIconW(ptr::null_mut(), IDI_APPLICATION) },
            ..Default::default()
        };
        for (to, c) in d.szTip.iter_mut().zip(wide("TabSpace (prototype)")) {
            *to = c;
        }
        // SAFETY: structure complète, texte terminé par zéro.
        unsafe { Shell_NotifyIconW(action, &d) };
    }

    fn quit(&mut self) {
        self.close_picker();
        for g in self.groups.drain(..) {
            // SAFETY: barre de ce fil, détruite une seule fois.
            unsafe { DestroyWindow(g.bar.hwnd()) };
        }
        recover(&self.journal);
        self.journal = Journal::default();
        // Un échec laisse un journal périmé ; le prochain lancement le rejouera sans danger.
        let _ = self.journal.save(&journal_path());
        self.tray(NIM_DELETE);
        // SAFETY: termine la boucle de messages.
        unsafe { PostQuitMessage(0) };
    }

    /// Ordres reçus d'un autre lancement du programme : `tabspace group 0x1234 0x5678`…
    fn command(&mut self, line: &str) {
        let mut words = line.split_whitespace();
        let verb = words.next().unwrap_or("");
        let rest: Vec<&str> = words.collect();
        let wins: Vec<Win> = rest.iter().filter_map(|s| s.parse().ok()).map(Win).collect();
        let first = wins.first().copied();
        match (verb, first) {
            ("group", _) => self.create(&wins),
            ("add", Some(to)) => {
                for &w in &wins[1..] {
                    if let Some(g) = self.group_of(to) {
                        self.join(g, w);
                    }
                }
            }
            ("select", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    self.select(g, w);
                }
            }
            ("detach", Some(w)) => self.detach(w),
            ("space", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    self.send_to_new_space(g);
                }
            }
            ("next", _) => self.step(Step::Next),
            ("prev", _) => self.step(Step::Previous),
            ("picker", _) => self.open_picker(None),
            ("dump", _) => drop(fs::write(line.trim_start_matches("dump ").trim(), self.dump())),
            ("quit", _) => self.quit(),
            _ => {}
        }
    }

    fn dump(&self) -> String {
        let mut s = String::new();
        let st = &self.stats;
        let _ = writeln!(
            s,
            "stats events={} renders={} hooks={} spaces_ok={}",
            st.events,
            st.renders,
            self.hooks.len(),
            self.spaces_ok
        );
        let ms: Vec<String> = st.switches.iter().map(|v| format!("{v:.2}")).collect();
        let _ = writeln!(s, "switches {}", ms.join(" "));
        for g in &self.groups {
            let f = g.frame;
            let _ = writeln!(
                s,
                "group {} bar={} shown={} max={} min={} full={} frame={},{},{},{} active={}",
                g.id,
                g.bar.0,
                g.bar_shown,
                g.maximized.is_some(),
                g.minimized,
                g.fullscreen,
                f.l,
                f.t,
                f.r,
                f.b,
                g.tabs.active().0
            );
            for w in g.tabs.items() {
                let v = w.visible_rect().unwrap_or_default();
                let _ = writeln!(s, "tab {} {},{},{},{} rigid={}", w.0, v.l, v.t, v.r, v.b, self.rigid.contains(w));
            }
        }
        s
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
