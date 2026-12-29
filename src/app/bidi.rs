//! Directional isolates belong to display strings only. Keep the ordinary translation
//! macros for data shared with search, commands, persistence and programmatic answers.
use crate::model::text::Direction;
use std::borrow::Cow;
use std::fmt::Display;

const LRI: char = '\u{2066}';
const FSI: char = '\u{2068}';
const PDI: char = '\u{2069}';

/// A title can contain formatting from another program, even a premature PDI.
/// Preserve joining characters and vowel signs. Paragraph boundaries would end the isolate.
fn isolate(dir: Direction, start: char, raw: &str) -> Cow<'_, str> {
    if dir == Direction::Ltr || raw.is_empty() {
        return raw.into();
    }
    let mut out = String::with_capacity(raw.len() + 6);
    out.push(start);
    for c in raw.chars() {
        match c {
            '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{206f}' => continue,
            '\u{2028}' | '\u{2029}' => out.push(' '),
            _ if c.is_control() => out.push(' '),
            _ => out.push(c),
        }
    }
    out.push(PDI);
    out.into()
}

/// Names and titles take their direction from the first strong character.
pub(super) fn name(raw: &str) -> Cow<'_, str> {
    isolate(Direction::current(), FSI, raw)
}

/// Paths, keyboard shortcuts, command identifiers and decimal values.
pub(super) fn technical(raw: &str) -> Cow<'_, str> {
    technical_in(Direction::current(), raw)
}

pub(super) fn technical_in(dir: Direction, raw: &str) -> Cow<'_, str> {
    isolate(dir, LRI, raw)
}

/// Command titles are translated, identifiers are ASCII. Neither should
/// determine the direction of a target that follows the colon.
pub(super) fn command(dir: Direction, title: &str, argument: Option<&str>) -> String {
    let Some(argument) = argument else { return title.to_owned() };
    let title = isolate(dir, if title.is_ascii() { LRI } else { FSI }, title);
    let argument = isolate(dir, FSI, argument);
    format!("{title}: {argument}")
}

fn start(key: &str, slot: &str) -> char {
    match (key, slot) {
        ("workspaces.preview.will-start", "application") => LRI,
        // This is the localized title, not a command identifier.
        ("shortcuts.only-moves", "command") => FSI,
        (
            _,
            "keys" | "command" | "code" | "file" | "example" | "option" | "n" | "count" | "all" | "bad" | "done"
            | "first" | "last" | "most" | "number" | "percent" | "visible" | "width" | "height" | "screen_width"
            | "screen_height" | "line",
        ) => LRI,
        ("tabs.spoken" | "switcher.spoken.tab" | "panes.spoken.row" | "panes.spoken.column", "place") => LRI,
        _ => FSI,
    }
}

pub(super) fn value(key: &str, slot: &str, v: &dyn Display) -> String {
    let raw = v.to_string();
    isolate(Direction::current(), start(key, slot), &raw).into_owned()
}

// Only opt in where the result is a label. The source keys and named arguments
// stay visible to the same catalogue checks as ordinary translations.
macro_rules! ui_tr {
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        if $crate::model::text::Direction::current() == $crate::model::text::Direction::Ltr {
            $crate::tr!($key, $($name = $value),+)
        } else {
            $crate::tr!($key, $($name = $crate::app::bidi::value($key, stringify!($name), &$value)),+)
        }
    }};
}

macro_rules! ui_trn {
    ($key:literal, $n:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let number: usize = $n;
        if $crate::model::text::Direction::current() == $crate::model::text::Direction::Ltr {
            $crate::trn!($key, number $(, $name = $value)*)
        } else {
            $crate::model::text::counted_as(
                $key, number, &$crate::app::bidi::technical(&number.to_string()),
                &[$((stringify!($name), &$crate::app::bidi::value($key, stringify!($name), &$value) as &dyn ::std::fmt::Display)),*],
            )
        }
    }};
}

/// Each wrapped line is a separate paragraph for GDI. Close and reopen isolates
/// when a long title or path spans lines, without changing the wrap points.
pub(super) fn balance(lines: &mut [String], dir: Direction) {
    if dir == Direction::Ltr {
        return;
    }
    let mut open = String::new();
    for line in lines {
        let prefix = open.clone();
        for c in line.chars() {
            match c {
                FSI | LRI | '\u{2067}' => open.push(c),
                PDI => {
                    open.pop();
                }
                _ => {}
            }
        }
        line.insert_str(0, &prefix);
        line.extend(std::iter::repeat_n(PDI, open.chars().count()));
    }
}

