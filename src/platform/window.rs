//! Accès sûr aux fenêtres : tout l'`unsafe` lié à une fenêtre étrangère passe par ici.

use crate::model::geom::{Margins, Rect};
use crate::recovery::journal::{Entry, Show};
use std::{ffi::c_void, mem, ptr};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, MonitorFromRect,
};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    TokenIntegrityLevel,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GCLP_HICON, GCLP_HICONSM, GW_OWNER, GWL_EXSTYLE, GWL_STYLE, GetClassLongPtrW, GetClassNameW,
    GetCursorPos, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, HICON, ICON_SMALL2, IsHungAppWindow, IsIconic, IsWindow, IsWindowVisible, IsZoomed,
    PostMessageW, SC_CLOSE, SMTO_ABORTIFHUNG, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE,
    SW_SHOWNOACTIVATE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSENDCHANGING,
    SWP_NOSIZE, SWP_NOZORDER, SendMessageTimeoutW, SetForegroundWindow, SetWindowPlacement, SetWindowPos,
    ShowWindowAsync, WINDOWPLACEMENT, WM_GETICON, WM_SYSCOMMAND, WPF_ASYNCWINDOWPLACEMENT, WS_CAPTION, WS_EX_APPWINDOW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

/// Identifiant d'une fenêtre, éventuellement périmé : chaque appel tolère une fenêtre disparue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Win(pub isize);

/// Écran : zone complète, zone de travail et densité.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitor {
    pub full: Rect,
    pub work: Rect,
    pub dpi: u32,
}

/// Référence de placement vertical pour [`Win::place`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZOrder {
    Keep,
    Below(Win),
}

/// Ferme une poignée du noyau à la fin de sa portée.
#[derive(Debug)]
pub struct Handle(pub HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: la poignée appartient à cette valeur et n'est fermée qu'ici.
        unsafe { CloseHandle(self.0) };
    }
}

pub const fn from_win32(r: RECT) -> Rect {
    Rect::new(r.left, r.top, r.right, r.bottom)
}

/// Convertit en UTF-16 terminé par zéro.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

