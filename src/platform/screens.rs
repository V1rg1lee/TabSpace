//! The screens as a profile remembers them.

use crate::model::geom::Rect;
use crate::model::profile::Screen;
use crate::platform::window::Monitor;
use std::{mem, ptr};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    DISPLAY_DEVICEW, EnumDisplayDevicesW, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW,
    MonitorFromRect,
};
use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

/// Model announced by the screen, such as `SAM1047`. Its serial number is left out: it would tell this very computer.
fn model(device: &[u16]) -> String {
    let mut d = DISPLAY_DEVICEW { cb: mem::size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    // SAFETY: `device` comes from Windows with its zero, `cb` is set as the call requires.
    if unsafe { EnumDisplayDevicesW(device.as_ptr(), 0, &mut d, 0) } == 0 {
        return String::new();
    }
    let n = d.DeviceID.iter().position(|&c| c == 0).unwrap_or(d.DeviceID.len());
    // `MONITOR\SAM1047\{…}`.
    let id = String::from_utf16_lossy(&d.DeviceID[..n]);
    id.split('\\').nth(1).filter(|m| m.bytes().all(|b| b.is_ascii_alphanumeric())).unwrap_or("").to_owned()
}

/// Screen that shows most of `r`, or the nearest one.
pub fn at(r: Rect) -> Screen {
    let place = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
    let mut i = MONITORINFOEXW::default();
    i.monitorInfo.cbSize = mem::size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `cbSize` announces the larger structure, whose first field is the one the call expects.
    unsafe {
        let h = MonitorFromRect(&place, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(h, ptr::from_mut(&mut i).cast::<MONITORINFO>());
    }
    let m = Monitor::at_rect(r);
    let primary = i.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
    Screen { model: model(&i.szDevice), full: m.full, work: m.work, dpi: m.dpi, primary }
}

pub fn all() -> Vec<Screen> {
    Monitor::all().into_iter().map(at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_screen_describes_itself() {
        let all = all();
        assert_eq!(all.len(), Monitor::all().len());
        assert!(all.iter().all(|s| s.full.covers(s.work) && s.dpi >= 96 && s.model.len() <= 32), "{all:?}");
        assert!(all.iter().filter(|s| s.primary).count() <= 1);
    }
}
