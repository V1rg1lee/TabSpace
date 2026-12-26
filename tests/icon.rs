//! The logo must be inside the executable: Explorer, the taskbar and the notification area read it there.

use std::ptr;
use windows_sys::Win32::UI::Shell::ExtractIconExW;

#[test]
fn the_executable_carries_its_logo() {
    let path: Vec<u16> = env!("CARGO_BIN_EXE_tabspace").encode_utf16().chain([0]).collect();
    // SAFETY: zero-terminated path; with index -1 and no array, the call only counts the icons.
    let count = unsafe { ExtractIconExW(path.as_ptr(), -1, ptr::null_mut(), ptr::null_mut(), 0) };
    assert_eq!(count, 1, "icons in {}", env!("CARGO_BIN_EXE_tabspace"));
}
