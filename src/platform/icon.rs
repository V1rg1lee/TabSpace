//! Owned icon: a copy, which survives the original application.

use crate::platform::window::{Win, process_path, wide};
use std::mem;
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows_sys::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW};
use windows_sys::Win32::UI::WindowsAndMessaging::{CopyIcon, DestroyIcon, HICON};

#[derive(Debug)]
pub struct Icon(HICON);

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: icon copied or created for us, destroyed only once.
        unsafe { DestroyIcon(self.0) };
    }
}

impl Icon {
    pub fn handle(&self) -> HICON {
        self.0
    }
    /// Icon of the window, else that of its program.
    pub fn of(w: Win) -> Option<Self> {
        let theirs = w.icon();
        if !theirs.is_null() {
            // SAFETY: an icon destroyed in the meantime gives null.
            let mine = unsafe { CopyIcon(theirs) };
            if !mine.is_null() {
                return Some(Self(mine));
            }
        }
        let path = wide(&process_path(w.owner_ids().0)?);
        let mut info = SHFILEINFOW::default();
        let size = mem::size_of::<SHFILEINFOW>() as u32;
        // SAFETY: zero-terminated path, `info` of the announced size. The returned icon belongs to
        // us.
        unsafe { SHGetFileInfoW(path.as_ptr(), FILE_ATTRIBUTE_NORMAL, &mut info, size, SHGFI_ICON | SHGFI_SMALLICON) };
        (!info.hIcon.is_null()).then_some(Self(info.hIcon))
    }
}