impl Win {
    pub fn from_hwnd(h: HWND) -> Self {
        Self(h as isize)
    }
    pub fn hwnd(self) -> HWND {
        self.0 as HWND
    }
    pub fn exists(self) -> bool {
        // SAFETY: IsWindow accepte n'importe quelle valeur.
        unsafe { IsWindow(self.hwnd()) != 0 }
    }
    pub fn visible(self) -> bool {
        // SAFETY: une fenêtre invalide donne 0.
        unsafe { IsWindowVisible(self.hwnd()) != 0 }
    }
    pub fn minimized(self) -> bool {
        // SAFETY: une fenêtre invalide donne 0.
        unsafe { IsIconic(self.hwnd()) != 0 }
    }
    pub fn zoomed(self) -> bool {
        // SAFETY: une fenêtre invalide donne 0.
        unsafe { IsZoomed(self.hwnd()) != 0 }
    }
    pub fn hung(self) -> bool {
        // SAFETY: une fenêtre invalide donne 0.
        unsafe { IsHungAppWindow(self.hwnd()) != 0 }
    }
    /// Vrai si Windows masque la fenêtre, par exemple parce qu'elle est sur un autre bureau virtuel.
    pub fn cloaked(self) -> bool {
        let mut v = 0u32;
        // SAFETY: `v` fait la taille annoncée.
        unsafe { DwmGetWindowAttribute(self.hwnd(), DWMWA_CLOAKED as u32, (&raw mut v).cast(), 4) };
        v != 0
    }
    /// Rectangle complet, bordures invisibles comprises.
    pub fn rect(self) -> Option<Rect> {
        let mut r = RECT::default();
        // SAFETY: `r` est un RECT valide en écriture.
        (unsafe { GetWindowRect(self.hwnd(), &mut r) } != 0).then(|| from_win32(r))
    }
    /// Partie visible à l'écran.
    pub fn visible_rect(self) -> Option<Rect> {
        let mut r = RECT::default();
        let size = mem::size_of::<RECT>() as u32;
        // SAFETY: `r` fait la taille annoncée.
        let hr = unsafe {
            DwmGetWindowAttribute(self.hwnd(), DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut r).cast(), size)
        };
        if hr >= 0 { Some(from_win32(r)) } else { self.rect() }
    }
    fn margins(self) -> Margins {
        match (self.rect(), self.visible_rect()) {
            (Some(w), Some(v)) => Margins::between(w, v),
            _ => Margins::default(),
        }
    }
    fn long(self, index: i32) -> u32 {
        // SAFETY: lecture d'un style ; une fenêtre invalide donne 0.
        unsafe { GetWindowLongPtrW(self.hwnd(), index) as u32 }
    }
    pub fn has_caption(self) -> bool {
        self.long(GWL_STYLE) & WS_CAPTION == WS_CAPTION
    }
    pub fn owner(self) -> Option<Self> {
        // SAFETY: une fenêtre invalide donne null.
        let o = unsafe { GetWindow(self.hwnd(), GW_OWNER) };
        (!o.is_null()).then(|| Self::from_hwnd(o))
    }
    /// Plein écran : couvre tout l'écran sans être simplement agrandie.
    pub fn fullscreen(self) -> bool {
        let Some(v) = self.visible_rect() else { return false };
        // Égal à l'écran, et non plus grand : une fenêtre peut déborder un instant en changeant d'état.
        v.close_to(Monitor::at_rect(v).full, 2) && !(self.zoomed() && self.has_caption())
    }
    pub fn class(self) -> String {
        let mut b = [0u16; 128];
        // SAFETY: la longueur transmise est celle du tampon.
        let n = unsafe { GetClassNameW(self.hwnd(), b.as_mut_ptr(), b.len() as i32) };
        String::from_utf16_lossy(&b[..n.max(0) as usize])
    }
    /// Titre lu dans le cache de Windows : n'attend jamais l'application.
    pub fn title(self) -> String {
        let mut b = [0u16; 256];
        // SAFETY: la longueur transmise est celle du tampon.
        let n = unsafe { GetWindowTextW(self.hwnd(), b.as_mut_ptr(), b.len() as i32) };
        String::from_utf16_lossy(&b[..n.max(0) as usize])
    }
    /// Identifiants du processus et du fil propriétaires.
    pub fn owner_ids(self) -> (u32, u32) {
        let mut pid = 0;
        // SAFETY: `pid` est valide en écriture.
        let tid = unsafe { GetWindowThreadProcessId(self.hwnd(), &mut pid) };
        (pid, tid)
    }
    /// Petite icône, demandée avec un délai court pour ne pas dépendre d'une application bloquée.
    pub fn icon(self) -> HICON {
        let mut out = 0usize;
        // SAFETY: `out` est valide en écriture ; l'icône reste la propriété de l'application.
        unsafe {
            SendMessageTimeoutW(self.hwnd(), WM_GETICON, ICON_SMALL2 as usize, 0, SMTO_ABORTIFHUNG, 60, &mut out);
            if out == 0 {
                out = GetClassLongPtrW(self.hwnd(), GCLP_HICONSM);
            }
            if out == 0 {
                out = GetClassLongPtrW(self.hwnd(), GCLP_HICON);
            }
        }
        out as HICON
    }

    /// Place la partie visible sur `visible` sans activer la fenêtre ni attendre l'application.
    pub fn place(self, visible: Rect, z: ZOrder) {
        let r = self.margins().around(visible);
        let (after, extra) = match z {
            ZOrder::Keep => (ptr::null_mut(), SWP_NOZORDER),
            ZOrder::Below(w) => (w.hwnd(), 0),
        };
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | extra;
        // SAFETY: appel sans pointeur ; un échec (fenêtre disparue) est sans effet.
        unsafe { SetWindowPos(self.hwnd(), after, r.l, r.t, r.w(), r.h(), flags) };
    }
    /// Change seulement l'empilement, sans déplacer, activer ni attendre.
    pub fn stack_below(self, above: Self) {
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | SWP_NOMOVE | SWP_NOSIZE;
        // SAFETY: appel sans pointeur ; un échec est sans effet.
        unsafe { SetWindowPos(self.hwnd(), above.hwnd(), 0, 0, 0, 0, flags) };
    }
    /// Place une fenêtre du prototype, de façon synchrone.
    pub fn place_own(self, r: Rect, z: ZOrder) {
        let (after, extra) = match z {
            ZOrder::Keep => (ptr::null_mut(), SWP_NOZORDER),
            ZOrder::Below(w) => (w.hwnd(), 0),
        };
        let flags = SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING | extra;
        // SAFETY: appel sans pointeur sur une fenêtre de ce fil.
        unsafe { SetWindowPos(self.hwnd(), after, r.l, r.t, r.w(), r.h(), flags) };
    }
    pub fn show_async(self, cmd: i32) {
        // SAFETY: appel sans pointeur, sans attente.
        unsafe { ShowWindowAsync(self.hwnd(), cmd) };
    }
    pub fn minimize(self) {
        self.show_async(SW_SHOWMINNOACTIVE);
    }
    /// Restaure sans activer.
    pub fn unminimize(self) {
        self.show_async(SW_SHOWNOACTIVATE);
    }
    pub fn activate(self) -> bool {
        // SAFETY: appel sans pointeur.
        unsafe { SetForegroundWindow(self.hwnd()) != 0 }
    }
    /// Équivaut au bouton « fermer » : l'application garde la main et peut demander confirmation.
    pub fn request_close(self) {
        // SAFETY: message sans pointeur.
        unsafe { PostMessageW(self.hwnd(), WM_SYSCOMMAND, SC_CLOSE as usize, 0) };
    }

    /// Une fenêtre d'application ordinaire, celle que montrerait Alt+Tab.
    pub fn is_application(self) -> bool {
        let ex = self.long(GWL_EXSTYLE);
        self.visible()
            && !self.cloaked()
            && (self.owner().is_none() || ex & WS_EX_APPWINDOW != 0)
            && ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0
            && !matches!(self.class().as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "TabSpaceMenu")
            && !self.title().is_empty()
    }

    /// Relève l'état d'origine, à écrire dans le journal avant toute modification.
    pub fn snapshot(self) -> Option<Entry> {
        let mut p = WINDOWPLACEMENT { length: mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        // SAFETY: `p.length` est renseigné comme l'exige l'API.
        if unsafe { GetWindowPlacement(self.hwnd(), &mut p) } == 0 {
            return None;
        }
        let pid = self.owner_ids().0;
        Some(Entry {
            win: self,
            pid,
            born: process_birth(pid)?,
            show: match p.showCmd as i32 {
                SW_SHOWMAXIMIZED => Show::Maximized,
                SW_SHOWMINIMIZED => Show::Minimized,
                _ => Show::Normal,
            },
            rect: self.rect()?,
            normal: from_win32(p.rcNormalPosition),
            desktop: 0,
        })
    }
}

