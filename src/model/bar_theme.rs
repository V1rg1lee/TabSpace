//! A bar palette is stored by value so workspaces never depend on installed themes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarTheme(pub [u32; 8]);

/// Gradient stops, active and hovered surfaces, text, secondary text and accent.
pub const PRESETS: [(&str, BarTheme); 10] = [
    ("Midnight", BarTheme([0x10192e, 0x162443, 0x192f53, 0x293d63, 0x243758, 0xf1f6ff, 0xb7c9e8, 0x67caff])),
    ("Nord", BarTheme([0x2e3440, 0x2e3440, 0x2e3440, 0x434c5e, 0x3b4252, 0xeceff4, 0xd8dee9, 0x88c0d0])),
    ("Dracula", BarTheme([0x21222c, 0x282a36, 0x302a40, 0x44475a, 0x39394c, 0xf8f8f2, 0xd7cafa, 0xff79c6])),
    ("Sakura", BarTheme([0xffe6ef, 0xfff3f5, 0xf2e5fc, 0xfffbfd, 0xf8dae8, 0x462439, 0x734561, 0xb62168])),
    ("Forest", BarTheme([0x0c2825, 0x163b31, 0x203e2a, 0x305346, 0x29483b, 0xf0f9ee, 0xc3dfce, 0x91edaf])),
    ("OLED", BarTheme([0, 0, 0, 0x191919, 0x252525, 0xffffff, 0xcccccc, 0xfafafa])),
    ("Aurora", BarTheme([0x261b53, 0x47347c, 0x115968, 0x363855, 0x363058, 0xffffff, 0xdedffb, 0x72f4d7])),
    ("Sunset", BarTheme([0xffca99, 0xffb3c2, 0xdbbcff, 0xfff0e5, 0xffd5cd, 0x3e183a, 0x532441, 0xb12855])),
    ("Graphite", BarTheme([0x26282a, 0x26282a, 0x26282a, 0x434749, 0x383c3e, 0xf1f2f3, 0xc3c6c8, 0xb6d5e0])),
    ("Glacier", BarTheme([0xd1e8fe, 0xe6f8ff, 0xcbf1ed, 0xffffff, 0xbddff2, 0x15344a, 0x345368, 0x04679a])),
];

impl BarTheme {
    pub fn word(self) -> String {
        self.0.map(|rgb| format!("{rgb:06x}")).join("")
    }

    pub fn parse(s: &str) -> Option<Self> {
        if s.len() != 48 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let mut colors = [0; 8];
        for (i, c) in colors.iter_mut().enumerate() {
            *c = u32::from_str_radix(&s[i * 6..i * 6 + 6], 16).ok()?;
        }
        Some(Self(colors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_complete_palettes_round_trip() {
        for (_, theme) in PRESETS {
            assert_eq!(BarTheme::parse(&theme.word()), Some(theme));
        }
        for bad in ["0".repeat(47), "0".repeat(49), "é".repeat(24), "z".repeat(48)] {
            assert_eq!(BarTheme::parse(&bad), None);
        }
    }
}
