//! Owned icon: a copy, which survives the original application.

use crate::platform::window::{Win, process_path, wide};
use std::path::Path;
use std::{mem, ptr};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CopyIcon, DestroyIcon, GetSystemMetrics, HICON, IDI_APPLICATION, IMAGE_ICON, LR_LOADFROMFILE, LR_SHARED, LoadIconW,
    LoadImageW, SM_CXSMICON, SM_CYSMICON,
};

/// Number that `build.rs` gives to the logo in the executable.
const LOGO_ID: u16 = 1;

/// Logo of TabSpace, for the notification area. It belongs to Windows: never destroyed.
///
/// Windows 11 shows there icons of 20 pixels at 100 %, but does not enlarge the smaller ones: the usual "small icon"
/// of 16 pixels would look smaller than its neighbours.
pub fn logo() -> HICON {
    // SAFETY: a resource number is passed in place of a name, as Windows expects; a missing one gives null.
    unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSMICON) * 5 / 4, GetSystemMetrics(SM_CYSMICON) * 5 / 4);
        let name = ptr::without_provenance(usize::from(LOGO_ID));
        let logo = LoadImageW(GetModuleHandleW(ptr::null()), name, IMAGE_ICON, w, h, LR_SHARED);
        if logo.is_null() { LoadIconW(ptr::null_mut(), IDI_APPLICATION) } else { logo }
    }
}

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
    /// Logo of TabSpace, `side` pixels wide.
    pub fn logo(side: i32) -> Option<Self> {
        // SAFETY: a resource number is passed in place of a name, as Windows expects. Not shared: the icon is ours.
        let icon = unsafe {
            let name = ptr::without_provenance(usize::from(LOGO_ID));
            LoadImageW(GetModuleHandleW(ptr::null()), name, IMAGE_ICON, side, side, 0)
        };
        (!icon.is_null()).then_some(Self(icon))
    }
    /// An icon file, which the caller has checked.
    pub fn read(file: &Path, side: i32) -> Option<Self> {
        let name = wide(file.to_str()?);
        // SAFETY: the zero-terminated path lives during the call. The icon is ours.
        let icon = unsafe { LoadImageW(ptr::null_mut(), name.as_ptr(), IMAGE_ICON, side, side, LR_LOADFROMFILE) };
        (!icon.is_null()).then_some(Self(icon))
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