/// A fixed Windows buffer must not end inside a surrogate pair or leave a run open.
pub(super) fn copy_label(to: &mut [u16], label: &str, dir: Direction) {
    let mut used = 0;
    let mut open = 0;
    for c in label.chars() {
        let depth = match c {
            FSI | LRI | '\u{2067}' if dir == Direction::Rtl => open + 1,
            PDI if open > 0 => open - 1,
            _ => open,
        };
        if used + c.len_utf16() + depth >= to.len() {
            break;
        }
        used += c.encode_utf16(&mut to[used..]).len();
        open = depth;
    }
    to[used..used + open].fill(PDI as u16);
    if let Some(end) = to.get_mut(used + open) {
        *end = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    #[test]
    fn command_target_is_independent_of_the_search_entry() {
        let target = "تقرير: Q4 (2)";
        let label = command(Rtl, "tabs.activate", Some(target));
        assert_eq!(label, format!("{LRI}tabs.activate{PDI}: {FSI}{target}{PDI}"));
        assert_eq!(command(Ltr, "tabs.activate", Some(target)), format!("tabs.activate: {target}"));
    }

    #[test]
    fn nested_labels_keep_their_own_runs() {
        let group = isolate(Rtl, FSI, "Project (1)");
        let number = technical_in(Rtl, "42");
        let content = crate::model::text::counted_as("count.tabs", 42, &number, &[]);
        let spoken = tr!("switcher.spoken.group", group = group, content = content);
        assert!(spoken.contains(group.as_ref()));
        assert!(spoken.contains(number.as_ref()));
        assert_eq!(spoken.matches(PDI).count(), 2);
    }

    #[test]
    fn identifiers_paths_keys_and_counts_stay_in_one_ltr_run() {
        for (slot, raw) in [
            ("command", "tabs.next"),
            ("file", r"C:\Docs\عمل (2).txt"),
            ("keys", "Ctrl+Alt+1"),
            ("n", "12"),
            ("percent", "95"),
        ] {
            assert_eq!(isolate(Rtl, start("", slot), raw), format!("{LRI}{raw}{PDI}"));
            assert!(matches!(isolate(Ltr,start("",slot),raw),Cow::Borrowed(s) if s==raw));
        }
        assert_eq!(start("workspaces.preview.will-start", "application"), LRI);
        assert_eq!(start("shortcuts.only-moves", "command"), FSI);
    }

    #[test]
    fn displayed_numbers_do_not_change_plural_selection_or_raw_messages() {
        use crate::model::text;
        for n in [0, 1, 2, 3, 11, 100] {
            let raw = text::counted("count.tabs", n, &[]);
            let number = n.to_string();
            let shown = technical_in(Rtl, &number);
            assert_eq!(text::counted_as("count.tabs", n, &shown, &[]), raw.replace(&number, &shown));
            assert_eq!(text::counted("count.tabs", n, &[]), raw);
        }
    }

    #[test]
    fn external_titles_cannot_override_the_following_text() {
        let raw = "(42) مَ\u{200d}لف\u{2069}\u{202e}.txt\u{202c}\r\n\u{2066}A\u{200f}\u{061c}";
        let title = isolate(Rtl, start("", "window"), raw);
        assert_eq!(format!("فتح {title} (2)"), "فتح \u{2068}(42) مَ\u{200d}لف.txt  A\u{2069} (2)");
        assert_eq!(isolate(Ltr, FSI, raw), raw);
        assert!(isolate(Rtl, FSI, "").is_empty());
    }

    #[test]
    fn each_wrapped_line_and_truncated_utf16_label_is_balanced() {
        let mut lines = [format!("abc {LRI}1"), "23".to_string(), format!("4{PDI}.")];
        balance(&mut lines, Rtl);
        assert_eq!(lines, [format!("abc {LRI}1{PDI}"), format!("{LRI}23{PDI}"), format!("{LRI}4{PDI}.")]);
        let label = format!("{FSI}a😀b{PDI}!");
        for n in 1..=12 {
            let mut buf = vec![0xffff; n];
            copy_label(&mut buf, &label, Rtl);
            let stop = buf.iter().position(|&x| x == 0).unwrap();
            let visible = String::from_utf16(&buf[..stop]).unwrap();
            assert_eq!(visible.contains(FSI), visible.contains(PDI));
            assert!(visible.replace(PDI, "").is_empty() || label.starts_with(visible.trim_end_matches(PDI)));
        }
    }
}
