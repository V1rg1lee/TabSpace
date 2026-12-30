//! Colors: light or dark theme, accent color, high contrast.

use crate::model::bar_theme::BarTheme;
use crate::model::settings::ThemeChoice;
use crate::platform::gfx::{Color, mix};
use crate::platform::window::wide;
use std::{mem, ptr};
use windows_sys::Win32::Graphics::Dwm::DwmGetColorizationColor;
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};

/// Colors close to those of the tabs of the Windows 11 File Explorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub gradient: Option<[Color; 3]>,
    pub(crate) high_contrast: bool,
    pub bar: Color,
    pub tab: Color,
    pub hover: Color,
    /// Text of the active tab.
    pub text: Color,
    /// Text of the other tabs and of the buttons of the bar.
    pub dim: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub line: Color,
}

const DARK: Theme = Theme {
    gradient: None,
    high_contrast: false,
    bar: 0x202020,
    tab: 0x3a3a3a,
    hover: 0x2d2d2d,
    text: 0xffffff,
    dim: 0xb8b8b8,
    accent: 0x60cdff,
    on_accent: 0x000000,
    line: 0x454545,
};
const LIGHT: Theme = Theme {
    gradient: None,
    high_contrast: false,
    bar: 0xe6e9ef,
    tab: 0xfdfdfd,
    hover: 0xf0f2f6,
    text: 0x1a1a1a,
    dim: 0x5c5c5c,
    accent: 0x005fb8,
    on_accent: 0xffffff,
    line: 0xcfd3da,
};

/// 0xBBGGRR of Windows to 0xRRGGBB.
const fn swap(bgr: u32) -> Color {
    (bgr & 0xff) << 16 | (bgr & 0xff00) | (bgr >> 16 & 0xff)
}

fn setting(key: &str, value: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let (key, value) = (wide(key), wide(value));
    // SAFETY: `v` is 4 bytes long, the size announced in `n`; zero-terminated strings.
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            ptr::null_mut(),
            (&raw mut v).cast(),
            &mut n,
        )
    };
    (r == 0).then_some(v)
}

/// Accent color chosen in the Windows Settings.
///
/// The registry value is exact but undocumented; failing that, the documented DWM function gives a close
/// color.
fn accent() -> Option<Color> {
    if let Some(v) = setting(r"Software\Microsoft\Windows\DWM", "AccentColor") {
        return Some(swap(v & 0xff_ffff));
    }
    let (mut c, mut opaque) = (0u32, 0i32);
    // SAFETY: pointers valid for writing.
    (unsafe { DwmGetColorizationColor(&mut c, &mut opaque) } >= 0).then_some(c & 0xff_ffff)
}

