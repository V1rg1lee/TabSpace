//! Couleurs : thème clair ou sombre, couleur d'accentuation, contraste élevé.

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

/// Couleurs proches de celles des onglets de l'Explorateur de Windows 11.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub bar: Color,
    pub tab: Color,
    pub hover: Color,
    /// Texte de l'onglet actif.
    pub text: Color,
    /// Texte des autres onglets et des boutons de la barre.
    pub dim: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub line: Color,
}

const DARK: Theme = Theme {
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
    bar: 0xe6e9ef,
    tab: 0xfdfdfd,
    hover: 0xf0f2f6,
    text: 0x1a1a1a,
    dim: 0x5c5c5c,
    accent: 0x005fb8,
    on_accent: 0xffffff,
    line: 0xcfd3da,
};

/// 0xBBVVRR de Windows vers 0xRRVVBB.
const fn swap(bgr: u32) -> Color {
    (bgr & 0xff) << 16 | (bgr & 0xff00) | (bgr >> 16 & 0xff)
}

fn setting(key: &str, value: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let (key, value) = (wide(key), wide(value));
    // SAFETY: `v` fait 4 octets, taille annoncée dans `n` ; chaînes terminées par zéro.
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

/// Couleur d'accentuation choisie dans les Paramètres.
///
/// La valeur du registre est exacte mais non documentée ; à défaut, la fonction documentée de DWM
/// donne une couleur voisine.
fn accent() -> Option<Color> {
    if let Some(v) = setting(r"Software\Microsoft\Windows\DWM", "AccentColor") {
        return Some(swap(v & 0xff_ffff));
    }
    let (mut c, mut opaque) = (0u32, 0i32);
    // SAFETY: pointeurs valides en écriture.
    (unsafe { DwmGetColorizationColor(&mut c, &mut opaque) } >= 0).then_some(c & 0xff_ffff)
}

/// Luminance relative (WCAG 2), de 0 à 1.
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

/// Noir ou blanc, le plus lisible sur `under`.
fn ink_on(under: Color) -> Color {
    if contrast(0xffffff, under) >= contrast(0, under) { 0xffffff } else { 0 }
}

/// Éclaircit ou assombrit `c` jusqu'à un contraste de 3 sur `under`, minimum pour un élément d'interface.
fn readable(c: Color, under: Color) -> Color {
    let toward = ink_on(under);
    (0..=10).map(|i| mix(c, toward, i * 255 / 10)).find(|&x| contrast(x, under) >= 3.0).unwrap_or(toward)
}

impl Theme {
    /// Couleurs à employer maintenant. Le contraste élevé de Windows l'emporte sur tout réglage.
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

    /// `on_bars` : l'option de Windows « couleur d'accentuation sur les barres de titre ».
    fn tinted(self, accent: Color, on_bars: bool) -> Self {
        let mark = readable(accent, self.tab);
        let t = Self { accent: mark, on_accent: ink_on(mark), ..self };
        if !on_bars {
            return t;
        }
        let ink = ink_on(accent);
        Self { bar: accent, hover: mix(accent, ink, 30), dim: ink, line: mix(accent, ink, 70), ..t }
    }

    fn from_system_colors() -> Self {
        // SAFETY: appel sans pointeur.
        let c = |i| swap(unsafe { GetSysColor(i) });
        let accent = c(COLOR_HIGHLIGHT);
        Self {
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
    // SAFETY: structure de la taille annoncée.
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
                    assert!(contrast(t.accent, t.tab) >= 3.0, "{c:06x} : repère illisible");
                    assert!(contrast(t.on_accent, t.accent) >= 4.5, "{c:06x} : texte sur accent");
                    assert!(contrast(t.dim, t.bar) >= 4.5, "{c:06x} : texte de la barre");
                }
            }
        }
    }

    #[test]
    fn windows_colours_are_swapped() {
        assert_eq!(swap(0x00_b85f00), 0x005fb8);
    }
}
