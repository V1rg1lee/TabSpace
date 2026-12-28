//! The screens as a profile remembers them.

use crate::model::board::Seen;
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

/// Screen that can be recognized: the same after a restart, a new resolution, or another order of the cables.
#[derive(Debug, Clone)]
pub struct Known {
    pub seen: Seen,
    pub monitor: Monitor,
}

/// Asks for the name of the screen itself, which holds its model and its socket, instead of that of its driver.
const INTERFACE_NAME: u32 = 1;

/// Name that Windows gives to the screen plugged there, the same as the one of its display configuration:
/// `\\?\DISPLAY#SAM1047#5&…#{…}`. It stays in the state folder: never in a log, nor in an exported file.
fn path(device: &[u16]) -> Option<String> {
    let mut d = DISPLAY_DEVICEW { cb: mem::size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    // SAFETY: `device` comes from Windows with its zero, `cb` is set as the call requires.
    if unsafe { EnumDisplayDevicesW(device.as_ptr(), 0, &mut d, INTERFACE_NAME) } == 0 {
        return None;
    }
    let n = d.DeviceID.iter().position(|&c| c == 0).unwrap_or(d.DeviceID.len());
    let id: String = String::from_utf16_lossy(&d.DeviceID[..n]).chars().filter(|c| !c.is_control()).collect();
    (!id.is_empty()).then_some(id)
}

/// Every screen, the main one first, then from left to right.
pub fn known() -> Vec<Known> {
    let mut all: Vec<(Rect, MONITORINFOEXW)> = Monitor::all().into_iter().map(|r| (r, details(r))).collect();
    let main = |i: &MONITORINFOEXW| i.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
    all.sort_by_key(|(r, i)| (!main(i), r.l, r.t));
    let mut out: Vec<Known> = Vec::new();
    for (n, (r, i)) in all.into_iter().enumerate() {
        let device = || String::from_utf16_lossy(&i.szDevice).trim_end_matches('\0').to_owned();
        // Two screens never share a name, whatever a driver says: they would share their Spaces.
        let key = path(&i.szDevice).filter(|k| out.iter().all(|o| o.seen.key != *k)).unwrap_or_else(device);
        let name = if main(&i) { tr!("screens.main").to_owned() } else { tr!("screens.numbered", number = n + 1) };
        out.push(Known { seen: Seen { key, name, primary: main(&i) }, monitor: Monitor::at_rect(r) });
    }
    out
}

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

fn details(r: Rect) -> MONITORINFOEXW {
    let place = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
    let mut i = MONITORINFOEXW::default();
    i.monitorInfo.cbSize = mem::size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `cbSize` announces the larger structure, whose first field is the one the call expects.
    unsafe {
        let h = MonitorFromRect(&place, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(h, ptr::from_mut(&mut i).cast::<MONITORINFO>());
    }
    i
}

/// Screen that shows most of `r`, or the nearest one.
pub fn at(r: Rect) -> Screen {
    let (i, m) = (details(r), Monitor::at_rect(r));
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

    #[test]
    fn every_screen_has_its_own_lasting_name() {
        let (a, b) = (known(), known());
        assert_eq!(a.len(), Monitor::all().len());
        for (i, k) in a.iter().enumerate() {
            assert_eq!(k.seen, b[i].seen);
            assert!(!k.seen.key.is_empty() && !k.seen.key.contains(char::is_control));
            assert!(a[..i].iter().all(|o| o.seen.key != k.seen.key));
        }
    }
}
