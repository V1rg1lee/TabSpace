//! Fenêtre cobaye du banc d'essai : signale sur sa sortie ce qu'elle reçoit réellement.
//!
//! `cobaye <titre> <x> <y> <l> <h> [min=LxH] [max=LxH] [fixe] [ancien] [perso] [lent=MS]`

use std::{env, ptr, sync::OnceLock};
use tabspace::platform::window::wide;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_WINDOW, CreateSolidBrush, EndPaint, FillRect, InvalidateRect, PAINTSTRUCT,
};
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, IDC_ARROW, LoadCursorW, MB_OK,
    MINMAXINFO, MSG, MessageBoxW, PostQuitMessage, RegisterClassW, SIZE_MINIMIZED, SIZE_RESTORED, SWP_NOACTIVATE,
    SWP_NOZORDER, SetWindowPos, TranslateMessage, WM_APP, WM_CHAR, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO,
    WM_LBUTTONDOWN, WM_NCCALCSIZE, WM_PAINT, WM_SIZE, WM_WINDOWPOSCHANGED, WNDCLASSW, WS_CAPTION, WS_MINIMIZEBOX,
    WS_OVERLAPPEDWINDOW, WS_SYSMENU, WS_VISIBLE,
};

#[derive(Debug, Default)]
struct Options {
    min: Option<(i32, i32)>,
    max: Option<(i32, i32)>,
    own_title_bar: bool,
    /// Durée, en ms, pendant laquelle l'application se fige à chaque réduction ou retour.
    slow: u64,
    /// Milliseconds spent on every move, as a busy application does.
    heavy: u64,
    color: u32,
}

const HANG: u32 = WM_APP + 7;

static OPTIONS: OnceLock<Options> = OnceLock::new();

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let o = OPTIONS.get().expect("options lues avant la création de la fenêtre");
    // SAFETY: `h`, `w` et `l` viennent de Windows ; les pointeurs tirés de `l` sont ceux que
    // documente chaque message et ne servent que pendant son traitement.
    unsafe {
        match m {
            WM_CHAR if w == usize::from(b'!') => {
                MessageBoxW(h, wide("Boîte de dialogue du cobaye").as_ptr(), wide("Dialogue").as_ptr(), MB_OK);
            }
            WM_CHAR => println!("touche {}", char::from_u32(w as u32).unwrap_or('?')),
            WM_LBUTTONDOWN => println!("clic {} {}", l as i16, (l >> 16) as i16),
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
            // Barre de titre propre à l'application, comme Firefox ou VS Code.
            WM_NCCALCSIZE if o.own_title_bar && w != 0 => {
                let r = &mut *(l as *mut RECT);
                let top = r.top;
                DefWindowProcW(h, m, w, l);
                r.top = top;
                return 0;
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
            WM_WINDOWPOSCHANGED if o.heavy > 0 => {
                std::thread::sleep(std::time::Duration::from_millis(o.heavy));
            }
            WM_PAINT => {
                let (mut p, mut r) = (PAINTSTRUCT::default(), RECT::default());
                let dc = BeginPaint(h, &mut p);
                GetClientRect(h, &mut r);
                FillRect(dc, &r, CreateSolidBrush(o.color));
                EndPaint(h, &p);
                return 0;
            }
            // The bench asks for an application that stops responding, for `w` milliseconds.
            HANG => std::thread::sleep(std::time::Duration::from_millis(w as u64)),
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
        eprintln!("usage : cobaye <titre> <x> <y> <l> <h> [min=LxH] [max=LxH] [fixe] [ancien] [perso] [lent=MS]");
        std::process::exit(2);
    };
    let has = |f: &str| flags.iter().any(|x| x == f);
    let value = |k: &str| flags.iter().find_map(|x| x.strip_prefix(k)).and_then(pair);
    let seed = title.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b.into()));
    let options = Options {
        min: value("min="),
        max: value("max="),
        own_title_bar: has("perso"),
        slow: flags.iter().find_map(|x| x.strip_prefix("lent=")?.parse().ok()).unwrap_or(0),
        heavy: flags.iter().find_map(|x| x.strip_prefix("heavy=")?.parse().ok()).unwrap_or(0),
        color: seed & 0x7f_7f7f | 0x40_4040,
    };
    OPTIONS.set(options).expect("options fixées une seule fois");
    let n: Vec<i32> = [x, y, w, h].iter().map(|v| v.parse().expect("position entière")).collect();
    let (class, title) = (wide("TabSpaceCobaye"), wide(title));
    // SAFETY: classe et textes vivants pendant les appels ; boucle de messages standard.
    unsafe {
        if !has("ancien") {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let c = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW as usize + 1) as _,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&c);
        let style = if has("fixe") { WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX } else { WS_OVERLAPPEDWINDOW };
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
