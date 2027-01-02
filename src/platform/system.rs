//! The Windows that runs TabSpace.

use super::window::wide;
use std::ptr;
use windows_sys::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MessageBoxW};

/// First build of Windows 11, as in `installer/tabspace.iss`.
const WINDOWS_11: u32 = 22_000;

/// From now on, a library asked for by its name alone comes from the folder of Windows: never from the folder of the
/// program, the current one or the `PATH`. Parts of Windows load others this way, long after the start. Those that the
/// program itself is linked to come before any of our code: `build.rs` looks after them.
///
/// A library asked for by its full path, as the extensions of the Explorer are, is found as before.
pub fn trust_windows_only() {
    // SAFETY: call without pointer. A refusal changes nothing.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
}

fn supported(build: Option<u32>) -> bool {
    // A build that cannot be read is no reason to worry the user.
    build.is_none_or(|b| b >= WINDOWS_11)
}

/// True on Windows 11. TabSpace was never tried before it.
pub fn is_supported() -> bool {
    supported(build())
}

fn build() -> Option<u32> {
    let mut b = [0u16; 32];
    let mut size = (b.len() * 2) as u32;
    let (key, name) = (wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), wide("CurrentBuildNumber"));
    // SAFETY: `size` is that of the buffer; both texts live during the call. The result always ends with a zero.
    let error = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            b.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let n = b.iter().position(|&c| c == 0)?;
    (error == 0).then(|| String::from_utf16_lossy(&b[..n]).trim().parse().ok())?
}

/// Says something before TabSpace starts, and waits until it is read.
pub fn warn(text: &str) {
    // SAFETY: zero-terminated texts, alive during the call; no owner.
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            wide(text).as_ptr(),
            wide("TabSpace").as_ptr(),
            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_windows_before_11_is_warned_about() {
        assert!(!supported(Some(19_045)), "Windows 10 22H2");
        assert!(supported(Some(22_000)) && supported(Some(26_300)));
        assert!(supported(None));
        assert!(build().is_some_and(|b| b > 10_000), "the build of this computer can be read");
    }
}
