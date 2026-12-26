//! Banc d'essai : pilote de vraies fenêtres cobayes avec de vrais clics et contrôle le résultat.
//!
//! `banc <scénario>…`. S'arrête si quelqu'un bouge la souris.

use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};
use std::{env, fs, mem};
use tabspace::model::geom::{Rect, scale, tab_rects};
use tabspace::platform::window::{self as win, Monitor, Win, ZOrder};
use tabspace::recovery::journal::{Entry, Journal, Show, journal_path, state_dir};
use tabspace::spaces::Spaces;
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    LASTINPUTINFO, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEINPUT,
    SendInput, VK_CONTROL, VK_DOWN, VK_LEFT, VK_LWIN, VK_MENU, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, FindWindowW, GA_ROOT, GW_HWNDNEXT, GetAncestor, GetMessageW, GetWindow, HWND_NOTOPMOST,
    HWND_TOPMOST, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PostMessageW, SW_MAXIMIZE,
    SW_MINIMIZE, SW_RESTORE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetCursorPos, SetWindowPos, SetWindowsHookExW,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_CHAR, WindowFromPoint,
};

type Check = Result<(), String>;
type Scenario = (&'static str, fn() -> Check);

macro_rules! ensure {
    ($cond:expr, $($why:tt)+) => { if !$cond { return Err(format!($($why)+)); } };
}

mod comparer;
mod dragging;
mod fiabilite;
mod movement;

/// Processus du produit mesuré par `comparer`, dont les fenêtres peuvent aussi être cliquées.
static PRODUCT: AtomicU32 = AtomicU32::new(u32::MAX);

/// Saisies venues de l'utilisateur, et non du banc.
static HUMAN: AtomicU32 = AtomicU32::new(0);

/// Compte les saisies de l'utilisateur pendant les essais : un essai bousculé ne prouve rien.
fn watch_user() {
    unsafe extern "system" fn mouse(code: i32, w: usize, l: isize) -> isize {
        // SAFETY: pour WH_MOUSE_LL, `l` vise une MSLLHOOKSTRUCT pendant l'appel.
        unsafe {
            if code >= 0 && (*(l as *const MSLLHOOKSTRUCT)).flags & LLMHF_INJECTED == 0 {
                HUMAN.fetch_add(1, Ordering::Relaxed);
            }
            CallNextHookEx(std::ptr::null_mut(), code, w, l)
        }
    }
    unsafe extern "system" fn keyboard(code: i32, w: usize, l: isize) -> isize {
        // SAFETY: pour WH_KEYBOARD_LL, `l` vise une KBDLLHOOKSTRUCT pendant l'appel. Seul le compteur change :
        // les touches ne sont ni lues ni conservées.
        unsafe {
            if code >= 0 && (*(l as *const KBDLLHOOKSTRUCT)).flags & LLKHF_INJECTED == 0 {
                HUMAN.fetch_add(1, Ordering::Relaxed);
            }
            CallNextHookEx(std::ptr::null_mut(), code, w, l)
        }
    }
    spawn(|| {
        // SAFETY: crochets de ce fil, servis par sa boucle de messages et retirés avec le processus.
        unsafe {
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), std::ptr::null_mut(), 0);
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), std::ptr::null_mut(), 0);
            let mut m = MSG::default();
            while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {}
        }
    });
}

/// Attend un PC inutilisé : 6 s sans saisie, dans les 40 s. `BANC_CALME` et `BANC_PATIENCE` changent
/// ces deux durées, en secondes.
fn wait_idle() {
    let of = |name: &str, default: u32| env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default);
    let (calm, patience) = (of("BANC_CALME", 6), of("BANC_PATIENCE", 40));
    let t = Instant::now();
    while idle_ms() < calm * 1000 {
        if t.elapsed().as_secs() > u64::from(patience) {
            println!("NON LANCÉ : le PC est en cours d'utilisation");
            std::process::exit(3);
        }
        pause(300);
    }
}

fn exe(name: &str) -> PathBuf {
    env::current_exe().expect("chemin du banc").with_file_name(name)
}

fn pause(ms: u64) {
    sleep(Duration::from_millis(ms));
}

/// Attend qu'une condition devienne vraie, 2,5 s au plus.
fn until(mut f: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(2500) {
        if f() {
            return true;
        }
        pause(10);
    }
    f()
}

fn send(inputs: &[INPUT]) {
    // SAFETY: tableau valide, taille d'élément transmise.
    unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), mem::size_of::<INPUT>() as i32) };
}

fn button(flags: u32) {
    send(&[INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } },
    }]);
}

fn keys(codes: &[u16]) {
    if !codes.contains(&VK_LWIN) {
        only_ours(win::foreground(), "une touche");
    }
    let key = |vk: u16, up: u32| {
        let ext = if [VK_RIGHT, VK_LEFT, VK_DOWN, VK_UP, VK_LWIN].contains(&vk) { KEYEVENTF_EXTENDEDKEY } else { 0 };
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: ext | up, ..Default::default() } },
        }
    };
    let down = codes.iter().map(|&k| key(k, 0));
    let up = codes.iter().rev().map(|&k| key(k, KEYEVENTF_KEYUP));
    send(&down.chain(up).collect::<Vec<_>>());
}

/// Enfonce ou relâche une seule touche.
fn key_part(vk: u16, down: bool) {
    let ext = if [VK_RIGHT, VK_LEFT, VK_DOWN, VK_UP, VK_LWIN].contains(&vk) { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let up = if down { 0 } else { KEYEVENTF_KEYUP };
    send(&[INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: ext | up, ..Default::default() } },
    }]);
}

/// Refuse d'agir ailleurs que sur les fenêtres du banc : les vôtres ne reçoivent ni clic ni touche.
fn only_ours(w: Win, what: &str) {
    let class = w.class();
    if !class.starts_with("TabSpace") && w.owner_ids().0 != PRODUCT.load(Ordering::Relaxed) {
        println!("ARRÊT : {what} aurait touché une fenêtre « {class} » ({}) étrangère au banc", w.0);
        button(MOUSEEVENTF_LEFTUP);
        order("quit");
        fiabilite::remove_leftover_desktop();
        std::process::exit(4);
    }
}

fn press(x: i32, y: i32) {
    // SAFETY: appel sans pointeur.
    let under = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
    only_ours(Win::from_hwnd(under), "un clic");
    button(MOUSEEVENTF_LEFTDOWN);
}

