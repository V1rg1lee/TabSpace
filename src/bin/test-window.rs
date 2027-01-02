//! Test window of the bench: reports on its output what it really receives.
//!
//! `test-window <title> <x> <y> <w> <h> [min=WxH] [max=WxH] [fixed] [dpi-unaware] [own-title] [slow=MS]
//! [heavy=MS] [late=MS] [dpi-late=MS] [wavers=MS] [asks] [says-where] [takes] [captures] [refits] [returns] [drags=FILE] [background] [class=NAME]`
//!
//! Without argument, it opens as an application started by TabSpace does: a window of its own, somewhere, that nobody
//! else will close. It then ends by itself. The name of the program decides how it behaves: see [`started`].

// As the applications it stands for. With a console, Windows would open a terminal beside each one that TabSpace starts.
#![windows_subsystem = "windows"]

use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;
use std::{env, ptr};
use tabspace::model::geom::Rect;
use tabspace::platform::dropping::{self, COPIED, Carried};
use tabspace::platform::window::{self as win, Monitor, Win, wide};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_WINDOW, CreateSolidBrush, EndPaint, FillRect, InvalidateRect, PAINTSTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Ole::OleInitialize;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_RCONTROL;
use windows_sys::Win32::UI::Shell::{
    ExtractIconW, ILCreateFromPathW, ILFindLastID, ILFree, SHCreateDataObject, SHDoDragDrop,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, ClipCursor, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW,
    GWL_STYLE, GetClientRect, GetMessageW, GetWindowLongPtrW, GetWindowRect, HTCAPTION, HTCLIENT, IDC_ARROW, IDOK,
    IsIconic, KBDLLHOOKSTRUCT, KillTimer, LoadCursorW, MB_OK, MB_OKCANCEL, MINMAXINFO, MSG, MessageBoxW,
    PostQuitMessage, PostThreadMessageW, RegisterClassW, SIZE_MINIMIZED, SIZE_RESTORED, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetTimer, SetWindowDisplayAffinity,
    SetWindowLongPtrW, SetWindowPos, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WINDOWPOS, WM_ACTIVATE, WM_APP, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONDOWN, WM_MOUSEWHEEL, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_SIZE, WM_SYSKEYDOWN, WM_TIMER,
    WM_WINDOWPOSCHANGED, WM_WINDOWPOSCHANGING, WNDCLASSW, WS_CAPTION, WS_MINIMIZEBOX, WS_OVERLAPPEDWINDOW, WS_SYSMENU,
    WS_THICKFRAME, WS_VISIBLE,
};
use windows_sys::core::GUID;

#[derive(Debug, Default)]
struct Options {
    min: Option<(i32, i32)>,
    max: Option<(i32, i32)>,
    own_title_bar: bool,
    /// Time, in ms, during which the application freezes at each minimization or restoration.
    slow: u64,
    /// Milliseconds spent on every move, as a busy application does.
    heavy: u64,
    /// Step, in milliseconds, of the time it takes to follow a new density: until then it is where it was asked to be,
    /// with the old size.
    dpi_late: u64,
    wavers: u64,
    /// Work done once minimized, before Windows can announce it.
    late: u64,
    /// Asks a question before closing, as with an unsaved document.
    asks: bool,
    /// Says where it is when it closes, as an application that will open there again.
    says_where: bool,
    /// In full screen, keeps the keyboard and the pointer for itself, as the window of a virtual machine does.
    captures: bool,
    /// In full screen, decides of its own place, as the windows of Chromium do: see [`refit`].
    refits: bool,
    /// And comes back by itself when another window takes the front: see [`step_back`].
    returns: bool,
    /// File that a press on the window carries away, as the Explorer does.
    drags: Option<String>,
    /// Lets the folder copy in the background, as the Explorer does.
    background: bool,
}

const HANG: u32 = WM_APP + 7;
/// Another color, 0xBBGGRR.
const COLOR: u32 = WM_APP + 8;
/// Whether other programs may see the content, as for a protected video: 0, or a value of `SetWindowDisplayAffinity`.
const PROTECT: u32 = WM_APP + 9;
/// The bench asks for a full screen, `w` not 0, or for the end of it. Done by the window itself, as a film does.
const FULL: u32 = WM_APP + 10;
/// To the thread: the release key was pressed.
const RELEASE: u32 = WM_APP + 11;

