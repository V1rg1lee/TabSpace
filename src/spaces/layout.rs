//! Virtual desktops as Windows writes them in the registry: their order, their names, the one on screen.
//!
//! Reading it costs nothing and calls no interface of Explorer, so the main process can do it. Windows does not document
//! these values: everything is checked, and a doubt gives `None`. The registry also tells when something changes.

use crate::platform::window::{Win, wide};
use std::{ptr, thread};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME, RRF_RT_REG_BINARY,
    RRF_RT_REG_SZ, RegCloseKey, RegGetValueW, RegNotifyChangeKeyValue, RegOpenKeyExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desktop {
    pub id: u128,
    /// Given by the user, empty if none.
    pub name: String,
}

/// Desktops in the order of the Task View. Never empty, and `current` is one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    desktops: Vec<Desktop>,
    current: u128,
}

impl Layout {
    pub fn new(desktops: Vec<Desktop>, current: u128) -> Option<Self> {
        let it = Self { desktops, current };
        it.position(current).is_some().then_some(it)
    }

    /// `None` if Windows wrote nothing yet, or something unexpected.
    pub fn read() -> Option<Self> {
        let ids = ids(&binary("VirtualDesktopIDs")?)?;
        let current = match binary("CurrentVirtualDesktop") {
            Some(b) => guid(&b)?,
            None => *ids.first().filter(|_| ids.len() == 1)?,
        };
        Self::new(ids.into_iter().map(|id| Desktop { id, name: name(id) }).collect(), current)
    }

    pub fn desktops(&self) -> &[Desktop] {
        &self.desktops
    }
    pub fn current(&self) -> u128 {
        self.current
    }
    pub fn position(&self, id: u128) -> Option<usize> {
        self.desktops.iter().position(|d| d.id == id)
    }
    /// Name shown to the user, the same as in the Task View.
    pub fn label(&self, id: u128) -> Option<String> {
        let i = self.position(id)?;
        let name = &self.desktops[i].name;
        Some(if name.is_empty() { format!("Desktop {}", i + 1) } else { name.clone() })
    }
}

/// Bytes of a GUID in memory to its usual writing, as a number.
fn guid(b: &[u8]) -> Option<u128> {
    let b: [u8; 16] = b.try_into().ok()?;
    let [a0, a1, a2, a3, b0, b1, c0, c1, rest @ ..] = b;
    let [r0, r1, r2, r3, r4, r5, r6, r7] = rest;
    let id = u128::from_be_bytes([a3, a2, a1, a0, b1, b0, c1, c0, r0, r1, r2, r3, r4, r5, r6, r7]);
    (id != 0).then_some(id)
}

fn ids(b: &[u8]) -> Option<Vec<u128>> {
    if b.is_empty() || !b.len().is_multiple_of(16) {
        return None;
    }
    b.chunks(16).map(guid).collect()
}

/// `{11223344-5566-4788-99AA-BBCCDDEEFF01}`
fn braced(id: u128) -> String {
    let h = format!("{id:032X}");
    format!("{{{}-{}-{}-{}-{}}}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

fn binary(value: &str) -> Option<Vec<u8>> {
    read(KEY, value, RRF_RT_REG_BINARY)
}

fn name(id: u128) -> String {
    let bytes = read(&format!(r"{KEY}\Desktops\{}", braced(id)), "Name", RRF_RT_REG_SZ).unwrap_or_default();
    let text: Vec<u16> = bytes.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    String::from_utf16_lossy(text.split(|&c| c == 0).next().unwrap_or_default()).trim().to_owned()
}

fn read(key: &str, value: &str, kind: u32) -> Option<Vec<u8>> {
    let (key, value) = (wide(key), wide(value));
    // Room for 256 desktops, or any name.
    let mut out = vec![0u8; 4096];
    let mut size = out.len() as u32;
    // SAFETY: zero-terminated strings; `size` is the real size of `out`.
    let r = unsafe {
        let (k, v) = (key.as_ptr(), value.as_ptr());
        RegGetValueW(HKEY_CURRENT_USER, k, v, kind, ptr::null_mut(), out.as_mut_ptr().cast(), &mut size)
    };
    out.truncate(size as usize);
    (r == ERROR_SUCCESS).then_some(out)
}

/// Posts `message` to `to` after each change of the desktops. The thread sleeps in between.
pub fn watch(to: Win, message: u32) {
    let run = move || {
        let mut key: HKEY = ptr::null_mut();
        let path = wide(KEY);
        // SAFETY: zero-terminated path, `key` is valid for writing.
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_NOTIFY, &mut key) } != ERROR_SUCCESS {
            return;
        }
        let what = REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET;
        // SAFETY: key opened above and owned by this thread; a message to a window that is gone does nothing.
        unsafe {
            while RegNotifyChangeKeyValue(key, 1, what, ptr::null_mut(), 0) == ERROR_SUCCESS {
                // Refused while the queue is full too: the next change will be told.
                if PostMessageW(to.hwnd(), message, 0, 0) == 0 && !to.exists() {
                    break;
                }
            }
            RegCloseKey(key);
        }
    };
    // Without this thread, the desktops are still read at each change of window: only slower to notice.
    let _ = thread::Builder::new().name("desktops".into()).stack_size(64 * 1024).spawn(run);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: u128 = 0x11223344_5566_4788_99aa_bbccddeeff01;
    const BYTES: [u8; 16] =
        [0x44, 0x33, 0x22, 0x11, 0x66, 0x55, 0x88, 0x47, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x01];

    #[test]
    fn identifiers_are_read_as_windows_writes_them() {
        assert_eq!(guid(&BYTES), Some(ID));
        assert_eq!(braced(ID), "{11223344-5566-4788-99AA-BBCCDDEEFF01}");
        assert_eq!(ids(&[BYTES, BYTES].concat()), Some(vec![ID, ID]));
    }

    #[test]
    fn unexpected_values_give_nothing() {
        assert_eq!((ids(&[]), ids(&BYTES[..15]), ids(&[0; 16]), guid(&[])), (None, None, None, None));
        let d = |id| Desktop { id, name: String::new() };
        assert_eq!(Layout::new(vec![d(1), d(2)], 3), None, "the desktop on screen is not in the list");
        assert_eq!(Layout::new(vec![], 1), None);
    }

    #[test]
    fn desktops_without_a_name_are_numbered_like_in_the_task_view() {
        let d = |id, name: &str| Desktop { id, name: name.into() };
        let l = Layout::new(vec![d(7, ""), d(8, "Work"), d(9, "")], 8).expect("valid");
        let names: Vec<_> = [7, 8, 9, 10].into_iter().map(|id| l.label(id)).collect();
        assert_eq!(names, [Some("Desktop 1".into()), Some("Work".into()), Some("Desktop 3".into()), None]);
    }
}
