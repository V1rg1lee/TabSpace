//! State and layout of the keyboard.

use crate::model::input::Held;
use crate::model::shortcut::Shortcut;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, MAPVK_VK_TO_VSC_EX, MapVirtualKeyExW, ToUnicodeEx, VK_CONTROL,
    VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};

/// Keys held when the present message was sent.
pub fn held() -> Held {
    // SAFETY: call without pointer.
    let down = |k: u16| unsafe { GetKeyState(i32::from(k)) } < 0;
    Held { ctrl: down(VK_CONTROL), alt: down(VK_MENU), shift: down(VK_SHIFT), win: down(VK_LWIN) || down(VK_RWIN) }
}

/// Keys held now, whatever the window that has the keyboard.
pub fn held_now() -> Held {
    Held {
        ctrl: is_down(VK_CONTROL),
        alt: is_down(VK_MENU),
        shift: is_down(VK_SHIFT),
        win: is_down(VK_LWIN) || is_down(VK_RWIN),
    }
}

/// True while every key of a shortcut is held.
pub fn is_held(s: Shortcut) -> bool {
    let h = held_now();
    is_down(s.key) && (!s.ctrl || h.ctrl) && (!s.alt || h.alt) && (!s.shift || h.shift) && (!s.win || h.win)
}

fn is_down(vk: u16) -> bool {
    // SAFETY: call without pointer.
    unsafe { GetAsyncKeyState(vk.into()) < 0 }
}

/// What this key types with AltGr on the keyboard in use. Windows takes AltGr for Ctrl+Alt.
pub fn altgr_char(vk: u16) -> Option<char> {
    /// Leaves the dead keys of the user as they are.
    const KEEP_STATE: u32 = 4;
    let mut state = [0u8; 256];
    state[usize::from(VK_CONTROL)] = 0x80;
    state[usize::from(VK_MENU)] = 0x80;
    let mut out = [0u16; 8];
    // SAFETY: buffers alive during the calls, with their real sizes.
    let n = unsafe {
        let layout = GetKeyboardLayout(0);
        let scan = MapVirtualKeyExW(vk.into(), MAPVK_VK_TO_VSC_EX, layout);
        ToUnicodeEx(vk.into(), scan, state.as_ptr(), out.as_mut_ptr(), out.len() as i32, KEEP_STATE, layout)
    };
    // A negative number is a dead key: it types something too.
    let n = n.unsigned_abs() as usize;
    char::decode_utf16(out[..n.min(out.len())].iter().copied()).next()?.ok().filter(|c| !c.is_control())
}
