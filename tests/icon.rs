//! The logo must be inside the executable: Explorer, the taskbar and the notification area read it there.

use std::{mem, ptr};
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, ReleaseDC,
};
use windows_sys::Win32::UI::Shell::ExtractIconExW;
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO, PrivateExtractIconsW};

fn program() -> Vec<u16> {
    env!("CARGO_BIN_EXE_tabspace").encode_utf16().chain([0]).collect()
}

/// Opacity of each pixel of the logo at this size, row by row.
fn opacity(size: i32) -> Vec<u8> {
    let mut path = program();
    path.resize(260, 0);
    let path: &[u16; 260] = path.as_slice().try_into().expect("the path of the program fits in MAX_PATH");
    let mut icon: HICON = ptr::null_mut();
    // SAFETY: path of the expected length, room for one icon.
    let found = unsafe { PrivateExtractIconsW(path.as_ptr(), 0, size, size, &mut icon, ptr::null_mut(), 1, 0) };
    assert_eq!(found, 1, "logo of {size} pixels");
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: the icon is valid, the buffer holds `size` rows of 32-bit pixels, everything is freed once.
    unsafe {
        let mut parts = ICONINFO::default();
        assert_ne!(GetIconInfo(icon, &mut parts), 0);
        let dc = GetDC(ptr::null_mut());
        let rows = GetDIBits(dc, parts.hbmColor, 0, size as u32, pixels.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
        ReleaseDC(ptr::null_mut(), dc);
        DeleteObject(parts.hbmColor);
        DeleteObject(parts.hbmMask);
        DestroyIcon(icon);
        assert_eq!(rows, size);
    }
    pixels.as_chunks::<4>().0.iter().map(|p| p[3]).collect()
}

#[test]
fn the_executable_carries_its_logo() {
    let path = program();
    // SAFETY: zero-terminated path; with index -1 and no array, the call only counts the icons.
    let count = unsafe { ExtractIconExW(path.as_ptr(), -1, ptr::null_mut(), ptr::null_mut(), 0) };
    assert_eq!(count, 1, "icons in {}", env!("CARGO_BIN_EXE_tabspace"));
}

/// With margins, the logo looked smaller than its neighbours near the clock.
#[test]
fn the_logo_fills_its_icon() {
    for size in [16, 20, 25, 30, 32, 48] {
        let side = size as usize;
        let seen = opacity(size);
        let row = |y: usize| (0..side).any(|x| seen[y * side + x] >= 64);
        let column = |x: usize| (0..side).any(|y| seen[y * side + x] >= 64);
        let edges = [row(0), row(side - 1), column(0), column(side - 1)];
        assert_eq!(edges, [true; 4], "top, bottom, left and right edges reached at {size} pixels");
    }
}
