//! Start with Windows, only if the user asks for it: one value in the part of the registry that belongs to them. No
//! administrator rights, no service, no scheduled task. Turning it off removes the value.

use crate::platform::window::wide;
use crate::recovery::isolation;
use crate::recovery::journal::instance_name;
use std::{env, io, ptr};
use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where the Task Manager and the Settings of Windows write what the user turned off there.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "TabSpace";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Startup {
    Off,
    On,
    /// Asked for here, but turned off in the settings of Windows. Only the user changes that, there.
    Blocked,
}

/// A test never touches the real key: Windows does not read this one.
fn key(real: &str) -> String {
    if isolation::is_test() {
        format!(r"Software\{}\{}", instance_name("TabSpaceTest"), &real[9..])
    } else {
        real.to_owned()
    }
}

/// The program, in quotes: without them, a folder with a space could lead to another program.
fn command() -> io::Result<String> {
    Ok(format!("\"{}\"", env::current_exe()?.display()))
}

fn written() -> Option<String> {
    let (key, name) = (wide(&key(RUN)), wide(NAME));
    let mut b = [0u16; 1024];
    let mut size = size_of_val(&b) as u32;
    // SAFETY: `size` is that of the buffer, and the texts live during the call. The result ends with a zero.
    let error = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            b.as_mut_ptr().cast(),
            &mut size,
        )
    };
    let n = b.iter().position(|&c| c == 0)?;
    (error == 0).then(|| String::from_utf16_lossy(&b[..n]))
}

fn blocked() -> bool {
    let (key, name) = (wide(&key(APPROVED)), wide(NAME));
    let mut b = [0u8; 64];
    let mut size = b.len() as u32;
    // SAFETY: `size` is that of the buffer, and the texts live during the call.
    let error = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_BINARY,
            ptr::null_mut(),
            b.as_mut_ptr().cast(),
            &mut size,
        )
    };
    // An odd first byte means "turned off".
    error == 0 && size > 0 && b[0] & 1 == 1
}

/// Whether this very program starts with Windows. A value left by a copy in another folder does not count.
pub fn state() -> Startup {
    match (written(), command()) {
        (Some(a), Ok(b)) if a.eq_ignore_ascii_case(&b) => {
            if blocked() {
                Startup::Blocked
            } else {
                Startup::On
            }
        }
        _ => Startup::Off,
    }
}

/// Turns it on or off.
///
/// # Errors
/// What Windows answers if the registry refuses.
pub fn set(on: bool) -> io::Result<()> {
    let (key, name) = (wide(&key(RUN)), wide(NAME));
    let error = if on {
        let text = wide(&command()?);
        let bytes = size_of_val(text.as_slice()) as u32;
        // SAFETY: the size given is that of the text, with its zero; everything lives during the call.
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, text.as_ptr().cast(), bytes) }
    } else {
        // SAFETY: the texts live during the call.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) }
    };
    if error == 0 || !on && error == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(error as i32))
    }
}
