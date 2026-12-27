//! Test window of the bench: reports on its output what it really receives.
//!
//! `test-window <title> <x> <y> <w> <h> [min=WxH] [max=WxH] [fixed] [dpi-unaware] [own-title] [slow=MS]
//! [heavy=MS] [late=MS] [class=NAME]`

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, ptr};
use tabspace::platform::window::wide;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_WINDOW, CreateSolidBrush, EndPaint, FillRect, InvalidateRect, PAINTSTRUCT,
};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::Shell::ExtractIconW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, GetWindowRect, HTCAPTION, HTCLIENT,
    IDC_ARROW, IsIconic, LoadCursorW, MB_OK, MINMAXINFO, MSG, MessageBoxW, PostQuitMessage, RegisterClassW,
    SIZE_MINIMIZED, SIZE_RESTORED, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowDisplayAffinity, SetWindowPos,
    TranslateMessage, WM_APP, WM_CHAR, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO, WM_LBUTTONDOWN, WM_NCCALCSIZE,
    WM_NCHITTEST, WM_PAINT, WM_SIZE, WM_WINDOWPOSCHANGED, WNDCLASSW, WS_CAPTION, WS_MINIMIZEBOX, WS_OVERLAPPEDWINDOW,
    WS_SYSMENU, WS_VISIBLE,
};

#[derive(Debug, Default)]
struct Options {
    min: Option<(i32, i32)>,
    max: Option<(i32, i32)>,
    own_title_bar: bool,
    /// Time, in ms, during which the application freezes at each minimization or restoration.
    slow: u64,
    /// Milliseconds spent on every move, as a busy application does.
    heavy: u64,
    /// Work done once minimized, before Windows can announce it.
    late: u64,
}

const HANG: u32 = WM_APP + 7;
/// Another color, 0xBBGGRR.
const COLOR: u32 = WM_APP + 8;
/// Whether other programs may see the content, as for a protected video: 0, or a value of `SetWindowDisplayAffinity`.
const PROTECT: u32 = WM_APP + 9;

static PAPER: AtomicU32 = AtomicU32::new(0);

static OPTIONS: OnceLock<Options> = OnceLock::new();

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let o = OPTIONS.get().expect("options read before the creation of the window");
    // SAFETY: `h`, `w` and `l` come from Windows; the pointers taken from `l` are those documented for
    // each message and are used only while it is handled.
    unsafe {
        match m {
            WM_CHAR if w == usize::from(b'!') => {
                MessageBoxW(h, wide("Dialog box of the test window").as_ptr(), wide("Dialog").as_ptr(), MB_OK);
            }
            WM_CHAR => println!("key {}", char::from_u32(w as u32).unwrap_or('?')),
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
            WM_DESTROY => PostQuitMessage(0),
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}

fn pair(s: &str) -> Option<(i32, i32)> {
    let (a, b) = s.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn main() {
    let a: Vec<String> = env::args().collect();
    let [_, title, x, y, w, h, flags @ ..] = a.as_slice() else {
        eprintln!(
            "usage: test-window <title> <x> <y> <w> <h> [min=WxH] [max=WxH] [fixed] [dpi-unaware] [own-title] [slow=MS] [heavy=MS] [late=MS] [class=NAME]"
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
        slow: flags.iter().find_map(|x| x.strip_prefix("slow=")?.parse().ok()).unwrap_or(0),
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
        println!("{}", win as isize);
        let mut m = MSG::default();
        while GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