fn move_to(x: i32, y: i32) {
    // SAFETY: appel sans pointeur.
    unsafe { SetCursorPos(x, y) };
    // Un vrai message de déplacement, même si la position n'a pas changé.
    button(0x0001);
}

fn click(x: i32, y: i32) {
    move_to(x, y);
    pause(15);
    press(x, y);
    button(MOUSEEVENTF_LEFTUP);
}

fn drag(from: (i32, i32), to: (i32, i32), steps: i32) {
    move_to(from.0, from.1);
    pause(20);
    press(from.0, from.1);
    pause(40);
    for i in 1..=steps {
        move_to(from.0 + (to.0 - from.0) * i / steps, from.1 + (to.1 - from.1) * i / steps);
        pause(8);
    }
    pause(60);
    button(MOUSEEVENTF_LEFTUP);
}

fn idle_ms() -> u32 {
    let mut i = LASTINPUTINFO { cbSize: mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY: structure complète.
    unsafe {
        GetLastInputInfo(&mut i);
        GetTickCount().wrapping_sub(i.dwTime)
    }
}

/// Fenêtre cobaye, fermée avec sa valeur.
struct Guinea {
    child: Child,
    win: Win,
    start: Rect,
    said: Receiver<String>,
}

impl Drop for Guinea {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Guinea {
    fn new(title: &str, r: (i32, i32, i32, i32), flags: &[&str]) -> Self {
        Self::with(&exe("cobaye.exe"), title, r, flags)
    }
    fn with(path: &std::path::Path, title: &str, r: (i32, i32, i32, i32), flags: &[&str]) -> Self {
        let pos = [r.0, r.1, r.2, r.3].map(|v| v.to_string());
        let mut child = Command::new(path)
            .arg(title)
            .args(pos)
            .args(flags)
            .stdout(Stdio::piped())
            .creation_flags(0x0800_0000)
            .spawn()
            .expect("cobaye.exe à côté de banc.exe");
        let mut out = BufReader::new(child.stdout.take().expect("sortie redirigée"));
        let mut line = String::new();
        out.read_line(&mut line).expect("identifiant de fenêtre");
        let win = Win(line.trim().parse().expect("identifiant entier"));
        until(|| win.visible());
        raise(win);
        pause(60);
        Self { child, win, start: win.rect().unwrap_or_default(), said: listen(out) }
    }
    fn heard(&self) -> Vec<String> {
        self.said.try_iter().collect()
    }
}

/// Passe une fenêtre du banc devant les autres. Lancée pendant que quelqu'un se sert d'une autre
/// application, elle s'ouvrirait derrière, et les clics seraient refusés.
fn raise(w: Win) {
    for z in [HWND_TOPMOST, HWND_NOTOPMOST] {
        // SAFETY: fenêtre de notre propre cobaye ; ni place ni taille modifiées.
        unsafe { SetWindowPos(w.hwnd(), z, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    }
}

fn listen(out: BufReader<ChildStdout>) -> Receiver<String> {
    let (tx, rx) = channel();
    spawn(move || out.lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
    rx
}

/// Prototype en cours d'exécution, quitté proprement avec sa valeur.
struct Proto(Child);

impl Drop for Proto {
    fn drop(&mut self) {
        // Déjà mort : l'ordre irait à l'instance suivante.
        if matches!(self.0.try_wait(), Ok(Some(_))) {
            return;
        }
        order("quit");
        if !until(|| matches!(self.0.try_wait(), Ok(Some(_)))) {
            let _ = self.0.kill();
        }
    }
}

impl Proto {
    /// Lancement à neuf : ni groupe mémorisé ni réglage d'un essai précédent.
    fn start() -> Self {
        for f in ["groupes.txt", "reglages.txt"] {
            let _ = fs::remove_file(state_dir().join(f));
        }
        Self::again()
    }
    /// Relance avec l'état laissé par l'essai en cours.
    fn again() -> Self {
        let p = Self(Command::new(exe("tabspace.exe")).spawn().expect("tabspace.exe à côté de banc.exe"));
        until(|| order("dump nul"));
        p
    }
}

fn order(line: &str) -> bool {
    Command::new(exe("tabspace.exe")).args(line.split(' ')).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

#[derive(Debug, Default, Clone)]
struct GroupView {
    bar: Option<Win>,
    shown: bool,
    max: bool,
    min: bool,
    frame: Rect,
    active: Option<Win>,
    tabs: Vec<(Win, Rect)>,
}

fn rect(s: &str) -> Rect {
    let n: Vec<i32> = s.split(',').filter_map(|v| v.parse().ok()).collect();
    if let [l, t, r, b] = n[..] { Rect::new(l, t, r, b) } else { Rect::default() }
}

fn dump() -> String {
    let p = state_dir().join("dump.txt");
    let _ = fs::create_dir_all(state_dir());
    // Un relevé d'avant ne doit pas passer pour le relevé demandé.
    let _ = fs::remove_file(&p);
    order(&format!("dump {}", p.display()));
    until(|| p.exists());
    fs::read_to_string(p).unwrap_or_default()
}

fn groups() -> Vec<GroupView> {
    let mut out: Vec<GroupView> = Vec::new();
    for l in dump().lines() {
        let get = |k: &str| l.split(' ').find_map(|w| w.strip_prefix(k)).unwrap_or("").to_owned();
        if l.starts_with("group") {
            out.push(GroupView {
                bar: get("bar=").parse().ok().map(Win),
                shown: get("shown=") == "true",
                max: get("max=") == "true",
                min: get("min=") == "true",
                frame: rect(&get("frame=")),
                active: get("active=").parse().ok().map(Win),
                tabs: Vec::new(),
            });
        } else if let (Some(rest), Some(g)) = (l.strip_prefix("tab "), out.last_mut()) {
            let mut w = rest.split(' ');
            if let (Some(h), Some(r)) = (w.next().and_then(|h| h.parse().ok()), w.next()) {
                g.tabs.push((Win(h), rect(r)));
            }
        }
    }
    out
}

impl GroupView {
    fn dpi(&self) -> u32 {
        Monitor::at_rect(self.frame).dpi
    }
    fn tab_point(&self, i: usize) -> (i32, i32) {
        let h = scale(36, self.dpi());
        let bar = Rect::new(self.frame.l, self.frame.t - h, self.frame.r, self.frame.t);
        let r = tab_rects(self.tabs.len(), bar, self.dpi())[i];
        (r.l + scale(50, self.dpi()).min(r.w() / 2), (r.t + r.b) / 2 + 2)
    }
    fn empty_point(&self) -> (i32, i32) {
        (self.frame.r - scale(20, self.dpi()), self.frame.t - scale(18, self.dpi()))
    }
    fn aligned(&self) -> bool {
        self.tabs.iter().all(|t| t.1.close_to(self.frame, 1))
    }
}

/// La barre touche le haut du cadre, sur toute sa largeur, dans l'écran.
fn bar_ok(g: &GroupView) -> Check {
    let r = g.bar.and_then(|b| b.rect()).ok_or("barre absente")?;
    let h = scale(36, g.dpi());
    ensure!(g.shown && g.bar.is_some_and(|b| b.visible()), "barre cachée");
    ensure!((r.l, r.t, r.r) == (g.frame.l, g.frame.t - h, g.frame.r), "barre {r:?} pour un cadre {:?}", g.frame);
    ensure!(r.t >= Monitor::at_rect(g.frame).work.t, "barre hors de l'écran : {r:?}");
    Ok(())
}

fn one() -> Result<GroupView, String> {
    groups().into_iter().next().ok_or_else(|| "aucun groupe".into())
}

/// Attend que le groupe soit stable et aligné.
fn steady() -> Result<GroupView, String> {
    pause(280);
    until(|| one().is_ok_and(|g| g.aligned()));
    let g = one()?;
    ensure!(g.aligned(), "fenêtres désalignées : {g:?}");
    bar_ok(&g)?;
    Ok(g)
}

struct Set {
    a: Guinea,
    b: Guinea,
    c: Guinea,
    // Quitté après les cobayes serait trop tard pour rendre leurs places : voir `trio`.
    proto: Proto,
}

fn trio() -> Result<Set, String> {
    let a = Guinea::new("Alpha", (150, 220, 800, 520), &[]);
    let b = Guinea::new("Beta", (420, 300, 620, 420), &["perso"]);
    let c = Guinea::new("Gamma", (90, 330, 700, 460), &[]);
    let proto = Proto::start();
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    steady()?;
    // Windows refuse souvent le premier plan à un groupe créé par commande. Un clic sur chaque onglet
    // rétablit la situation réelle, où l'utilisateur vient de cliquer dans le sélecteur.
    for (i, w) in [(2, c.win), (1, b.win), (0, a.win)] {
        let (x, y) = one()?.tab_point(i);
        click(x, y);
        ensure!(until(|| win::foreground() == w), "onglet {i} non activé au départ ({})", front());
    }
    steady()?;
    Ok(Set { a, b, c, proto })
}

fn group_and_click() -> Check {
    let s = trio()?;
    for i in [1, 2, 0, 2, 1] {
        let g = one()?;
        let (x, y) = g.tab_point(i);
        click(x, y);
        let want = g.tabs[i].0;
        ensure!(until(|| win::foreground() == want), "clic sur l'onglet {i} : mauvaise fenêtre active");
        let g = steady()?;
        ensure!(g.active == Some(want), "l'onglet {i} n'est pas marqué actif");
    }
    // L'utilisateur tape et clique dans l'application, pas dans la barre.
    s.b.heard();
    let f = one()?.frame;
    click((f.l + f.r) / 2, (f.t + f.b) / 2);
    keys(&[b'A'.into()]);
    keys(&[b'Z'.into()]);
    pause(150);
    let heard = s.b.heard();
    ensure!(heard.iter().filter(|l| l.starts_with("touche")).count() == 2, "touches reçues : {heard:?}");
    ensure!(heard.iter().any(|l| l.starts_with("clic")), "clic non reçu : {heard:?}");
    ensure!(s.a.heard().is_empty() && s.c.heard().is_empty(), "une autre fenêtre a reçu la saisie");
    Ok(())
}

fn move_and_resize() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    // Barre de titre de l'application active.
    drag((f.l + 300, f.t + 14), (f.l + 420, f.t + 74), 20);
    let g = steady()?;
    ensure!((g.frame.l, g.frame.t) == (f.l + 120, f.t + 60), "déplacement : {f:?} vers {:?}", g.frame);
    // Zone vide de la barre.
    let e = g.empty_point();
    drag(e, (e.0 - 100, e.1 - 40), 20);
    let g2 = steady()?;
    ensure!(g2.frame == g.frame.offset(-100, -40), "par la barre : {:?} vers {:?}", g.frame, g2.frame);
    // Coin bas droit.
    let c = (g2.frame.r - 1, g2.frame.b - 1);
    drag(c, (c.0 + 130, c.1 + 90), 20);
    let g3 = steady()?;
    ensure!((g3.frame.w() - g2.frame.w() - 130).abs() <= 2, "largeur {} puis {}", g2.frame.w(), g3.frame.w());
    drop(s);
    Ok(())
}

fn maximize_restore() -> Check {
    let s = trio()?;
    let before = one()?.frame;
    s.a.win.show_async(SW_MAXIMIZE);
    pause(500);
    let g = steady()?;
    let m = Monitor::at_rect(g.frame);
    ensure!(
        g.max && g.frame == Rect::new(m.work.l, m.work.t + scale(36, m.dpi), m.work.r, m.work.b),
        "agrandi : {g:?}"
    );
    let (x, y) = g.tab_point(2);
    click(x, y);
    ensure!(until(|| win::foreground() == s.c.win), "changement d'onglet une fois agrandi");
    ensure!(steady()?.max, "l'état agrandi est perdu en changeant d'onglet");
    order(&format!("select {}", s.a.win.0));
    pause(200);
    s.a.win.show_async(SW_RESTORE);
    pause(500);
    let g = steady()?;
    ensure!(!g.max && g.frame.close_to(before, 1), "restauré en {:?} au lieu de {before:?}", g.frame);
    Ok(())
}

/// Programme et classe au premier plan, pour distinguer un défaut d'une activité de l'utilisateur.
fn front() -> String {
    let w = win::foreground();
    let p = win::process_path(w.owner_ids().0).unwrap_or_default();
    format!("devant : {} {} {}", w.0, p.rsplit('\\').next().unwrap_or("?"), w.class())
}

fn minimize_restore() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    s.a.win.show_async(SW_MINIMIZE);
    ensure!(until(|| [&s.a, &s.b, &s.c].iter().all(|g| g.win.minimized())), "tout le groupe devait se réduire");
    ensure!(!one()?.shown && one()?.min, "la barre devait disparaître");
    // Retour par la barre des tâches, depuis une fenêtre étrangère, par chacun des onglets.
    let out = Guinea::new("Etrangere", (1000, 200, 420, 300), &[]);
    for g in [&s.b, &s.a, &s.c] {
        click(1200, 350);
        ensure!(until(|| win::foreground() == out.win), "fenêtre étrangère non activée");
        // Alt lève le verrou du premier plan, que la barre des tâches n'a pas à subir.
        keys(&[VK_MENU]);
        keys(&[VK_MENU]);
        g.win.show_async(SW_RESTORE);
        g.win.activate();
        let v = steady()?;
        ensure!(v.active == Some(g.win) && win::foreground() == g.win, "retour ({}) : {v:?}", front());
        ensure!(v.frame.close_to(f, 1) && v.tabs.iter().all(|t| !t.0.minimized()), "retour incomplet : {v:?}");
        ensure!(v.bar.is_some_and(|b| directly_below(b, g.win)), "la barre n'est pas derrière l'onglet rappelé");
        g.win.show_async(SW_MINIMIZE);
        ensure!(until(|| [&s.a, &s.b, &s.c].iter().all(|g| g.win.minimized())), "réduction suivante");
    }
    Ok(())
}

fn detach_and_rejoin() -> Check {
    let s = trio()?;
    let g = one()?;
    let p = g.tab_point(1);
    drag(p, (p.0 + 60, p.1 + 260), 30);
    pause(200);
    let g = steady()?;
    ensure!(g.tabs.len() == 2, "Beta devait quitter le groupe");
    let at = s.b.win.visible_rect().unwrap_or_default();
    ensure!(at.contains(p.0 + 60, p.1 + 262), "Beta n'a pas suivi le pointeur : {at:?}");
    // Une fenêtre quelconque déposée sur la barre rejoint le groupe.
    order(&format!("select {}", s.a.win.0));
    let e = g.empty_point();
    let c = Guinea::new("Delta", (1000, 560, 500, 300), &[]);
    drag((c.win.visible_rect().unwrap_or_default().l + 200, 574), e, 30);
    pause(250);
    let g = steady()?;
    ensure!(g.tabs.len() == 3 && g.active == Some(c.win), "Delta devait rejoindre le groupe : {g:?}");
    // Réordonner dans la barre.
    let (from, to) = (g.tab_point(2), g.tab_point(0));
    drag(from, (to.0 - 20, to.1), 20);
    let g = steady()?;
    ensure!(g.tabs[0].0 == c.win && g.active == Some(c.win), "réordonnancement : {g:?}");
    Ok(())
}

fn exit_restores() -> Check {
    let Set { a, b, c, proto } = trio()?;
    let z = Guinea::new("Zeta", (200, 260, 640, 420), &[]);
    z.win.show_async(SW_MAXIMIZE);
    pause(400);
    let zoomed = z.win.rect();
    order(&format!("group {} {}", z.win.0, a.win.0));
    pause(300);
    drop(proto);
    pause(700);
    for (n, g) in [("Alpha", &a), ("Beta", &b), ("Gamma", &c)] {
        ensure!(g.win.rect() == Some(g.start), "{n} en {:?} au lieu de {:?}", g.win.rect(), g.start);
    }
    ensure!(z.win.rect() == zoomed, "Zeta agrandie modifiée");
    ensure!(!journal_path().exists(), "journal non supprimé");
    Ok(())
}

fn crash_recovers() -> Check {
    let mut s = trio()?;
    // Agrandi et sur l'autre taille : le pire moment pour mourir.
    s.a.win.show_async(SW_MAXIMIZE);
    pause(600);
    s.proto.0.kill().map_err(|e| e.to_string())?;
    let t = Instant::now();
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start) && !g.win.zoomed());
    ensure!(until(back), "Alpha {:?}/{:?} Beta {:?}/{:?}", s.a.win.rect(), s.a.start, s.b.win.rect(), s.b.start);
    println!("    gardien : fenêtres rendues en {} ms", t.elapsed().as_millis());
    ensure!(until(|| !journal_path().exists()), "journal non supprimé");
    Ok(())
}

/// Le prototype ET son gardien sont tués : seul le journal reste.
fn double_crash_recovers() -> Check {
    // SAFETY: banc à un seul fil actif à cet instant ; lu par le TabSpace lancé ensuite.
    unsafe { env::set_var("TABSPACE_PANNE", "sans-gardien") };
    let s = trio();
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_PANNE") };
    let mut s = s?;
    s.proto.0.kill().map_err(|e| e.to_string())?;
    pause(500);
    ensure!(Journal::load(&journal_path()).is_some_and(|j| j.entries.len() == 3), "journal incomplet");
    ensure!([&s.a, &s.b, &s.c].iter().all(|g| g.win.visible()), "une fenêtre a disparu");
    s.proto = Proto::start();
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start));
    ensure!(until(back), "non rendues au redémarrage");
    Ok(())
}