/// Relative luminance (WCAG 2), from 0 to 1.
fn luminance(c: Color) -> f32 {
    let ch = |s: u32| {
        let v = (c >> s & 0xff) as f32 / 255.0;
        if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
}

fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Black or white, whichever is more readable on `under`.
pub(crate) fn ink_on(under: Color) -> Color {
    if contrast(0xffffff, under) >= contrast(0, under) { 0xffffff } else { 0 }
}

/// Lightens or darkens `c` until its contrast on `under` reaches 3, the minimum for an interface element.
fn readable(c: Color, under: Color) -> Color {
    let toward = ink_on(under);
    (0..=10).map(|i| mix(c, toward, i * 255 / 10)).find(|&x| contrast(x, under) >= 3.0).unwrap_or(toward)
}

impl Theme {
    /// Colors to use now. The high contrast of Windows wins over any setting.
    pub fn current(choice: ThemeChoice) -> Self {
        if high_contrast() {
            return Self::from_system_colors();
        }
        let dark = match choice {
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
            ThemeChoice::System => {
                setting(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(0)
            }
        };
        let base = if dark { DARK } else { LIGHT };
        let on_bars = setting(r"Software\Microsoft\Windows\DWM", "ColorPrevalence") == Some(1);
        accent().map_or(base, |a| base.tinted(a, on_bars))
    }

    /// `on_bars`: the Windows option "accent color on title bars".
    fn tinted(self, accent: Color, on_bars: bool) -> Self {
        let mark = readable(accent, self.tab);
        let t = Self { accent: mark, on_accent: ink_on(mark), ..self };
        if !on_bars {
            return t;
        }
        let ink = ink_on(accent);
        Self { bar: accent, hover: mix(accent, ink, 30), dim: ink, line: mix(accent, ink, 70), ..t }
    }

    pub fn for_bar(self, palette: Option<BarTheme>) -> Self {
        let Some(BarTheme([start, middle, end, tab, hover, text, dim, accent])) =
            palette.filter(|_| !self.high_contrast)
        else {
            return self;
        };
        // Keep one text polarity over the entire gradient. Correct conflicting custom surfaces.
        let ink = ink_on(middle);
        let surface = |c| {
            (0..=10)
                .map(|i| mix(c, ink ^ 0xffffff, i * 255 / 10))
                .find(|&v| contrast(ink, v) >= 4.5)
                .unwrap_or(ink ^ 0xffffff)
        };
        let [start, bar, end, tab, hover] = [start, middle, end, tab, hover].map(surface);
        let legible = |c| if [start, bar, end, tab, hover].iter().all(|&b| contrast(c, b) >= 4.5) { c } else { ink };
        let accent = readable(accent, tab);
        Self {
            gradient: Some([start, bar, end]),
            bar,
            tab,
            hover,
            text: legible(text),
            dim: legible(dim),
            accent,
            on_accent: ink_on(accent),
            line: mix(bar, ink, 65),
            ..self
        }
    }

    /// Group controls share the active tab's tint when the group has no color of its own.
    pub fn group_mark(
        &self,
        group: Option<crate::model::look::Tint>,
        tab: Option<crate::model::look::Tint>,
        background: Color,
        fallback: Color,
    ) -> Color {
        group.or(tab).map_or(fallback, |t| readable(t.rgb(self.is_dark()), background))
    }

    /// Keep a custom group name legible even when the swatch matches the bar.
    pub fn name_ink(&self, tint: crate::model::look::Tint) -> Color {
        match tint {
            crate::model::look::Tint::Custom(rgb) => readable(rgb, self.bar),
            _ => tint.rgb(self.is_dark()),
        }
    }

    /// Light text on a dark bar.
    pub fn is_dark(&self) -> bool {
        luminance(self.bar) < 0.18
    }

    fn from_system_colors() -> Self {
        // SAFETY: call without pointer.
        let c = |i| swap(unsafe { GetSysColor(i) });
        let accent = c(COLOR_HIGHLIGHT);
        Self {
            gradient: None,
            high_contrast: true,
            bar: c(COLOR_BTNFACE),
            tab: c(COLOR_WINDOW),
            hover: c(COLOR_WINDOW),
            text: c(COLOR_WINDOWTEXT),
            dim: c(COLOR_WINDOWTEXT),
            accent,
            on_accent: ink_on(accent),
            line: c(COLOR_GRAYTEXT),
        }
    }
}

fn high_contrast() -> bool {
    let size = mem::size_of::<HIGHCONTRASTW>() as u32;
    let mut h = HIGHCONTRASTW { cbSize: size, ..Default::default() };
    // SAFETY: structure of the announced size.
    let read = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, (&raw mut h).cast(), 0) } != 0;
    read && h.dwFlags & HCF_HIGHCONTRASTON != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_accent_stays_readable_on_both_themes() {
        for i in 0..512u32 {
            let level = |s: u32| (i >> s & 7) * 36;
            let c = level(6) << 16 | level(3) << 8 | level(0);
            for base in [LIGHT, DARK] {
                for on_bars in [false, true] {
                    let t = base.tinted(c, on_bars);
                    assert!(contrast(t.accent, t.tab) >= 3.0, "{c:06x}: unreadable mark");
                    assert!(contrast(t.on_accent, t.accent) >= 4.5, "{c:06x}: text on accent");
                    assert!(contrast(t.dim, t.bar) >= 4.5, "{c:06x}: text of the bar");
                }
            }
        }
    }

    #[test]
    fn bar_palettes_keep_text_visible_and_respect_high_contrast() {
        let system = Theme { high_contrast: true, ..LIGHT };
        for (_, p) in crate::model::bar_theme::PRESETS {
            assert_eq!(system.for_bar(Some(p)), system);
            let t = LIGHT.for_bar(Some(p));
            for bg in t.gradient.unwrap().into_iter().chain([t.tab, t.hover]) {
                assert!(contrast(t.text, bg) >= 4.5 && contrast(t.dim, bg) >= 4.5);
            }
            assert!(contrast(t.accent, t.tab) >= 3.0);
        }
    }

    #[test]
    fn group_marks_share_the_group_color_and_stay_visible() {
        use crate::model::look::Tint;
        for theme in [LIGHT, DARK] {
            for bg in [theme.tab, theme.bar] {
                let mark = |group, tab| theme.group_mark(group, tab, bg, theme.dim);
                assert_eq!(mark(Some(Tint::Pink), Some(Tint::Blue)), Tint::Pink.rgb(theme.is_dark()));
                assert_eq!(mark(None, Some(Tint::Pink)), Tint::Pink.rgb(theme.is_dark()));
                assert_eq!(mark(None, None), theme.dim);
                assert!(contrast(mark(Some(Tint::Custom(bg)), None), bg) >= 3.0);
            }
        }
    }

    #[test]
    fn windows_colours_are_swapped() {
        assert_eq!(swap(0x00_b85f00), 0x005fb8);
    }
}
