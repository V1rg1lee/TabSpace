//! The file dialogs of Windows.

use crate::platform::window::wide;
use std::path::PathBuf;
use std::{mem, ptr};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT,
    OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

/// Extension of an exported workspace.
const EXTENSION: &str = "tabspace";

/// Asks the user for a program to start. `None` if they give up.
///
/// Returns when the dialog closes: never call it from the thread that draws.
pub fn program() -> Option<PathBuf> {
    dialog("Program (*.exe)\0*.exe\0", "exe", tr!("files.program"), None)
}

/// Asks the user for a workspace to open, or for a place to write one under the name `save`. `None` if they give up.
///
/// Returns when the dialog closes: never call it from the thread that draws.
pub fn ask(save: Option<&str>) -> Option<PathBuf> {
    let title = if save.is_some() { tr!("files.export") } else { tr!("files.import") };
    dialog(&format!("TabSpace workspace (*.{EXTENSION})\0*.{EXTENSION}\0"), EXTENSION, title, save)
}

/// Themes use their own extension, separate from workspace files.
pub fn theme(save: bool) -> Option<PathBuf> {
    let title = if save { tr!("themes.export") } else { tr!("themes.import") };
    dialog("TabSpace (*.tabspace-theme)\0*.tabspace-theme\0", "tabspace-theme", title, save.then_some("TabSpace"))
}

/// Asks the user for an icon file. `None` if they give up. Same warning.
pub fn icon() -> Option<PathBuf> {
    dialog("Icon (*.ico)\0*.ico\0", "ico", tr!("files.icon"), None)
}

fn dialog(filter: &str, extension: &str, title: &str, save: Option<&str>) -> Option<PathBuf> {
    let (filter, extension, title) = (wide(filter), wide(extension), wide(title));
    let mut path = [0u16; 1024];
    // The last one stays zero.
    let room = path.len() - 1;
    for (to, c) in path.iter_mut().zip(save.unwrap_or("").encode_utf16().take(room)) {
        *to = c;
    }
    let mut o = OPENFILENAMEW {
        lStructSize: mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: ptr::null_mut(),
        lpstrFilter: filter.as_ptr(),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrTitle: title.as_ptr(),
        lpstrDefExt: extension.as_ptr(),
        Flags: OFN_NOCHANGEDIR | OFN_HIDEREADONLY | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    // SAFETY: complete structure whose texts and buffer live during the call; the size given is that of the buffer.
    let chosen = unsafe {
        if save.is_some() {
            o.Flags |= OFN_OVERWRITEPROMPT;
            GetSaveFileNameW(&mut o)
        } else {
            o.Flags |= OFN_FILEMUSTEXIST;
            GetOpenFileNameW(&mut o)
        }
    } != 0;
    let n = path.iter().position(|&c| c == 0).unwrap_or(0);
    (chosen && n > 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..n])))
}
