//! Safe access to windows: all the `unsafe` about windows of other programs goes through here.

use crate::model::geom::{Margins, Rect, bring_into};
use crate::model::shortcut::Shortcut;
use crate::recovery::journal::{Entry, Show};
use std::{ffi::c_void, mem, ptr, sync::OnceLock};
use windows_sys::Win32::Foundation::{
    CloseHandle, FILETIME, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WAIT_OBJECT_0,
};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO,
    MonitorFromPoint, MonitorFromRect,
};
use windows_sys::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    TokenIntegrityLevel,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetProcessTimes, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, INPUT, INPUT_MOUSE, IsWindowEnabled, SendInput, VK_CONTROL, VK_LBUTTON, VK_LWIN,
    VK_MENU, VK_RBUTTON, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GA_ROOT, GA_ROOTOWNER, GCLP_HICON, GCLP_HICONSM, GUI_INMOVESIZE, GUITHREADINFO, GW_ENABLEDPOPUP,
    GW_HWNDPREV, GW_OWNER, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetClassLongPtrW, GetClassNameW, GetCursorPos,
    GetForegroundWindow, GetGUIThreadInfo, GetMessagePos, GetShellWindow, GetSystemMetrics, GetWindow,
    GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, HICON,
    HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, ICON_SMALL2, IsHungAppWindow, IsIconic, IsWindow, IsWindowVisible,
    IsZoomed, MINMAXINFO, PostMessageW, SC_CLOSE, SM_CXMAXTRACK, SM_CXMINTRACK, SM_CYMAXTRACK, SM_CYMINTRACK,
    SMTO_ABORTIFHUNG, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE, SW_SHOWNOACTIVATE, SWP_ASYNCWINDOWPOS,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSENDCHANGING, SWP_NOSIZE, SWP_NOZORDER, SendMessageCallbackW,
    SendMessageTimeoutW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPlacement, SetWindowPos, ShowWindowAsync,
    WINDOWPLACEMENT, WM_GETICON, WM_GETMINMAXINFO, WM_NULL, WM_SYSCOMMAND, WPF_ASYNCWINDOWPLACEMENT, WS_CAPTION,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_THICKFRAME,
};

/// Identifier of a window, possibly outdated: every call tolerates a window that is gone.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Win(pub isize);

/// What tells a window from another one that reused its number.
///
/// Windows reuses window and process numbers, but not the creation date of the process. One very rare case
/// cannot be detected: the same application creates a new window with the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub win: Win,
    pub pid: u32,
    pub tid: u32,
    pub born: u64,
}

impl Identity {
    pub fn of(win: Win) -> Option<Self> {
        let (pid, tid) = win.owner_ids();
        Some(Self { win, pid, tid, born: process_birth(pid)? })
    }
    /// True if the number still means the same window. Does not open the process: light enough for every
    /// check.
    pub fn holds(&self) -> bool {
        self.win.owner_ids() == (self.pid, self.tid)
    }
    /// Like [`Self::holds`], also checking that the process is the original one.
    pub fn verified(&self) -> bool {
        self.holds() && self.process_alive()
    }
    pub fn process_alive(&self) -> bool {
        process_birth(self.pid) == Some(self.born) && !process_ended(self.pid)
    }
}

/// Screen: full area, work area and density.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitor {
    pub full: Rect,
    pub work: Rect,
    pub dpi: u32,
}

/// Vertical placement reference for [`Win::place`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZOrder {
    Keep,
    Below(Win),
    /// Just above, for a window of TabSpace itself.
    Above(Win),
    /// Above everything, for a window of TabSpace itself.
    Front,
}

/// Closes a kernel handle at the end of its scope.
#[derive(Debug)]
pub struct Handle(pub HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the handle belongs to this value and is closed only here.
            unsafe { CloseHandle(self.0) };
        }
    }
}

pub const fn from_win32(r: RECT) -> Rect {
    Rect::new(r.left, r.top, r.right, r.bottom)
}