/// Longest capture: whatever happens to the bench, the keyboard of the user comes back.
const LONGEST_CAPTURE: u32 = 20_000;
/// Timer that ends a capture. The other ones end the window.
const FREE: usize = 77;

static PAPER: AtomicU32 = AtomicU32::new(0);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// Hook of the capture, 0 if there is none.
static CAPTURE: AtomicIsize = AtomicIsize::new(0);

/// Full screen of a window that decides of its own place: [`NOT_FULL`], [`WHOLE`] or [`BEHIND`].
static FITS: AtomicU32 = AtomicU32::new(NOT_FULL);
const NOT_FULL: u32 = 0;
const WHOLE: u32 = 1;
/// Another window is in front: one pixel less, so that Windows shows its taskbar.
const BEHIND: u32 = 2;

static OPTIONS: OnceLock<Options> = OnceLock::new();

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let o = OPTIONS.get().expect("options read before the creation of the window");
    // SAFETY: `h`, `w` and `l` come from Windows; the pointers taken from `l` are those documented for
    // each message and are used only while it is handled.
    unsafe {
        match m {
            WM_CHAR if w == usize::from(b'!') => {
                MessageBoxW(h, wide("Dialog box of the test window").as_ptr(), wide("Dialog").as_ptr(), MB_OK);
            }
            WM_CLOSE if o.says_where => {
                let mut r = RECT::default();
                GetWindowRect(h, &mut r);
                println!("closed at {} {} {} {}", r.left, r.top, r.right, r.bottom);
                DestroyWindow(h);
                return 0;
            }
            WM_CLOSE if o.asks => {
                println!("asked to close");
                if MessageBoxW(h, wide("Save the document?").as_ptr(), wide("Dialog").as_ptr(), MB_OKCANCEL) == IDOK {
                    DestroyWindow(h);
                }
                return 0;
            }
            WM_CHAR => println!("key {}", char::from_u32(w as u32).unwrap_or('?')),
            WM_LBUTTONDOWN if o.drags.is_some() => {
                println!("carrying");
                // Windows runs the whole gesture here, until the release.
                println!("released effect={}", carry(h, o.drags.as_deref().unwrap_or(""), o.background));
                return 0;
            }
            WM_MOUSEWHEEL => println!("wheel {}", (w >> 16) as i16),
            WM_LBUTTONDOWN => println!("click {} {}", l as i16, (l >> 16) as i16),
            WM_GETMINMAXINFO => {
                let i = &mut *(l as *mut MINMAXINFO);
                if let Some((x, y)) = o.min {
                    i.ptMinTrackSize = POINT { x, y };
                }
                if let Some((x, y)) = o.max {
                    i.ptMaxTrackSize = POINT { x, y };
                }
                return 0;
            }
            // Title bar drawn by the application, as in Firefox or VS Code.
            WM_NCCALCSIZE if o.own_title_bar && w != 0 => {
                let r = &mut *(l as *mut RECT);
                let top = r.top;
                DefWindowProcW(h, m, w, l);
                r.top = top;
                return 0;
            }
            // Such applications tell Windows where that bar is, or the window could not be moved.
            WM_NCHITTEST if o.own_title_bar => {
                let mut r = RECT::default();
                GetWindowRect(h, &mut r);
                let hit = DefWindowProcW(h, m, w, l);
                let y = i32::from((l >> 16) as i16) - r.top;
                return if hit == HTCLIENT as LRESULT && y < 30 { HTCAPTION as LRESULT } else { hit };
            }
            WM_DPICHANGED => {
                // Longer each time, there and back, then from the start again: no moment is left out.
                static TIMES: AtomicU32 = AtomicU32::new(0);
                let n = u64::from(TIMES.fetch_add(1, Ordering::Relaxed) / 2 % 8);
                std::thread::sleep(std::time::Duration::from_millis(o.dpi_late * n));
                let r = &*(l as *const RECT);
                SetWindowPos(
                    h,
                    ptr::null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                return 0;
            }
            WM_SIZE => {
                if o.slow > 0 && (w == SIZE_MINIMIZED as usize || w == SIZE_RESTORED as usize) {
                    std::thread::sleep(std::time::Duration::from_millis(o.slow));
                }
                InvalidateRect(h, ptr::null(), 0);
            }
            WM_WINDOWPOSCHANGED if o.late > 0 && IsIconic(h) != 0 => {
                std::thread::sleep(std::time::Duration::from_millis(o.late));
            }
            WM_WINDOWPOSCHANGED if o.heavy > 0 => {
                std::thread::sleep(std::time::Duration::from_millis(o.heavy));
            }
            WM_PAINT => {
                let (mut p, mut r) = (PAINTSTRUCT::default(), RECT::default());
                let dc = BeginPaint(h, &mut p);
                GetClientRect(h, &mut r);
                FillRect(dc, &r, CreateSolidBrush(PAPER.load(Ordering::Relaxed)));
                EndPaint(h, &p);
                return 0;
            }
            // The bench asks for an application that stops responding, for `w` milliseconds.
            HANG => std::thread::sleep(std::time::Duration::from_millis(w as u64)),
            COLOR => {
                PAPER.store(w as u32, Ordering::Relaxed);
                InvalidateRect(h, ptr::null(), 0);
            }
            PROTECT => println!("protected {}", SetWindowDisplayAffinity(h, w as u32)),
            FULL => {
                FITS.store(NOT_FULL, Ordering::Relaxed);
                full_screen(h, w != 0);
                FITS.store(if o.refits && w != 0 { WHOLE } else { NOT_FULL }, Ordering::Relaxed);
                capture(h, w != 0);
                return 1;
            }
            WM_WINDOWPOSCHANGING if FITS.load(Ordering::Relaxed) == WHOLE => refit(h, &mut *(l as *mut WINDOWPOS)),
            // Slow to let itself be moved: what Windows does in two steps lasts.
            WM_WINDOWPOSCHANGING if o.wavers > 0 && (*(l as *const WINDOWPOS)).flags & SWP_NOMOVE == 0 => {
                std::thread::sleep(std::time::Duration::from_millis(o.wavers));
            }
            WM_ACTIVATE if o.returns && FITS.load(Ordering::Relaxed) != NOT_FULL => {
                step_back(h, w & 0xffff != 0, l as HWND)
            }
            // Given back when another window is chosen, and taken again on return.
            WM_ACTIVATE if o.captures => {
                let whole = Win::from_hwnd(h).rect().is_some_and(|r| Monitor::at_rect(r).full == r);
                capture(h, w & 0xffff != 0 && whole);
            }
            WM_TIMER if w == FREE => {
                capture(h, false);
                return 0;
            }
            WM_DESTROY => PostQuitMessage(0),
            WM_TIMER => {
                DestroyWindow(h);
            }
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}

/// In full screen, Chromium answers to a request that keeps it on its screen by covering this screen again. It judges
/// by the place asked for if the size comes with it, and otherwise by the place where the window still is: a move
/// without a size does nothing. Read in `HWNDMessageHandler::OnWindowPosChanging`, and measured with VS Code 1.151.
fn refit(h: HWND, p: &mut WINDOWPOS) {
    let Some(now) = Win::from_hwnd(h).rect() else { return };
    let complete = p.flags & (SWP_NOMOVE | SWP_NOSIZE) == 0;
    let asked = if complete { Rect::new(p.x, p.y, p.x + p.cx, p.y + p.cy) } else { now };
    let full = Monitor::at_rect(now).full;
    if Monitor::shows(asked) && Monitor::at_rect(asked).full == full {
        (p.x, p.y, p.cx, p.cy) = (full.l, full.t, full.w(), full.h());
        p.flags &= !(SWP_NOMOVE | SWP_NOSIZE);
    }
}

/// When another window of the same screen comes to the front, Chromium takes its whole screen again, less one pixel. A
/// window outside the screens counts for the main one: it comes back by itself. Not always: it depends on which window
/// is in front when it asks.
///
/// # Safety
/// `h` is a window of this thread.
unsafe fn step_back(h: HWND, active: bool, other: HWND) {
    let screen = |w: Win| match w.rect() {
        Some(r) if Monitor::shows(r) => Monitor::at_rect(r).full,
        _ => Monitor::at_point(0, 0).full,
    };
    let r = screen(Win::from_hwnd(h));
    let less = match (FITS.load(Ordering::Relaxed), active) {
        (WHOLE, false) => {
            let front = if other.is_null() { win::foreground() } else { Win::from_hwnd(other) };
            if screen(front) != r {
                return;
            }
            FITS.store(BEHIND, Ordering::Relaxed);
            1
        }
        (BEHIND, true) => 0,
        _ => return,
    };
    // SAFETY: window of this thread, no pointer is given.
    unsafe { SetWindowPos(h, ptr::null_mut(), r.l, r.t, r.w(), r.h() - less, SWP_NOZORDER | SWP_NOACTIVATE) };
    if active {
        FITS.store(WHOLE, Ordering::Relaxed);
    }
}

/// Keeps the keyboard and the pointer, or gives them back.
///
/// # Safety
/// `h` is a window of this thread.
unsafe fn capture(h: HWND, on: bool) {
    if !OPTIONS.get().is_some_and(|o| o.captures) || on == (CAPTURE.load(Ordering::Relaxed) != 0) {
        return;
    }
    // SAFETY: the hook is run by the message loop of this thread, and removed once. The rectangle is alive.
    unsafe {
        if on {
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(swallow), GetModuleHandleW(ptr::null()), 0);
            CAPTURE.store(hook as isize, Ordering::Relaxed);
            let mut r = RECT::default();
            GetWindowRect(h, &mut r);
            ClipCursor(&r);
            SetTimer(h, FREE, LONGEST_CAPTURE, None);
            println!("captured");
        } else {
            UnhookWindowsHookEx(CAPTURE.swap(0, Ordering::Relaxed) as _);
            ClipCursor(ptr::null());
            KillTimer(h, FREE);
            println!("released");
        }
    }
}

/// Every key goes to the "guest". The right Ctrl key, alone, gives the keyboard back, as in VirtualBox.
///
/// # Safety
/// Called by Windows only, with the parameters of this hook.
unsafe extern "system" fn swallow(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: documented structure of this hook. Nothing is kept of it.
    unsafe {
        if code < 0 {
            return CallNextHookEx(ptr::null_mut(), code, w, l);
        }
        let k = &*(l as *const KBDLLHOOKSTRUCT);
        if k.vkCode == u32::from(VK_RCONTROL) {
            if w as u32 == WM_KEYUP {
                PostThreadMessageW(GetCurrentThreadId(), RELEASE, 0, 0);
            }
        } else if w as u32 == WM_KEYDOWN || w as u32 == WM_SYSKEYDOWN {
            println!("guest key {}", k.vkCode);
        }
    }
    1
}

/// Takes the whole screen without a frame, or goes back.
///
/// # Safety
/// `h` is a window of this thread.
unsafe fn full_screen(h: HWND, on: bool) {
    static BEFORE: Mutex<Option<Rect>> = Mutex::new(None);
    let mut before = BEFORE.lock().unwrap_or_else(PoisonError::into_inner);
    let to = if on {
        *before = Win::from_hwnd(h).rect();
        before.map(|r| Monitor::at_rect(r).full)
    } else {
        before.take()
    };
    let Some(r) = to else { return };
    let frame = (WS_CAPTION | WS_THICKFRAME) as isize;
    // SAFETY: window of this thread, no pointer is given.
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE);
        SetWindowLongPtrW(h, GWL_STYLE, if on { style & !frame } else { style | frame });
        let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
        SetWindowPos(h, ptr::null_mut(), r.l, r.t, r.w(), r.h(), flags);
    }
}

