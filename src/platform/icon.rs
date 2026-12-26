//! Icône possédée : une copie, qui survit à l'application d'origine.

use crate::platform::window::{Win, process_path, wide};
use std::mem;
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows_sys::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW};
use windows_sys::Win32::UI::WindowsAndMessaging::{CopyIcon, DestroyIcon, HICON};

#[derive(Debug)]
pub struct Icon(HICON);

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: icône copiée ou créée pour nous, détruite une seule fois.
        unsafe { DestroyIcon(self.0) };
    }
}

impl Icon {
    pub fn handle(&self) -> HICON {
        self.0
    }
    /// Icône de la fenêtre, sinon celle de son programme.
    pub fn of(w: Win) -> Option<Self> {
        let theirs = w.icon();
        if !theirs.is_null() {
            // SAFETY: une icône détruite entre-temps donne null.
            let mine = unsafe { CopyIcon(theirs) };
            if !mine.is_null() {
                return Some(Self(mine));
            }
        }
        let path = wide(&process_path(w.owner_ids().0)?);
        let mut info = SHFILEINFOW::default();
        let size = mem::size_of::<SHFILEINFOW>() as u32;
        // SAFETY: chemin terminé par zéro, `info` de la taille annoncée. L'icône rendue nous appartient.
        unsafe { SHGetFileInfoW(path.as_ptr(), FILE_ATTRIBUTE_NORMAL, &mut info, size, SHGFI_ICON | SHGFI_SMALLICON) };
        (!info.hIcon.is_null()).then_some(Self(info.hIcon))
    }
}