fn app_dies() -> Check {
    let mut s = trio()?;
    let f = one()?.frame;
    click((f.l + f.r) / 2, (f.t + f.b) / 2);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha n'a pas le clavier");
    pause(200);
    let _ = s.a.child.kill();
    let _ = s.a.child.wait();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "l'onglet mort est resté");
    let g = steady()?;
    ensure!(g.active == Some(win::foreground()), "image et clavier séparés ({}) : {g:?}", front());
    ensure!(g.bar.is_some_and(|b| directly_below(b, win::foreground())), "la barre n'est pas derrière l'actif");
    let _ = s.b.child.kill();
    ensure!(until(|| groups().is_empty()), "le groupe devait disparaître");
    ensure!(s.c.win.visible(), "Gamma a disparu");
    Ok(())
}

/// Une fenêtre étrangère recouvre le groupe ; un clic dans l'onglet visible remonte aussi la barre.
fn covered() -> Check {
    let s = trio()?;
    let out = Guinea::new("Etrangere", (500, 150, 700, 300), &[]);
    let mut late = 0;
    for i in 0..12 {
        click(1000, 300);
        ensure!(until(|| win::foreground() == out.win), "fenêtre étrangère non activée");
        pause(150);
        let g = one()?;
        click(g.frame.l + 60, g.frame.b - 60);
        ensure!(until(|| win::foreground() == s.a.win), "clic {i} : Alpha n'a pas le clavier");
        let bar = g.bar.ok_or("barre absente")?;
        ensure!(until(|| directly_below(bar, s.a.win)), "clic {i} : barre restée derrière une autre fenêtre");
        pause(200);
        late += i32::from(!directly_below(bar, s.a.win));
    }
    ensure!(late == 0, "barre repassée derrière {late} fois sur 12");
    Ok(())
}

