//! Question of one program of TabSpace to the running one, and its answer: two window messages, on this computer, in this
//! session, for this user.

use super::window::{Handle, Win, wide};
use crate::model::line::{Code, LONGEST};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use std::{mem, ptr};
use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Security::{EqualSid, GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, HWND_MESSAGE, MSG, MSGFLT_ALLOW,
    MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, RegisterClassW, SMTO_ABORTIFHUNG, SMTO_BLOCK,
    SendMessageTimeoutW, WM_COPYDATA, WNDCLASSW,
};

/// Mark of a question, and of its answer. 0 is an order of the versions before 0.5.2.
pub const QUESTION: usize = 1;
const ANSWER: usize = 2;
const CLASS: &str = "TabSpaceAnswer";
/// Longest answer accepted, in bytes.
const MOST: usize = 1 << 20;

thread_local!(static ANSWERED: RefCell<Option<String>> = const { RefCell::new(None) });

/// Text of a WM_COPYDATA, if it is not longer than `most` bytes and is really text.
///
/// # Safety
/// `l` is the parameter of a WM_COPYDATA being handled.
pub unsafe fn text_of(l: LPARAM, most: usize) -> Option<(usize, String)> {
    // SAFETY: for WM_COPYDATA, `l` points to a COPYDATASTRUCT valid during the message, and Windows copied its content.
    let (mark, bytes) = unsafe {
        let d = &*(l as *const COPYDATASTRUCT);
        if d.lpData.is_null() || d.cbData as usize > most {
            return None;
        }
        (d.dwData, std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize))
    };
    Some((mark, std::str::from_utf8(bytes).ok()?.to_owned()))
}

fn copy(to: HWND, from: HWND, mark: usize, text: &str, ms: u32) -> bool {
    let d = COPYDATASTRUCT { dwData: mark, cbData: text.len() as u32, lpData: text.as_ptr().cast_mut().cast() };
    let mut out = 0;
    // SAFETY: `d` and `text` live during the synchronous send.
    unsafe {
        let flags = SMTO_ABORTIFHUNG | SMTO_BLOCK;
        SendMessageTimeoutW(to, WM_COPYDATA, from as usize, (&raw const d) as isize, flags, ms, &mut out) != 0
            && out != 0
    }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
unsafe extern "system" fn answer_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_COPYDATA {
        // SAFETY: parameter of the message being handled.
        let text = unsafe { text_of(l, MOST) };
        return match text {
            Some((ANSWER, text)) => {
                ANSWERED.with(|a| *a.borrow_mut() = Some(text));
                1
            }
            _ => 0,
        };
    }
    // SAFETY: arguments received as they are from Windows.
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// Asks the running TabSpace, and waits for its answer: a code, and a text.
pub fn ask(control: Win, text: &str, patience: Duration) -> Option<(Code, String)> {
    let class = wide(CLASS);
    // SAFETY: strings alive during the calls; the window belongs to this thread and dies with this short program.
    let mine = unsafe {
        let module = GetModuleHandleW(ptr::null());
        let c = WNDCLASSW {
            lpfnWndProc: Some(answer_proc),
            hInstance: module,
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        RegisterClassW(&c);
        let w = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            ptr::null_mut(),
            module,
            ptr::null(),
        );
        // From a prompt run as administrator, Windows would stop the answer.
        ChangeWindowMessageFilterEx(w, WM_COPYDATA, MSGFLT_ALLOW, ptr::null_mut());
        w
    };
    if mine.is_null() || text.len() > LONGEST || !copy(control.hwnd(), mine, QUESTION, text, 3000) {
        return None;
    }
    let end = Instant::now() + patience;
    loop {
        if let Some(all) = ANSWERED.with(|a| a.borrow_mut().take()) {
            let (code, text) = all.split_once('\n')?;
            return Some((Code::from_number(code.parse().ok()?)?, text.to_owned()));
        }
        let left = end.checked_duration_since(Instant::now())?;
        let mut m = MSG::default();
        // SAFETY: `m` is filled by Windows before it is used; no handle is waited for.
        unsafe {
            MsgWaitForMultipleObjects(0, ptr::null(), 0, left.as_millis() as u32 + 1, QS_ALLINPUT);
            while PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&m);
            }
        }
    }
}

/// Answers a program that asked.
pub fn answer(to: Win, code: Code, text: &str) {
    copy(to.hwnd(), ptr::null_mut(), ANSWER, &format!("{}\n{text}", code as u8), 1000);
}

/// True if this window waits for an answer, in a program of the same user.
pub fn may_ask(from: Win) -> bool {
    from.class() == CLASS && same_user(from.owner_ids().0)
}

/// User of a process, as Windows writes it.
fn user_of(pid: u32) -> Option<Vec<u64>> {
    // SAFETY: rights to read only; the handles are closed by `Handle`; the size is given by Windows, and the buffer is
    // aligned for the structure at its start.
    unsafe {
        let process = Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid));
        let mut token: HANDLE = ptr::null_mut();
        if process.0.is_null() || OpenProcessToken(process.0, TOKEN_QUERY, &mut token) == 0 {
            return None;
        }
        let token = Handle(token);
        let mut size = 0;
        GetTokenInformation(token.0, TokenUser, ptr::null_mut(), 0, &mut size);
        let mut room = vec![0u64; (size as usize).max(mem::size_of::<TOKEN_USER>()).div_ceil(8)];
        let bytes = (room.len() * 8) as u32;
        (GetTokenInformation(token.0, TokenUser, room.as_mut_ptr().cast(), bytes, &mut size) != 0).then_some(room)
    }
}

/// True if a process runs for the user of this one. What cannot be known counts as another user.
fn same_user(pid: u32) -> bool {
    // SAFETY: call without argument.
    let own = unsafe { GetCurrentProcessId() };
    let (Some(a), Some(b)) = (user_of(own), user_of(pid)) else { return false };
    // SAFETY: both buffers hold a TOKEN_USER written by Windows, whose identifier is in the same buffer.
    unsafe {
        let sid = |room: &Vec<u64>| (*room.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        EqualSid(sid(&a), sid(&b)) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_same_user_may_ask() {
        assert!(same_user(std::process::id()));
        // System process: another user, or nothing that can be read.
        assert!(!same_user(4) && !same_user(0));
        assert!(!may_ask(Win(0)));
    }
}