/// Converts to zero-terminated UTF-16.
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
        // SAFETY: IsWindow accepts any value.
        unsafe { IsWindow(self.hwnd()) != 0 }
    }
    pub fn visible(self) -> bool {
        // SAFETY: an invalid window gives 0.
        unsafe { IsWindowVisible(self.hwnd()) != 0 }
    }
    pub fn minimized(self) -> bool {
        // SAFETY: an invalid window gives 0.
        unsafe { IsIconic(self.hwnd()) != 0 }
    }
    pub fn zoomed(self) -> bool {
        // SAFETY: an invalid window gives 0.
        unsafe { IsZoomed(self.hwnd()) != 0 }
    }
    /// True if the window is snapped. Documented function, but missing from the import libraries.
    pub fn arranged(self) -> bool {
        type IsArranged = unsafe extern "system" fn(HWND) -> i32;
        static F: OnceLock<Option<IsArranged>> = OnceLock::new();
        let f = F.get_or_init(|| {
            // SAFETY: user32 is loaded in every program with windows; signature from the
            // documentation.
            unsafe {
                let user = GetModuleHandleW(wide("user32.dll").as_ptr());
                GetProcAddress(user, c"IsWindowArranged".as_ptr().cast())
                    .map(|p| mem::transmute::<unsafe extern "system" fn() -> isize, IsArranged>(p))
            }
        });
        // SAFETY: an invalid window gives 0.
        f.is_some_and(|f| unsafe { f(self.hwnd()) != 0 })
    }
    pub fn hung(self) -> bool {
        // SAFETY: an invalid window gives 0.
        unsafe { IsHungAppWindow(self.hwnd()) != 0 }
    }
    /// True if Windows cloaks the window, for example because it is on another virtual desktop.
    pub fn cloaked(self) -> bool {
        let mut v = 0u32;
        // SAFETY: `v` has the announced size.
        unsafe { DwmGetWindowAttribute(self.hwnd(), DWMWA_CLOAKED as u32, (&raw mut v).cast(), 4) };
        v != 0
    }
    /// Full rectangle, invisible borders included.
    pub fn rect(self) -> Option<Rect> {
        let mut r = RECT::default();
        // SAFETY: `r` is a RECT valid for writing.
        (unsafe { GetWindowRect(self.hwnd(), &mut r) } != 0).then(|| from_win32(r))
    }
    /// Part visible on screen.
    pub fn visible_rect(self) -> Option<Rect> {
        let mut r = RECT::default();
        let size = mem::size_of::<RECT>() as u32;
        // SAFETY: `r` has the announced size.
        let hr = unsafe {
            DwmGetWindowAttribute(self.hwnd(), DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut r).cast(), size)
        };
        if hr >= 0 { Some(from_win32(r)) } else { self.rect() }
    }
    /// Invisible borders. To be read while the window is still: it reads two rectangles, one after the other.
    pub fn margins(self) -> Margins {
        match (self.rect(), self.visible_rect()) {
            (Some(w), Some(v)) => Margins::between(w, v),
            _ => Margins::default(),
        }
    }
    fn long(self, index: i32) -> u32 {
        // SAFETY: reads a style; an invalid window gives 0.
        unsafe { GetWindowLongPtrW(self.hwnd(), index) as u32 }
    }
    pub fn has_caption(self) -> bool {
        self.long(GWL_STYLE) & WS_CAPTION == WS_CAPTION
    }
    /// Main window, not a control inside another one.
    pub fn is_top_level(self) -> bool {
        // SAFETY: an invalid window gives null.
        !self.hwnd().is_null() && unsafe { GetAncestor(self.hwnd(), GA_ROOT) } == self.hwnd()
    }
    /// Border with which the window is resized.
    pub fn resizable(self) -> bool {
        self.long(GWL_STYLE) & WS_THICKFRAME != 0
    }
    /// Smallest visible size that the application accepts, as it says itself. `None` if it does not answer at once.
    pub fn least_size(self) -> Option<(i32, i32)> {
        let mut m = MINMAXINFO::default();
        // SAFETY: calls without pointer.
        unsafe {
            m.ptMinTrackSize = POINT { x: GetSystemMetrics(SM_CXMINTRACK), y: GetSystemMetrics(SM_CYMINTRACK) };
            m.ptMaxTrackSize = POINT { x: GetSystemMetrics(SM_CXMAXTRACK), y: GetSystemMetrics(SM_CYMAXTRACK) };
        }
        let mut out = 0;
        // SAFETY: Windows carries the structure of this message to the other program and back; bounded wait.
        let answered = unsafe {
            SendMessageTimeoutW(
                self.hwnd(),
                WM_GETMINMAXINFO,
                0,
                (&raw mut m) as isize,
                SMTO_ABORTIFHUNG,
                100,
                &mut out,
            )
        };
        let (e, least) = (self.margins(), m.ptMinTrackSize);
        (answered != 0).then_some((least.x - e.l - e.r, least.y - e.t - e.b))
    }
    pub fn owner(self) -> Option<Self> {
        // SAFETY: an invalid window gives null.
        let o = unsafe { GetWindow(self.hwnd(), GW_OWNER) };
        (!o.is_null()).then(|| Self::from_hwnd(o))
    }
    /// Full screen: covers the whole screen without being simply maximized.
    pub fn fullscreen(self) -> bool {
        let Some(v) = self.visible_rect() else { return false };
        // Equal to the screen, not larger: a window may overflow for a moment when changing state.
        v.close_to(Monitor::at_rect(v).full, 2) && !(self.zoomed() && self.has_caption())
    }
    /// A game or a film: an application that fills the whole screen.
    pub fn covers_screen(self) -> bool {
        self.fullscreen() && self.is_application() && self.owner_ids().0 != std::process::id()
    }
    pub fn class(self) -> String {
        String::from_utf16_lossy(self.class_in(&mut [0; 128]))
    }
    fn class_in(self, b: &mut [u16; 128]) -> &[u16] {
        // SAFETY: the length given is that of the buffer.
        let n = unsafe { GetClassNameW(self.hwnd(), b.as_mut_ptr(), b.len() as i32) };
        &b[..n.max(0) as usize]
    }
    /// Title read from the cache of Windows: never waits for the application.
    pub fn title(self) -> String {
        String::from_utf16_lossy(self.title_in(&mut [0; 256]))
    }
    fn title_in(self, b: &mut [u16]) -> &[u16] {
        // SAFETY: the length given is that of the buffer.
        let n = unsafe { GetWindowTextW(self.hwnd(), b.as_mut_ptr(), b.len() as i32) };
        &b[..n.max(0) as usize]
    }
    /// Identifiers of the owning process and thread.
    pub fn owner_ids(self) -> (u32, u32) {
        let mut pid = 0;
        // SAFETY: `pid` is valid for writing.
        let tid = unsafe { GetWindowThreadProcessId(self.hwnd(), &mut pid) };
        (pid, tid)
    }
    /// Small icon, requested with a short timeout so as not to depend on a hung application.
    pub fn icon(self) -> HICON {
        let mut out = 0usize;
        // SAFETY: `out` is valid for writing; the icon still belongs to the application.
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

    /// Size of the visible part of this window for a full rectangle `r`, invisible borders included.
    pub fn visible_size(self, r: Rect) -> (i32, i32) {
        let around = self.margins().around(Rect::default());
        (r.w() - around.w(), r.h() - around.h())
    }
    /// True if the window stays above the ordinary ones.
    pub fn topmost(self) -> bool {
        self.long(GWL_EXSTYLE) & WS_EX_TOPMOST != 0
    }
    /// Puts the window among those that stay above the ordinary ones, or takes it out of there. Nothing else changes.
    pub fn set_topmost(self, on: bool) {
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | SWP_NOMOVE | SWP_NOSIZE;
        // SAFETY: call without pointer; a failure has no effect.
        unsafe {
            SetWindowPos(self.hwnd(), if on { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, flags);
        }
    }
    /// False while the window waits for the answer to one of its dialogs.
    pub fn enabled(self) -> bool {
        // SAFETY: an invalid window gives 0.
        unsafe { IsWindowEnabled(self.hwnd()) != 0 }
    }
    /// True if clicks go through the window.
    fn click_through(self) -> bool {
        self.long(GWL_EXSTYLE) & WS_EX_TRANSPARENT != 0
    }
    /// Puts the visible part on `visible` without activating the window or waiting for the application.
    pub fn place(self, visible: Rect, z: ZOrder) {
        let r = self.margins().around(visible);
        let (after, extra) = match z {
            ZOrder::Keep => (ptr::null_mut(), SWP_NOZORDER),
            ZOrder::Below(w) => (w.hwnd(), 0),
            ZOrder::Above(w) => self.just_above(w),
            ZOrder::Front => (HWND_TOPMOST, 0),
        };
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | extra;
        // SAFETY: call without pointer; a failure (window gone) has no effect.
        unsafe { SetWindowPos(self.hwnd(), after, r.l, r.t, r.w(), r.h(), flags) };
    }
    /// Same as [`Self::place`] for a minimized window: it stays so, and opens there when it is restored.
    pub fn place_once_restored(self, visible: Rect) {
        let mut p = WINDOWPLACEMENT { length: mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        // SAFETY: `p.length` is set as the API requires.
        if unsafe { GetWindowPlacement(self.hwnd(), &mut p) } == 0 {
            return;
        }
        // Counted from the working area of the screen, and without the margins of a window on screen.
        let m = Monitor::at_rect(visible);
        let r = visible.offset(m.full.l - m.work.l, m.full.t - m.work.t);
        p.flags |= WPF_ASYNCWINDOWPLACEMENT;
        p.showCmd = SW_SHOWMINNOACTIVE as u32;
        p.rcNormalPosition = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        // SAFETY: `p` is complete.
        unsafe { SetWindowPlacement(self.hwnd(), &p) };
    }
    /// Moves the window without resizing, restacking, activating or waiting.
    pub fn move_to(self, (x, y): (i32, i32)) {
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | SWP_NOZORDER | SWP_NOSIZE;
        // SAFETY: no pointer; a failure (window gone) has no effect.
        unsafe { SetWindowPos(self.hwnd(), ptr::null_mut(), x, y, 0, 0, flags) };
    }
    /// Moves the window outside the screens, as [`Self::move_to`]. In full screen, its size comes with the request:
    /// without it, the windows of Chromium (browsers, VS Code) stay on their screen.
    pub fn send_out(self, (x, y): (i32, i32)) {
        let Some(r) = self.rect().filter(|_| self.fullscreen()) else { return self.move_to((x, y)) };
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | SWP_NOZORDER;
        // SAFETY: no pointer; a failure (window gone) has no effect.
        unsafe { SetWindowPos(self.hwnd(), ptr::null_mut(), x, y, r.w(), r.h(), flags) };
    }
    /// Sends an empty message without waiting. `then` is called with `data` from our message loop once the
    /// application has read it.
    pub fn send_echo(self, then: unsafe extern "system" fn(HWND, u32, usize, LRESULT), data: usize) {
        // SAFETY: message without pointer; `then` is a function, valid as long as the program.
        unsafe { SendMessageCallbackW(self.hwnd(), WM_NULL, 0, 0, Some(then), data) };
    }
    /// True while the user moves or resizes the window by its title bar or border.
    pub fn in_move_loop(self) -> bool {
        let mut i = GUITHREADINFO { cbSize: mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        // SAFETY: `cbSize` is set as the call requires; an unknown thread makes it fail.
        unsafe { GetGUIThreadInfo(self.owner_ids().1, &mut i) != 0 && i.flags & GUI_INMOVESIZE != 0 }
    }
    /// Changes only the stacking order, without moving, activating or waiting.
    pub fn stack_below(self, above: Self) {
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | SWP_NOMOVE | SWP_NOSIZE;
        // SAFETY: call without pointer; a failure has no effect.
        unsafe { SetWindowPos(self.hwnd(), above.hwnd(), 0, 0, 0, 0, flags) };
    }
    /// Puts the window above those of its kind, without activating it.
    pub fn raise(self) {
        let flags = SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | SWP_NOOWNERZORDER | SWP_NOMOVE | SWP_NOSIZE;
        // SAFETY: call without pointer; a failure has no effect.
        unsafe { SetWindowPos(self.hwnd(), HWND_TOP, 0, 0, 0, 0, flags) };
    }
    /// Places a window of TabSpace itself, synchronously.
    pub fn place_own(self, r: Rect, z: ZOrder) {
        let (after, extra) = match z {
            ZOrder::Keep => (ptr::null_mut(), SWP_NOZORDER),
            ZOrder::Below(w) => (w.hwnd(), 0),
            ZOrder::Above(w) => self.just_above(w),
            ZOrder::Front => (HWND_TOPMOST, 0),
        };
        let flags = SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING | extra;
        // SAFETY: call without pointer on a window of this thread.
        unsafe { SetWindowPos(self.hwnd(), after, r.l, r.t, r.w(), r.h(), flags) };
    }
    /// Window after which this one goes to be just above `w`, and what to add to the flags.
    fn just_above(self, w: Self) -> (HWND, u32) {
        match above(w).next() {
            // Windows refuses to put a window after itself, and forgets its new place as well.
            Some(next) if next == self => (ptr::null_mut(), SWP_NOZORDER),
            next => (next.map_or(HWND_TOP, Self::hwnd), 0),
        }
    }
    pub fn refuses_activation(self) -> bool {
        self.long(GWL_EXSTYLE) & WS_EX_NOACTIVATE != 0
    }
    /// Lets a click activate a window of TabSpace, or not. To be decided before the click.
    pub fn allow_activation(self, on: bool) {
        if on == self.refuses_activation() {
            let ex = self.long(GWL_EXSTYLE) ^ WS_EX_NOACTIVATE;
            // SAFETY: changes a style of a window of this thread.
            unsafe { SetWindowLongPtrW(self.hwnd(), GWL_EXSTYLE, ex as isize) };
        }
    }
    pub fn show_async(self, cmd: i32) {
        // SAFETY: call without pointer, without waiting.
        unsafe { ShowWindowAsync(self.hwnd(), cmd) };
    }
    pub fn minimize(self) {
        self.show_async(SW_SHOWMINNOACTIVE);
    }
    /// Restores without activating.
    pub fn unminimize(self) {
        self.show_async(SW_SHOWNOACTIVATE);
    }
    /// The window that this one belongs to in the end, or itself.
    pub fn root_owner(self) -> Self {
        // SAFETY: an invalid window gives null.
        Self::from_hwnd(unsafe { GetAncestor(self.hwnd(), GA_ROOTOWNER) })
    }
    /// The dialog box that keeps this window from answering, or the window itself.
    ///
    /// Windows goes there after a click on a disabled window, but not when a program asks for that window: the keyboard
    /// would stay with a window that listens to nothing.
    pub fn answering(self) -> Self {
        if self.enabled() {
            return self;
        }
        // SAFETY: query without pointer.
        let popup = Self::from_hwnd(unsafe { GetWindow(self.hwnd(), GW_ENABLEDPOPUP) });
        if popup.0 != 0 && popup.visible() { popup } else { self }
    }
    pub fn activate(self) -> bool {
        // SAFETY: call without pointer.
        unsafe { SetForegroundWindow(self.answering().hwnd()) != 0 }
    }
    /// Same as the "close" button: the application keeps control and may ask for confirmation.
    pub fn request_close(self) {
        // SAFETY: message without pointer.
        unsafe { PostMessageW(self.hwnd(), WM_SYSCOMMAND, SC_CLOSE as usize, 0) };
    }

    /// An ordinary application window, as Alt+Tab would show.
    pub fn is_application(self) -> bool {
        !self.cloaked() && self.is_application_somewhere()
    }
    /// Same, on any virtual desktop. Windows also hides there windows that nobody ever sees, such as those of suspended
    /// applications: to be used only on windows known otherwise.
    pub fn is_application_somewhere(self) -> bool {
        // Asked of every window of the computer: nothing is allocated for it.
        let of_windows = |class: &[u16]| {
            ["Progman", "WorkerW", "Shell_TrayWnd", "TabSpaceMenu"]
                .iter()
                .any(|c| c.encode_utf16().eq(class.iter().copied()))
        };
        let ex = self.long(GWL_EXSTYLE);
        self.visible()
            && (self.owner().is_none() || ex & WS_EX_APPWINDOW != 0)
            && ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0
            && !of_windows(self.class_in(&mut [0; 128]))
            && !self.title_in(&mut [0; 2]).is_empty()
    }

    /// Reads the original state, to be written in the journal before any change.
    pub fn snapshot(self) -> Option<Entry> {
        let mut p = WINDOWPLACEMENT { length: mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        // SAFETY: `p.length` is set as the API requires.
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
            raised: false,
        })
    }
}

/// Puts a window back in its original state. False if it is no longer the same window.
pub fn restore(e: &Entry) -> bool {
    if !e.win.exists() || e.win.owner_ids().0 != e.pid || process_birth(e.pid) != Some(e.born) {
        return false;
    }
    if e.raised {
        e.win.set_topmost(false);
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
    // SAFETY: `p` is complete and `length` is set.
    unsafe { SetWindowPlacement(e.win.hwnd(), &p) };
    if e.show != Show::Minimized {
        put_back(e);
    }
    true
}

/// Sets the exact rectangle again: `SetWindowPlacement` rounds between screens of different densities.
///
/// If the original screen was unplugged, the window is brought back to the nearest one.
pub fn put_back(e: &Entry) {
    let title = Rect { b: e.rect.t + 30, ..e.rect };
    let r = if Monitor::shows(title) { e.rect } else { bring_into(e.rect, Monitor::at_rect(e.rect).work) };
    let flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_ASYNCWINDOWPOS;
    // SAFETY: call without pointer.
    unsafe { SetWindowPos(e.win.hwnd(), ptr::null_mut(), r.l, r.t, r.w(), r.h(), flags) };
}

/// Restores all the windows of the journal, then corrects those shifted by a change of density.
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

/// An ended process stays readable as long as a program keeps a handle to it.
fn process_ended(pid: u32) -> bool {
    // SAFETY: right to wait only; the handle is closed by `Handle`.
    let h = Handle(unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) });
    // SAFETY: valid handle, no waiting.
    !h.0.is_null() && unsafe { WaitForSingleObject(h.0, 0) } == WAIT_OBJECT_0
}

/// Creation date of a process, or `None` if it is out of reach.
pub fn process_birth(pid: u32) -> Option<u64> {
    let h = open_process(pid)?;
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: the four pointers aim at distinct FILETIMEs.
    let ok = unsafe { GetProcessTimes(h.0, a, b, c, d) } != 0;
    ok.then(|| u64::from(t[0].dwHighDateTime) << 32 | u64::from(t[0].dwLowDateTime))
}

pub(super) fn open_process(pid: u32) -> Option<Handle> {
    // SAFETY: limited read right; the handle is closed by `Handle`.
    let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    (!h.is_null()).then(|| Handle(h))
}

/// Longest path that Windows knows, in characters of 16 bits.
const LONGEST_PATH: usize = 32_768;

/// Full path of the executable.
pub fn process_path(pid: u32) -> Option<String> {
    let h = open_process(pid)?;
    let read = |b: &mut [u16]| {
        let mut n = b.len() as u32;
        // SAFETY: `n` contains the size of the buffer.
        let ok = unsafe { QueryFullProcessImageNameW(h.0, PROCESS_NAME_WIN32, b.as_mut_ptr(), &mut n) } != 0;
        ok.then(|| String::from_utf16_lossy(&b[..n as usize]))
    };
    // Windows does not say how long a path is, only that it does not fit.
    read(&mut [0; 520]).or_else(|| read(&mut vec![0; LONGEST_PATH]))
}

fn integrity(process: HANDLE) -> Option<u32> {
    let mut token: HANDLE = ptr::null_mut();
    // SAFETY: `token` is valid for writing.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let token = Handle(token);
    let mut buf = [0u64; 16];
    let mut len = 0;
    // SAFETY: buffer aligned on 8 bytes and larger than the label followed by its SID; the returned
    // pointers aim at this buffer, still alive while it is read.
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

/// True while a game has a screen for itself alone. Windows does not say which window it is.
pub fn exclusive_full_screen() -> bool {
    let mut state = 0;
    // SAFETY: Windows only writes one number into a variable of ours.
    let read = unsafe { SHQueryUserNotificationState(&mut state) } >= 0;
    read && state == QUNS_RUNNING_D3D_FULL_SCREEN
}

/// True if the process has more rights than we do: Windows will not let us move its windows.
pub fn is_elevated(pid: u32) -> bool {
    restricted_integrity(pid, false)
}

/// Bulk selection must not include elevated peers even if TabSpace itself runs elevated.
pub(crate) fn restricted_in_picker(pid: u32) -> bool {
    restricted_integrity(pid, true)
}

fn restricted_integrity(pid: u32, deny_high: bool) -> bool {
    const SECURITY_MANDATORY_HIGH_RID: u32 = 0x3000;
    // Ours never changes while we run.
    static MINE: OnceLock<Option<u32>> = OnceLock::new();
    // SAFETY: pseudo-handle of the current process, not to be closed.
    let mine = *MINE.get_or_init(|| integrity(unsafe { GetCurrentProcess() }));
    let theirs = open_process(pid).and_then(|h| integrity(h.0));
    match (mine, theirs) {
        (Some(m), Some(t)) => t > m || (deny_high && t >= SECURITY_MANDATORY_HIGH_RID),
        _ => true,
    }
}

impl Monitor {
    fn read(h: HMONITOR) -> Self {
        let mut i = MONITORINFO { cbSize: mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut x, mut y) = (96, 96);
        // SAFETY: initialized structures, pointers valid for writing.
        unsafe {
            GetMonitorInfoW(h, &mut i);
            GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        }
        Self { full: from_win32(i.rcMonitor), work: from_win32(i.rcWork), dpi: x }
    }
    pub fn at_rect(r: Rect) -> Self {
        let w = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        // SAFETY: always returns a screen with DEFAULTTONEAREST.
        Self::read(unsafe { MonitorFromRect(&w, MONITOR_DEFAULTTONEAREST) })
    }
    /// True if every screen has the same density: no window changes its size by going from one to another.
    pub fn same_density() -> bool {
        let mut all = Self::all().into_iter().map(|r| Self::at_rect(r).dpi);
        let first = all.next();
        all.all(|d| Some(d) == first)
    }
    /// Rectangles of every screen.
    pub fn all() -> Vec<Rect> {
        /// # Safety
        /// `r` is valid for reading, and `out` is what the caller gave to EnumDisplayMonitors.
        unsafe extern "system" fn add(_: HMONITOR, _: HDC, r: *mut RECT, out: LPARAM) -> i32 {
            // SAFETY: Windows gives a valid rectangle, and `out` is the vector below, alive during the call.
            unsafe { (*(out as *mut Vec<Rect>)).push(from_win32(*r)) };
            1
        }
        let mut out: Vec<Rect> = Vec::new();
        // SAFETY: the callback runs during the call only.
        unsafe { EnumDisplayMonitors(ptr::null_mut(), ptr::null(), Some(add), &raw mut out as LPARAM) };
        out
    }
    /// True if a screen shows at least a part of `r`.
    pub fn shows(r: Rect) -> bool {
        let w = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        // SAFETY: `w` lives during the call.
        !unsafe { MonitorFromRect(&w, MONITOR_DEFAULTTONULL) }.is_null()
    }
    pub fn at_point(x: i32, y: i32) -> Self {
        // SAFETY: always returns a screen with DEFAULTTONEAREST.
        Self::read(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
    }
}

pub fn cursor() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: `p` is valid for writing.
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Same, or nothing if Windows does not say: the computer is locked, or asks for an administrator.
pub fn pointer() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    // SAFETY: `p` is valid for writing.
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

/// Windows lets a program show a window in front only if it had the last input. A shortcut counts, a pointer that rests in a
/// corner does not: this movement of nothing says that the user did ask for something.
pub fn claim_front() {
    let nothing = INPUT { r#type: INPUT_MOUSE, ..Default::default() };
    // SAFETY: one complete structure, of the size given.
    unsafe { SendInput(1, &nothing, mem::size_of::<INPUT>() as i32) };
}

/// Where the mouse was when the message being handled was produced. A busy program handles it later, when
/// the mouse may be elsewhere.
pub fn message_cursor() -> (i32, i32) {
    // SAFETY: call without argument.
    let p = unsafe { GetMessagePos() };
    (i32::from(p as i16), i32::from((p >> 16) as i16))
}

/// True if a Windows key is pressed.
pub fn windows_key_down() -> bool {
    // SAFETY: call without pointer.
    [VK_LWIN, VK_RWIN].iter().any(|&k| unsafe { GetAsyncKeyState(k.into()) } < 0)
}

/// True while one of the keys held for `s`, apart from its last one, is still down.
pub fn still_held(s: Shortcut) -> bool {
    let down = |k: u16| {
        // SAFETY: call without pointer.
        unsafe { GetAsyncKeyState(k.into()) < 0 }
    };
    s.ctrl && down(VK_CONTROL) || s.alt && down(VK_MENU) || s.shift && down(VK_SHIFT) || s.win && windows_key_down()
}

/// Window of the desktop itself, behind all the others.
pub fn shell() -> Win {
    // SAFETY: call without arguments.
    Win::from_hwnd(unsafe { GetShellWindow() })
}
pub fn foreground() -> Win {
    // SAFETY: no argument.
    Win::from_hwnd(unsafe { GetForegroundWindow() })
}

/// Windows above `w`, from the closest one.
pub fn above(w: Win) -> impl Iterator<Item = Win> {
    // SAFETY: call without pointer; an invalid window gives null, which ends the walk.
    let up = |w: &Win| Some(Win::from_hwnd(unsafe { GetWindow(w.hwnd(), GW_HWNDPREV) })).filter(|w| w.0 != 0);
    // The order may change during the walk: a limit, rather than a chance to go round in circles.
    std::iter::successors(up(&w), up).take(1000)
}

/// Window seen at a point of the screen, ignoring those of `skip`.
pub fn top_at(x: i32, y: i32, skip: &[Win]) -> Option<Win> {
    struct Search<'a> {
        at: (i32, i32),
        skip: &'a [Win],
        found: Option<Win>,
    }
    /// # Safety
    /// `search` is what the caller gave to EnumWindows.
    unsafe extern "system" fn each(h: HWND, search: LPARAM) -> i32 {
        // SAFETY: `search` is the structure below, alive during the whole call.
        let s = unsafe { &mut *(search as *mut Search) };
        let w = Win::from_hwnd(h);
        let here = w.visible()
            && w.visible_rect().is_some_and(|r| r.contains(s.at.0, s.at.1))
            && !s.skip.contains(&w)
            && !w.click_through()
            && !w.cloaked();
        if here {
            s.found = Some(w);
        }
        i32::from(!here)
    }
    let mut search = Search { at: (x, y), skip, found: None };
    // SAFETY: EnumWindows is synchronous, `search` outlives the call.
    unsafe { EnumWindows(Some(each), (&raw mut search) as LPARAM) };
    search.found
}

/// Application windows, from top to bottom.
pub fn applications() -> Vec<Win> {
    let mut all = applications_somewhere();
    all.retain(|w| !w.cloaked());
    all
}

/// Windows that are not on screen but may be on another virtual desktop: see [`Win::is_application_somewhere`].
pub fn applications_elsewhere() -> Vec<Win> {
    let mut all = applications_somewhere();
    all.retain(|w| w.cloaked());
    all
}

fn applications_somewhere() -> Vec<Win> {
    /// # Safety
    /// `out` is what the caller gave to EnumWindows.
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` is the Vec given to EnumWindows below, alive during the whole call.
        let out = unsafe { &mut *(out as *mut Vec<Win>) };
        let w = Win::from_hwnd(h);
        if w.is_application_somewhere() {
            out.push(w);
        }
        1
    }
    let mut out: Vec<Win> = Vec::new();
    // SAFETY: EnumWindows is synchronous, `out` outlives the call.
    unsafe { EnumWindows(Some(each), (&raw mut out) as LPARAM) };
    let me = std::process::id();
    out.retain(|w| w.owner_ids().0 != me);
    out
}

/// Visible windows that belong to one of these without being one of them: dialogs, palettes of tools.
pub fn belongings(of: &[Win]) -> Vec<Win> {
    /// # Safety
    /// `out` is what the caller gave to EnumWindows.
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` is the Vec given to EnumWindows below, alive during the whole call.
        let out = unsafe { &mut *(out as *mut Vec<Win>) };
        let w = Win::from_hwnd(h);
        if w.visible() && w.owner().is_some() {
            out.push(w);
        }
        1
    }
    let mut out: Vec<Win> = Vec::new();
    // SAFETY: EnumWindows is synchronous, `out` outlives the call.
    unsafe { EnumWindows(Some(each), (&raw mut out) as LPARAM) };
    out.retain(|w| !of.contains(w) && of.contains(&w.root_owner()));
    out
}

/// True if Ctrl was held when the message being handled was sent.
pub fn ctrl_held() -> bool {
    // SAFETY: call without pointer.
    unsafe { GetKeyState(i32::from(VK_CONTROL)) < 0 }
}
/// Same for Shift.
pub fn shift_held() -> bool {
    // SAFETY: call without pointer.
    unsafe { GetKeyState(i32::from(VK_SHIFT)) < 0 }
}

/// True while a button of the mouse is held down, in any program: something is being dragged, or may soon be.
pub fn mouse_held() -> bool {
    // SAFETY: call without pointer. Both buttons are read: which one is the main one does not matter here.
    [VK_LBUTTON, VK_RBUTTON].iter().any(|&k| unsafe { GetAsyncKeyState(k.into()) } < 0)
}