/// Vrai si `low` suit `high` dans l'empilement, en ignorant les fenêtres invisibles.
fn directly_below(low: Win, high: Win) -> bool {
    let mut h = high.hwnd();
    loop {
        // SAFETY: parcours en lecture seule ; null à la fin.
        h = unsafe { GetWindow(h, GW_HWNDNEXT) };
        if h.is_null() || Win::from_hwnd(h) == low {
            return !h.is_null();
        }
        if Win::from_hwnd(h).visible() {
            return false;
        }
    }
}

/// Fermeture normale, par la croix de l'onglet puis par l'application elle-même.
fn closing() -> Check {
    let s = trio()?;
    let g = one()?;
    let (x, y) = g.tab_point(0);
    let right = tab_rects(3, Rect::new(g.frame.l, 0, g.frame.r, 45), g.dpi())[0].r;
    move_to(x, y);
    pause(60);
    click(right - scale(16, g.dpi()), y);
    ensure!(until(|| !s.a.win.exists()), "la croix n'a pas fermé Alpha");
    let g = steady()?;
    ensure!(g.active == Some(s.b.win) && win::foreground() == s.b.win, "Beta devait suivre : {g:?}");
    let d = Guinea::new("Delta", (700, 500, 500, 320), &[]);
    order(&format!("add {} {}", s.b.win.0, d.win.0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "ajout de Delta");
    order(&format!("select {}", s.b.win.0));
    steady()?;
    s.b.win.request_close();
    ensure!(until(|| !s.b.win.exists()), "Beta devait se fermer");
    let g = steady()?;
    ensure!(g.active == Some(win::foreground()), "image et clavier séparés ({}) : {g:?}", front());
    Ok(())
}

fn awkward_windows() -> Check {
    let big = Guinea::new("Grande", (120, 200, 900, 620), &["min=900x620"]);
    let small = Guinea::new("Petite", (300, 300, 500, 360), &[]);
    let fixed = Guinea::new("Fixe", (500, 340, 420, 300), &["fixe"]);
    let old = Guinea::new("Ancienne", (200, 260, 600, 400), &["ancien"]);
    let _p = Proto::start();
    order(&format!("group {} {} {} {}", small.win.0, big.win.0, fixed.win.0, old.win.0));
    pause(1100);
    let g = one()?;
    let get = |w: Win| g.tabs.iter().find(|t| t.0 == w).map(|t| t.1).unwrap_or_default();
    ensure!(get(big.win).close_to(g.frame, 1) && get(small.win).close_to(g.frame, 1), "taille minimale : {g:?}");
    ensure!(get(old.win).close_to(g.frame, 2), "ancienne application (DPI) : {g:?}");
    let f = get(fixed.win);
    ensure!((f.l, f.t) == (g.frame.l, g.frame.t) && f.w() < g.frame.w(), "fenêtre fixe : {f:?}");
    let i = g.tabs.iter().position(|t| t.0 == fixed.win).ok_or("onglet fixe absent")?;
    let (x, y) = g.tab_point(i);
    click(x, y);
    ensure!(until(|| win::foreground() == fixed.win), "clic sans effet sur la fenêtre fixe");
    pause(400);
    let bar = one()?.bar.and_then(|b| b.rect()).unwrap_or_default();
    ensure!(bar.w() == f.w(), "la barre devait suivre la fenêtre fixe : {bar:?} {f:?}");
    order(&format!("select {}", small.win.0));
    pause(400);
    ensure!(one()?.frame == g.frame, "le cadre a changé en passant par la fenêtre fixe");
    Ok(())
}

fn monitors() -> Check {
    let s = trio()?;
    let mut seen = Vec::new();
    // Every screen really connected, then back to the first one.
    let all = Monitor::all();
    for r in all.iter().chain(&all[..1]) {
        let m = Monitor::at_rect(*r);
        let (x, y) = (m.work.l + 200, m.work.t + 200);
        let f = one()?.frame;
        // Par la barre de titre, comme à la main : traverse la frontière entre densités.
        drag((f.l + 300, f.t + 14), (x + 300, y + 14), 40);
        pause(500);
        let g = steady()?;
        ensure!(Monitor::at_rect(g.frame) == m, "écran attendu {m:?}, cadre {:?}", g.frame);
        let (cx, cy) = g.tab_point(2);
        click(cx, cy);
        ensure!(until(|| win::foreground() == s.c.win), "clic sur l'écran {x},{y}");
        let (cx, cy) = g.tab_point(0);
        click(cx, cy);
        steady()?;
        seen.push(format!("{} x {} à {} ppp", m.full.w(), m.full.h(), m.dpi));
    }
    println!("    écrans : {}", seen.join(" ; "));
    Ok(())
}

fn rapid() -> Check {
    let s = trio()?;
    let g = one()?;
    for i in 0..60 {
        let (x, y) = g.tab_point(i % 3);
        click(x, y);
    }
    let last = g.tabs[59 % 3].0;
    ensure!(until(|| win::foreground() == last), "dernier clic non suivi");
    let g = steady()?;
    ensure!(g.active == Some(last), "onglet actif incohérent");
    for _ in 0..30 {
        keys(&[VK_CONTROL, VK_MENU, VK_RIGHT]);
        pause(12);
    }
    pause(200);
    let g = steady()?;
    ensure!(Some(win::foreground()) == g.active, "raccourcis : état et premier plan divergent");
    drop(s);
    Ok(())
}

fn latency() -> Check {
    let s = trio()?;
    let g = one()?;
    let mut ms = Vec::new();
    for i in 0..60 {
        let want = g.tabs[(i + 1) % 3].0;
        let (x, y) = g.tab_point((i + 1) % 3);
        move_to(x, y);
        pause(70);
        only_ours(g.bar.ok_or("barre absente")?, "un clic");
        let t = Instant::now();
        press(x, y);
        while win::foreground() != want && t.elapsed().as_millis() < 1000 {
            std::hint::spin_loop();
        }
        ms.push(t.elapsed().as_secs_f64() * 1000.0);
        button(MOUSEEVENTF_LEFTUP);
    }
    ms.sort_by(f64::total_cmp);
    println!("    clic vers fenêtre active : médiane {:.1} ms, 95 % {:.1} ms, max {:.1} ms", ms[30], ms[56], ms[59]);
    // Redimensionnement vif : retard de la barre et des fenêtres du dessous.
    let f = g.frame;
    let (mut late, mut n, mut worst) = (0.0, 0, 0);
    move_to(f.r - 1, f.b - 1);
    pause(60);
    press(f.r - 1, f.b - 1);
    pause(60);
    for i in 0..100 {
        let d = if i < 50 { i * 6 } else { (100 - i) * 6 };
        move_to(f.r - 1 + d, f.b - 1 + d / 2);
        let t = Instant::now();
        let bar = g.bar.ok_or("barre absente")?;
        let edge = |w: Win| w.visible_rect().map_or(0, |r| r.r);
        while (edge(win::foreground()) != f.r + d || edge(bar) != f.r + d) && t.elapsed().as_millis() < 100 {
            std::hint::spin_loop();
        }
        late += t.elapsed().as_secs_f64() * 1000.0;
        n += 1;
        worst = worst.max((edge(g.tabs[1].0) - edge(g.tabs[2].0)).abs());
        pause(8);
    }
    button(MOUSEEVENTF_LEFTUP);
    println!(
        "    redimensionnement : barre à jour en {:.1} ms en moyenne sur {n} pas, écart max entre fenêtres cachées {worst} px",
        late / f64::from(n)
    );
    steady()?;
    drop(s);
    Ok(())
}

/// Un groupe par bureau virtuel, avec bascule par le raccourci natif.
fn spaces() -> Check {
    let sp = Spaces::open();
    ensure!(sp.can_move(), "interfaces internes absentes : fonction indisponible sur cette version");
    let (n, home) = (sp.count(), sp.current());
    {
        let s = trio()?;
        let d = Guinea::new("Delta", (300, 300, 640, 420), &[]);
        let e = Guinea::new("Epsilon", (340, 340, 640, 420), &[]);
        order(&format!("group {} {}", d.win.0, e.win.0));
        pause(500);
        order(&format!("space {}", d.win.0));
        ensure!(until(|| d.win.cloaked() && e.win.cloaked()), "le groupe n'a pas changé de bureau");
        ensure!(until(|| groups().get(1).is_some_and(|g| !g.shown)), "sa barre devait disparaître avec lui");
        ensure!(!s.a.win.cloaked() && one()?.shown, "le premier groupe devait rester");
        // D'autres bureaux peuvent exister entre les deux : on avance un par un.
        let hop = |key: u16, there: &dyn Fn() -> bool| {
            (0..8).any(|_| {
                keys(&[VK_LWIN, VK_CONTROL, key]);
                let t = Instant::now();
                while !there() && t.elapsed().as_millis() < 700 {
                    pause(5);
                }
                there()
            })
        };
        ensure!(hop(VK_RIGHT, &|| !d.win.cloaked() && s.a.win.cloaked()), "bascule vers le nouveau bureau");
        ensure!(until(|| groups().get(1).is_some_and(|g| g.shown) && !groups()[0].shown), "barres après bascule");
        pause(700);
        let g = groups().get(1).cloned().ok_or("groupe perdu")?;
        ensure!(g.tabs.len() == 2 && g.aligned(), "groupe du second bureau : {g:?}");
        bar_ok(&g)?;
        let (x, y) = g.tab_point(1);
        click(x, y);
        ensure!(until(|| win::foreground() == e.win), "onglets inactifs sur le second bureau");
        ensure!(hop(VK_LEFT, &|| d.win.cloaked() && !s.a.win.cloaked()), "retour au premier bureau");
        pause(700);
        steady()?;
        drop(s.proto);
        pause(900);
        ensure!(!d.win.cloaked() && d.win.rect() == Some(d.start), "Delta non rendue : {:?}", d.win.rect());
    }
    ensure!(sp.count() == n && sp.current() == home, "bureaux avant {n:?}, après {:?}", sp.count());
    Ok(())
}

/// Parcours complet sur des applications réelles, lancées exprès et passées par identifiant.
fn real_apps() -> Check {
    let wins: Vec<Win> = env::args().skip(2).filter_map(|a| a.parse().ok()).map(Win).collect();
    let name = |w: Win| {
        let p = win::process_path(w.owner_ids().0).unwrap_or_default();
        p.rsplit('\\').next().unwrap_or("?").to_owned()
    };
    let start: Vec<(Win, Option<Rect>)> = wins.iter().map(|&w| (w, w.rect())).collect();
    let wrong = std::cell::RefCell::new(Vec::<String>::new());
    let note = |s: String| wrong.borrow_mut().push(s);
    let check = |step: &str| {
        pause(900);
        let Ok(g) = one() else { return note(format!("{step} : groupe perdu")) };
        for t in g.tabs.iter().filter(|t| !t.1.close_to(g.frame, 1)) {
            note(format!("{step} : {} en {:?} au lieu de {:?}", name(t.0), t.1, g.frame));
        }
        if let Err(e) = bar_ok(&g) {
            note(format!("{step} : {e}"));
        }
    };
    let p = Proto::start();
    order(&format!("group {}", wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")));
    check("groupe");
    let click_all = |when: &str| {
        let g = one()?;
        for (i, t) in g.tabs.iter().enumerate() {
            let (x, y) = g.tab_point(i);
            click(x, y);
            let began = Instant::now();
            ensure!(until(|| win::foreground() == t.0), "{when} : clic sans effet sur {}", name(t.0));
            println!("    {when} {:<26} {:>3} ms", name(t.0), began.elapsed().as_millis());
            pause(150);
        }
        Ok(())
    };
    click_all("normal")?;
    check("onglets");
    let e = one()?.empty_point();
    drag(e, (e.0 + 60, e.1 + 30), 20);
    check("déplacé");
    for &w in &wins {
        order(&format!("select {}", w.0));
        pause(250);
        w.show_async(SW_MAXIMIZE);
        check(&format!("agrandi par {}", name(w)));
        w.show_async(SW_RESTORE);
        check(&format!("restauré par {}", name(w)));
    }
    wins[0].show_async(SW_MAXIMIZE);
    pause(700);
    click_all("agrandi")?;
    wins[0].show_async(SW_MINIMIZE);
    let began = Instant::now();
    if until(|| wins.iter().all(|w| w.minimized())) {
        println!("    groupe réduit en {} ms", began.elapsed().as_millis());
    } else {
        let left: Vec<String> = wins.iter().filter(|w| !w.minimized()).map(|&w| name(w)).collect();
        note(format!("réduction incomplète : {}", left.join(", ")));
    }
    pause(400);
    wins[1].show_async(SW_RESTORE);
    check("après réduction");
    drop(p);
    pause(900);
    for (w, r) in start {
        if w.rect() != r {
            note(format!("sortie : {} en {:?} au lieu de {r:?}", name(w), w.rect()));
        }
    }
    let wrong = wrong.borrow();
    if wrong.is_empty() { Ok(()) } else { Err(wrong.join("\n      ")) }
}

/// Le parcours de l'utilisateur : sélecteur, trois lignes cochées, bouton « Réunir ».
fn picker() -> Check {
    let a = Guinea::new("Alpha", (150, 220, 800, 520), &[]);
    let b = Guinea::new("Beta", (420, 300, 620, 420), &[]);
    let c = Guinea::new("Gamma", (90, 330, 700, 460), &[]);
    let _p = Proto::start();
    let (x, y) = (400, 500);
    click(x, y);
    order("picker");
    // SAFETY: recherche par nom de classe terminé par zéro.
    let find = || Win::from_hwnd(unsafe { FindWindowW(win::wide("TabSpaceChoix").as_ptr(), std::ptr::null()) });
    ensure!(until(|| find().visible()), "le sélecteur ne s'ouvre pas");
    pause(150);
    let r = find().rect().ok_or("sélecteur disparu")?;
    let s = |v| scale(v, Monitor::at_rect(r).dpi);
    let rows = win::applications();
    for w in [a.win, b.win, c.win] {
        let row = rows.iter().position(|&r| r == w).ok_or("cobaye absent de la liste")? as i32;
        click(r.l + s(150), r.t + s(60) + s(44) * row + s(22));
        pause(60);
    }
    click(r.r - s(100), r.b - s(32));
    ensure!(until(|| groups().len() == 1), "aucun groupe créé");
    let g = steady()?;
    let got: Vec<isize> = g.tabs.iter().map(|t| t.0.0).collect();
    let want = vec![a.win.0, b.win.0, c.win.0];
    ensure!(got == want, "fenêtres réunies : {got:?} au lieu de {want:?}");
    ensure!(!find().exists(), "le sélecteur est resté ouvert");
    Ok(())
}

/// Boîte de dialogue d'un onglet et nouvelle fenêtre étrangère au groupe.
fn dialogs_and_new_windows() -> Check {
    let s = trio()?;
    let f = one()?.frame;
    click((f.l + f.r) / 2, (f.t + f.b) / 2);
    // SAFETY: message sans pointeur.
    unsafe { PostMessageW(s.a.win.hwnd(), WM_CHAR, usize::from(b'!'), 0) };
    ensure!(until(|| win::foreground().owner() == Some(s.a.win)), "la boîte de dialogue n'est pas devant");
    let dialog = win::foreground();
    let g = one()?;
    ensure!(g.active == Some(s.a.win) && g.shown && g.tabs.len() == 3, "groupe perturbé : {g:?}");
    ensure!(g.bar.is_some_and(|b| directly_below(b, s.a.win)), "la barre n'est plus derrière Alpha");
    dialog.request_close();
    ensure!(until(|| win::foreground() == s.a.win), "le focus ne revient pas à Alpha");
    let n = Guinea::new("Nouvelle", (500, 400, 500, 300), &[]);
    pause(300);
    ensure!(one()?.tabs.len() == 3 && n.win.rect() == Some(n.start), "la nouvelle fenêtre a été touchée");
    let (x, y) = one()?.tab_point(0);
    click(x, y);
    steady()?;
    Ok(())
}

/// Injecte un balayage par l'API officielle de pavé tactile synthétique.
fn swipe(fingers: usize, dir: i32) -> Check {
    #[repr(C)]
    struct Params {
        kind: i32,
        max: u32,
        feedback: i32,
        monitor: isize,
        w: u32,
        h: u32,
        options: i32,
    }
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateSyntheticPointerDevice2(p: *const Params) -> isize;
        fn InjectSyntheticPointerInput(d: isize, i: *const u8, n: u32) -> i32;
        fn DestroySyntheticPointerDevice(d: isize);
    }
    const TOUCHPAD: u32 = 5;
    let p = Params { kind: TOUCHPAD as i32, max: 5, feedback: 3, monitor: 0, w: 10_000, h: 6_000, options: 3 };
    // SAFETY: structure conforme à SYNTHETIC_DEVICE_CREATION_PARAMS.
    let d = unsafe { CreateSyntheticPointerDevice2(&p) };
    ensure!(d != 0, "pavé synthétique refusé");
    for k in 0..=15i32 {
        let (last, step) = (k == 15, k.min(14));
        let mut b = vec![0u8; 152 * fingers];
        for i in 0..fingers {
            let o = 152 * i;
            let mut put = |at: usize, v: u32| b[o + at..o + at + 4].copy_from_slice(&v.to_le_bytes());
            let x = 1500 + 1500 * i as i32 + if dir > 0 { 0 } else { 2500 } + dir * 250 * step;
            put(0, TOUCHPAD);
            put(8, TOUCHPAD);
            put(12, i as u32);
            put(20, if last { 0x4000 } else { 0x4006 });
            put(48, x as u32);
            put(52, 3000);
            put(72, 1 + 10 * k as u32);
        }
        // SAFETY: `fingers` structures POINTER_TYPE_INFO de 152 octets.
        ensure!(unsafe { InjectSyntheticPointerInput(d, b.as_ptr(), fingers as u32) } != 0, "injection refusée");
        pause(10);
    }
    // SAFETY: périphérique créé plus haut.
    unsafe { DestroySyntheticPointerDevice(d) };
    Ok(())
}

/// Vision du produit : quatre doigts changent d'espace, chacun garde son groupe d'onglets.
fn gesture() -> Check {
    let sp = Spaces::open();
    let n = sp.count();
    let s = trio()?;
    let d = Guinea::new("Delta", (300, 300, 640, 420), &[]);
    let e = Guinea::new("Epsilon", (340, 340, 640, 420), &[]);
    order(&format!("group {} {}", d.win.0, e.win.0));
    pause(500);
    order(&format!("space {}", d.win.0));
    ensure!(until(|| d.win.cloaked()), "le groupe n'a pas changé de bureau");
    let (mut there, mut back) = (0, 0);
    for _ in 0..3 {
        for (dir, goal, count) in [(-1, d.win, &mut there), (1, s.a.win, &mut back)] {
            for _ in 0..6 {
                swipe(4, dir)?;
                *count += 1;
                pause(650);
                if !goal.cloaked() {
                    break;
                }
            }
            ensure!(!goal.cloaked(), "quatre doigts sans effet (sens {dir})");
            let shown: Vec<bool> = groups().iter().map(|g| g.shown).collect();
            ensure!(shown == [goal == s.a.win, goal == d.win], "barres affichées : {shown:?}");
        }
    }
    ensure!(groups().iter().all(|g| g.aligned()), "onglets désalignés après les balayages");
    println!("    3 allers ({there} balayages) et 3 retours ({back}) sur {:?} bureaux", sp.count());
    drop(s.proto);
    pause(900);
    ensure!(sp.count() == n, "bureaux avant {n:?}, après {:?}", sp.count());
    Ok(())
}

/// L'auxiliaire des bureaux virtuels plante, puis se bloque : les onglets n'en souffrent pas.
///
/// Remplace le vrai redémarrage de l'Explorateur, à ne plus lancer tant qu'un dock occupe la
/// fenêtre `Shell_TrayWnd` : Windows ne le relance pas dans ce cas.
fn helper_fails() -> Check {
    let sp = Spaces::open();
    let desktops = sp.count();
    for fault in ["plantage", "blocage", "apres-creation"] {
        // SAFETY: banc à un seul fil actif à cet instant ; lu par le prototype lancé ensuite.
        unsafe { env::set_var("TABSPACE_PANNE", fault) };
        let s = trio()?;
        order(&format!("space {}", s.a.win.0));
        pause(if fault == "blocage" { 2900 } else { 500 });
        ensure!(until(|| dump().contains("spaces_ok=false")), "{fault} : échec non détecté");
        ensure!(
            until(|| sp.count() == desktops),
            "{fault} : bureau orphelin, {:?} au lieu de {desktops:?}",
            sp.count()
        );
        let g = steady()?;
        let (x, y) = g.tab_point(1);
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "{fault} : onglets inactifs");
        let Set { a, b, c, proto } = s;
        drop(proto);
        ensure!(until(|| [&a, &b, &c].iter().all(|g| g.win.rect() == Some(g.start))), "{fault} : fenêtres non rendues");
    }
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_PANNE") };
    Ok(())
}

/// Le prototype meurt alors qu'un groupe est sur un autre bureau.
fn crash_with_spaces() -> Check {
    let sp = Spaces::open();
    let n = sp.count();
    let mut s = trio()?;
    order(&format!("space {}", s.a.win.0));
    ensure!(until(|| s.a.win.cloaked() && s.b.win.cloaked() && s.c.win.cloaked()), "groupe non déplacé");
    pause(300);
    s.proto.0.kill().map_err(|e| e.to_string())?;
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| !g.win.cloaked() && g.win.rect() == Some(g.start));
    ensure!(until(back), "fenêtres non ramenées");
    ensure!(until(|| sp.count() == n), "bureaux avant {n:?}, après {:?}", sp.count());
    Ok(())
}