/// Remet une fenêtre dans son état d'origine. Renvoie faux si ce n'est plus la même fenêtre.
pub fn restore(e: &Entry) -> bool {
    if !e.win.exists() || e.win.owner_ids().0 != e.pid || process_birth(e.pid) != Some(e.born) {
        return false;
    }
    let n = e.normal;
    let p = WINDOWPLACEMENT {
        length: mem::size_of::<WINDOWPLACEMENT>() as u32,
        flags: WPF_ASYNCWINDOWPLACEMENT,
        showCmd: match e.show {
            Show::Normal => SW_SHOWNOACTIVATE,
            Show::Maximized => SW_SHOWMAXIMIZED,
            Show::Minimized => SW_SHOWMINNOACTIVE,
        } as u32,
        rcNormalPosition: RECT { left: n.l, top: n.t, right: n.r, bottom: n.b },
        ..Default::default()
    };
    // SAFETY: `p` est complet et `length` renseigné.
    unsafe { SetWindowPlacement(e.win.hwnd(), &p) };
    if e.show != Show::Minimized {
        put_back(e);
    }
    true
}

/// Repose le rectangle exact : `SetWindowPlacement` arrondit entre écrans de densités différentes.
pub fn put_back(e: &Entry) {
    let r = e.rect;
    let flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_ASYNCWINDOWPOS;
    // SAFETY: appel sans pointeur.
    unsafe { SetWindowPos(e.win.hwnd(), ptr::null_mut(), r.l, r.t, r.w(), r.h(), flags) };
}

/// Restaure toutes les fenêtres du journal, puis corrige celles qu'un changement de densité a décalées.
pub fn restore_all(entries: &[Entry]) -> usize {
    let done: Vec<&Entry> = entries.iter().filter(|e| restore(e)).collect();
    for _ in 0..4 {
        std::thread::sleep(std::time::Duration::from_millis(120));
        let off = done.iter().filter(|e| e.show != Show::Minimized && e.win.rect() != Some(e.rect));
        if off.map(|e| put_back(e)).count() == 0 {
            break;
        }
    }
    done.len()
}