/// Carries files, separated by `|`, as the Explorer does, and gives what was done with it: 0 for nothing, 1 for a copy.
///
/// # Safety
/// `h` is a window of this thread, on which OLE is ready.
unsafe fn carry(h: HWND, file: &str, background: bool) -> u32 {
    /// IDataObject.
    const DATA: GUID = GUID::from_u128(0x0000010e_0000_0000_c000_000000000046);
    type Release = unsafe extern "system" fn(*mut c_void) -> u32;
    let (mut data, mut done) = (ptr::null_mut::<c_void>(), 0);
    // SAFETY: the list and the object are freed once, after use. Release is at index 2 of any COM object.
    unsafe {
        // Given by their folder and their place in it: folders refuse what comes without.
        let folder = ILCreateFromPathW(
            wide(file.split('|').next().and_then(|f| f.rsplit_once('\\')).map_or("", |f| f.0)).as_ptr(),
        );
        let items: Vec<_> = file.split('|').map(|f| ILCreateFromPathW(wide(f).as_ptr()).cast_const()).collect();
        if folder.is_null() || items.iter().any(|i| i.is_null()) {
            return u32::MAX;
        }
        let names: Vec<_> = items.iter().map(|i| ILFindLastID(*i).cast_const()).collect();
        if SHCreateDataObject(folder, names.len() as u32, names.as_ptr(), ptr::null_mut(), &DATA, &mut data) < 0 {
            return u32::MAX;
        }
        let given = if background { lent::lend(data) } else { data };
        // Everything is offered, moving included: only the target decides.
        SHDoDragDrop(h, given, ptr::null_mut(), 1 | 2 | 4, &mut done);
        (*data.cast::<*const Release>()).add(2).read()(data);
        items.iter().for_each(|i| ILFree(*i));
        ILFree(folder);
    }
    done
}