fn main() {
    // SAFETY: appelé avant tout calcul de coordonnées.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let all: &[Scenario] = &[
        ("onglets", group_and_click),
        ("deplacer", move_and_resize),
        ("agrandir", maximize_restore),
        ("reduire", minimize_restore),
        ("detacher", detach_and_rejoin),
        ("quitter", exit_restores),
        ("plantage", crash_recovers),
        ("double-plantage", double_crash_recovers),
        ("application-tuee", app_dies),
        ("recouvert", covered),
        ("difficiles", awkward_windows),
        ("ecrans", monitors),
        ("rapide", rapid),
        ("latence", latency),
        ("bureaux", spaces),
        ("fermer", closing),
        ("reelles", real_apps),
        ("selecteur", picker),
        ("dialogues", dialogs_and_new_windows),
        ("geste", gesture),
        ("auxiliaire", helper_fails),
        ("plantage-bureaux", crash_with_spaces),
        ("gardien", fiabilite::guard_relaunched),
        ("gardien-tardif", fiabilite::late_guard),
        ("journal-perime", fiabilite::stale_journal),
        ("memoire", fiabilite::remembered),
        ("fin-session", fiabilite::session_end),
        ("cachee", fiabilite::hidden_and_back),
        ("exclusion", fiabilite::excluded),
        ("croix", fiabilite::close_cross),
        ("reductions", fiabilite::minimize_storm),
        ("compacte", fiabilite::compact_bar),
        ("clavier", fiabilite::keyboard),
        ("affichage", fiabilite::display_change),
        ("ancrage", fiabilite::snap),
        ("win-d", fiabilite::show_desktop),
        ("panneau", fiabilite::shell_panel),
        ("comparer", comparer::compare),
        ("movement", movement::movement),
        ("drag-switch", dragging::drag_and_switch),
        ("drag-cancel", dragging::drag_cancelled),
        ("drag-change", dragging::drag_and_change),
        ("drag-app-dies", dragging::drag_and_die),
        ("drag-crash", dragging::drag_and_crash),
        ("drag-double-crash", dragging::drag_and_double_crash),
        ("drag-hung", dragging::drag_while_hung),
        ("drag-maximized", dragging::drag_maximized),
        ("drag-bar", dragging::drag_by_the_bar),
        ("drag-heavy", dragging::drag_heavy),
        ("drag-two-groups", dragging::drag_two_groups),
        ("endurance", fiabilite::endurance),
        ("menage-bureaux", fiabilite::remove_empty_desktops),
    ];
    let want: Vec<String> = env::args().skip(1).collect();
    let timing = want.iter().any(|w| w == "latence" || w == "comparer");
    if !timing {
        // Le crochet ajoute un peu de retard à chaque clic : pas pendant une mesure de latence.
        watch_user();
    }
    fiabilite::remove_leftover_desktop();
    wait_idle();
    let mut failed = 0;
    for (name, f) in all.iter().filter(|(n, _)| want.iter().any(|w| w == n || w == "tous")) {
        for attempt in 1..=3 {
            let (t, human) = (Instant::now(), HUMAN.load(Ordering::Relaxed));
            let r = f();
            let took = t.elapsed().as_secs_f32();
            let disturbed = HUMAN.load(Ordering::Relaxed) != human;
            match r {
                Ok(()) => println!("OK    {name} ({took:.1} s)"),
                Err(e) if disturbed && attempt < 3 => {
                    println!(
                        "GÊNÉ  {name} ({took:.1} s) souris ou clavier utilisés pendant l'essai, on recommence : {e}"
                    );
                    wait_idle();
                    continue;
                }
                Err(e) => {
                    failed += 1;
                    println!("ECHEC {name} ({took:.1} s){} {e}", if disturbed { " [gêné]" } else { "" });
                }
            }
            break;
        }
        pause(300);
    }
    std::process::exit(failed);
}