/// Date de création d'un processus, ou `None` s'il est inaccessible.
pub fn process_birth(pid: u32) -> Option<u64> {
    let h = open_process(pid)?;
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: les quatre pointeurs visent des FILETIME distincts.
    let ok = unsafe { GetProcessTimes(h.0, a, b, c, d) } != 0;
    ok.then(|| u64::from(t[0].dwHighDateTime) << 32 | u64::from(t[0].dwLowDateTime))
}

fn open_process(pid: u32) -> Option<Handle> {
    // SAFETY: droit de lecture limité ; la poignée est fermée par `Handle`.
    let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    (!h.is_null()).then_some(Handle(h))
}

/// Chemin complet de l'exécutable.
pub fn process_path(pid: u32) -> Option<String> {
    let h = open_process(pid)?;
    let mut b = [0u16; 520];
    let mut n = b.len() as u32;
    // SAFETY: `n` contient la taille du tampon.
    let ok = unsafe { QueryFullProcessImageNameW(h.0, PROCESS_NAME_WIN32, b.as_mut_ptr(), &mut n) } != 0;
    ok.then(|| String::from_utf16_lossy(&b[..n as usize]))
}

fn integrity(process: HANDLE) -> Option<u32> {
    let mut token: HANDLE = ptr::null_mut();
    // SAFETY: `token` est valide en écriture.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let token = Handle(token);
    let mut buf = [0u64; 16];
    let mut len = 0;
    // SAFETY: tampon aligné sur 8 octets et plus grand que l'étiquette suivie de son SID ;
    // les pointeurs rendus visent ce tampon, encore vivant pendant la lecture.
    unsafe {
        let size = mem::size_of_val(&buf) as u32;
        let p: *mut c_void = buf.as_mut_ptr().cast();
        if GetTokenInformation(token.0, TokenIntegrityLevel, p, size, &mut len) == 0 {
            return None;
        }
        let sid = (*p.cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let last = u32::from(*GetSidSubAuthorityCount(sid)).checked_sub(1)?;
        Some(*GetSidSubAuthority(sid, last))
    }
}

/// Vrai si le processus a plus de droits que nous : Windows nous interdira de déplacer ses fenêtres.
pub fn is_elevated(pid: u32) -> bool {
    // SAFETY: pseudo-poignée du processus courant, à ne pas fermer.
    let mine = integrity(unsafe { GetCurrentProcess() });
    let theirs = open_process(pid).and_then(|h| integrity(h.0));
    match (mine, theirs) {
        (Some(m), Some(t)) => t > m,
        _ => true,
    }
}

impl Monitor {
    fn read(h: windows_sys::Win32::Graphics::Gdi::HMONITOR) -> Self {
        let mut i = MONITORINFO { cbSize: mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut x, mut y) = (96, 96);
        // SAFETY: structures initialisées, pointeurs valides en écriture.
        unsafe {
            GetMonitorInfoW(h, &mut i);
            GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        }
        Self { full: from_win32(i.rcMonitor), work: from_win32(i.rcWork), dpi: x }
    }
    pub fn at_rect(r: Rect) -> Self {
        let w = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        // SAFETY: renvoie toujours un écran avec DEFAULTTONEAREST.
        Self::read(unsafe { MonitorFromRect(&w, MONITOR_DEFAULTTONEAREST) })
    }
    pub fn at_point(x: i32, y: i32) -> Self {
        // SAFETY: renvoie toujours un écran avec DEFAULTTONEAREST.
        Self::read(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
    }
}

pub fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: `p` est valide en écriture.
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

pub fn foreground() -> Win {
    // SAFETY: sans argument.
    Win::from_hwnd(unsafe { GetForegroundWindow() })
}

/// Fenêtres d'application, de la plus haute à la plus basse.
pub fn applications() -> Vec<Win> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` est le Vec passé à EnumWindows ci-dessous, vivant pendant tout l'appel.
        let out = unsafe { &mut *(out as *mut Vec<Win>) };
        let w = Win::from_hwnd(h);
        if w.is_application() {
            out.push(w);
        }
        1
    }
    let mut out: Vec<Win> = Vec::new();
    // SAFETY: EnumWindows est synchrone, `out` survit à l'appel.
    unsafe { EnumWindows(Some(each), (&raw mut out) as LPARAM) };
    let me = std::process::id();
    out.retain(|w| w.owner_ids().0 != me);
    out
}