/// An object that lets the folder file in the background, as the one of the Explorer does. Those that Windows gives to a
/// program never do. It passes everything else on to one of them.
mod lent {
    use super::{GUID, c_void, ptr};
    use std::cell::Cell;

    type Raw = *mut c_void;
    const UNKNOWN: u128 = 0x00000000_0000_0000_c000_000000000046;
    const DATA: u128 = 0x0000010e_0000_0000_c000_000000000046;
    /// IDataObjectAsyncCapability.
    const ASYNC: u128 = 0x3d8b0590_f691_11d2_8ea9_006097df5bd4;
    const NO_INTERFACE: i32 = 0x8000_4002_u32.cast_signed();
    const NO_ADVICE: i32 = 0x8004_0003_u32.cast_signed();

    /// Seen as one interface or the other, by the address of its table. Used by the thread of the window only: Windows
    /// brings the calls of other programs there.
    #[repr(C)]
    struct Lent {
        data: *const [usize; 12],
        background: *const [usize; 8],
        inner: Raw,
        on: Cell<i32>,
        busy: Cell<i32>,
    }

    /// Never freed: a test window carries a few times at most.
    ///
    /// # Safety
    /// `inner` is a valid IDataObject of this thread.
    pub unsafe fn lend(inner: Raw) -> Raw {
        let data = [
            query as *const () as usize,
            count as *const () as usize,
            count as *const () as usize,
            pass::<3> as *const () as usize,
            pass::<4> as *const () as usize,
            pass::<5> as *const () as usize,
            pass::<6> as *const () as usize,
            pass::<7> as *const () as usize,
            pass::<8> as *const () as usize,
            refuse as *const () as usize,
            refuse as *const () as usize,
            refuse as *const () as usize,
        ];
        let background = [
            query_background as *const () as usize,
            count as *const () as usize,
            count as *const () as usize,
            set_mode as *const () as usize,
            mode as *const () as usize,
            start as *const () as usize,
            in_operation as *const () as usize,
            end as *const () as usize,
        ];
        // SAFETY: AddRef, at index 1 of any COM object: the inner one lives as long as this one.
        unsafe { (*inner.cast::<*const unsafe extern "system" fn(Raw) -> u32>()).add(1).read()(inner) };
        let it = Lent {
            data: Box::leak(Box::new(data)),
            background: Box::leak(Box::new(background)),
            inner,
            on: Cell::new(1),
            busy: Cell::new(0),
        };
        ptr::from_mut(Box::leak(Box::new(it))).cast()
    }

    // SAFETY, for all that follows: Windows calls these with the address that it was given, and valid places for answers.

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn query(this: Raw, iid: *const GUID, out: *mut Raw) -> i32 {
        // SAFETY: see above.
        unsafe {
            let i = &*iid;
            let asked = u128::from(i.data1) << 96
                | u128::from(i.data2) << 80
                | u128::from(i.data3) << 64
                | u128::from(u64::from_be_bytes(i.data4));
            *out = match asked {
                UNKNOWN | DATA => this,
                ASYNC => (&raw mut (*this.cast::<Lent>()).background).cast(),
                _ => ptr::null_mut(),
            };
            if (*out).is_null() { NO_INTERFACE } else { 0 }
        }
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe fn whole<'a>(this: Raw) -> &'a Lent {
        // SAFETY: see above.
        unsafe { &*this.byte_sub(std::mem::offset_of!(Lent, background)).cast::<Lent>() }
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn query_background(this: Raw, iid: *const GUID, out: *mut Raw) -> i32 {
        // SAFETY: see above.
        unsafe { query(ptr::from_ref(whole(this)).cast_mut().cast(), iid, out) }
    }

    extern "system" fn count(_: Raw) -> u32 {
        1
    }

    /// GetData, GetDataHere, QueryGetData, GetCanonicalFormatEtc, SetData, EnumFormatEtc: three arguments at most, each of
    /// them in a register.
    ///
    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn pass<const I: usize>(this: Raw, a: usize, b: usize, c: usize) -> i32 {
        type Call = unsafe extern "system" fn(Raw, usize, usize, usize) -> i32;
        // SAFETY: see above.
        unsafe {
            let inner = (*this.cast::<Lent>()).inner;
            (*inner.cast::<*const Call>()).add(I).read()(inner, a, b, c)
        }
    }

    extern "system" fn refuse(_: Raw) -> i32 {
        NO_ADVICE
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn set_mode(this: Raw, on: i32) -> i32 {
        // SAFETY: see above.
        unsafe { whole(this) }.on.set(on);
        0
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn mode(this: Raw, on: *mut i32) -> i32 {
        // SAFETY: see above.
        unsafe { *on = whole(this).on.get() };
        0
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn start(this: Raw, _: Raw) -> i32 {
        // SAFETY: see above.
        unsafe { whole(this) }.busy.set(1);
        0
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn in_operation(this: Raw, busy: *mut i32) -> i32 {
        // SAFETY: see above.
        unsafe { *busy = whole(this).busy.get() };
        0
    }

    /// # Safety
    /// Called by Windows, with the address that it was given, and places valid for its answers.
    unsafe extern "system" fn end(this: Raw, _: i32, _: Raw, effect: u32) -> i32 {
        // SAFETY: see above.
        unsafe { whole(this) }.busy.set(0);
        println!("filed effect={effect}");
        0
    }
}

fn hear(c: Carried) -> u32 {
    if let Carried::Dropped(..) = c {
        println!("received");
    }
    COPIED
}

fn pair(s: &str) -> Option<(i32, i32)> {
    let (a, b) = s.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

/// Arguments of a program started without any. `test-splash` announces itself with another window first, `test-silent`
/// never shows anything, `test-single` shows its window again if it is already open, as many applications do.
fn started(me: String) -> Vec<String> {
    let stem = Path::new(&me).file_stem().and_then(|s| s.to_str()).unwrap_or("test").to_owned();
    // Longer than any test: a last resort if the bench is killed.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(100));
        std::process::exit(0);
    });
    if stem == "test-silent" {
        std::thread::sleep(Duration::from_secs(40));
        std::process::exit(0);
    }
    if stem == "test-single" {
        // SAFETY: texts alive during the calls; an absent window gives null.
        unsafe {
            let open = FindWindowW(wide("TabSpaceTestWindow").as_ptr(), wide("Single").as_ptr());
            if !open.is_null() {
                SetForegroundWindow(open);
                std::process::exit(0);
            }
        }
    }
    let flag = if stem == "test-splash" { "splash" } else { "own-title" };
    [me, stem].into_iter().chain(["700", "360", "640", "400", flag].map(str::to_owned)).collect()
}

fn main() {
    tabspace::platform::system::trust_windows_only();
    let mut a: Vec<String> = env::args().collect();
    if a.len() == 1 {
        a = started(a.remove(0));
    }
    let [_, title, x, y, w, h, flags @ ..] = a.as_slice() else {
        eprintln!(
            "usage: test-window <title> <x> <y> <w> <h> [min=WxH] [max=WxH] [fixed] [dpi-unaware] [own-title] [slow=MS] [heavy=MS] [late=MS] [dpi-late=MS] [wavers=MS] [asks] [says-where] [takes] [captures] [refits] [returns] [drags=FILE] [background] [class=NAME]"
        );
        std::process::exit(2);
    };
    let has = |f: &str| flags.iter().any(|x| x == f);
    let value = |k: &str| flags.iter().find_map(|x| x.strip_prefix(k)).and_then(pair);
    let seed = title.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b.into()));
    let options = Options {
        min: value("min="),
        max: value("max="),
        own_title_bar: has("own-title"),
        asks: has("asks"),
        says_where: has("says-where"),
        captures: has("captures"),
        refits: has("refits"),
        returns: has("returns"),
        drags: flags.iter().find_map(|x| x.strip_prefix("drags=")).map(str::to_owned),
        background: has("background"),
        slow: flags.iter().find_map(|x| x.strip_prefix("slow=")?.parse().ok()).unwrap_or(0),
        wavers: flags.iter().find_map(|x| x.strip_prefix("wavers=")?.parse().ok()).unwrap_or(0),
        dpi_late: flags.iter().find_map(|x| x.strip_prefix("dpi-late=")?.parse().ok()).unwrap_or(0),
        late: flags.iter().find_map(|x| x.strip_prefix("late=")?.parse().ok()).unwrap_or(0),
        heavy: flags.iter().find_map(|x| x.strip_prefix("heavy=")?.parse().ok()).unwrap_or(0),
    };
    PAPER.store(if has("plain") { 0x5c_4a3e } else { seed & 0x7f_7f7f | 0x40_4040 }, Ordering::Relaxed);
    OPTIONS.set(options).expect("options set only once");
    let n: Vec<i32> = [x, y, w, h].iter().map(|v| v.parse().expect("integer position")).collect();
    let class = flags.iter().find_map(|x| x.strip_prefix("class=")).unwrap_or("TabSpaceTestWindow");
    let (class, title) = (wide(class), wide(title));
    // SAFETY: class and texts alive during the calls; standard message loop.
    unsafe {
        if !has("dpi-unaware") {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let c = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hIcon: match flags.iter().find_map(|x| x.strip_prefix("icon=")?.parse().ok()) {
                Some(i) => ExtractIconW(ptr::null_mut(), wide("imageres.dll").as_ptr(), i),
                None => ptr::null_mut(),
            },
            hbrBackground: (COLOR_WINDOW as usize + 1) as _,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&c);
        if has("splash") {
            let c = wide("TabSpaceTestSplash");
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: c.as_ptr(), ..Default::default() });
            let (none, style) = (ptr::null_mut(), WS_CAPTION | WS_SYSMENU | WS_VISIBLE);
            let s =
                CreateWindowExW(0, c.as_ptr(), c.as_ptr(), style, 800, 420, 360, 200, none, none, none, ptr::null());
            // It destroys itself, which ends this loop.
            SetTimer(s, 1, 1200, None);
            pump();
        }
        let style = if has("fixed") { WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX } else { WS_OVERLAPPEDWINDOW };
        let win = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            style | WS_VISIBLE,
            n[0],
            n[1],
            n[2],
            n[3],
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        if has("takes") {
            dropping::listen(hear);
            dropping::watch(Win(win as isize));
        } else if flags.iter().any(|x| x.starts_with("drags=")) {
            OleInitialize(ptr::null());
        }
        WINDOW.store(win as isize, Ordering::Relaxed);
        println!("{}", win as isize);
        pump();
    }
}

fn pump() {
    let mut m = MSG::default();
    // SAFETY: standard message loop, over a complete structure.
    unsafe {
        while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {
            if m.hwnd.is_null() && m.message == RELEASE {
                capture(WINDOW.load(Ordering::Relaxed) as HWND, false);
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
