//! Directional isolates belong to display strings only. Keep the ordinary translation
//! macros for data shared with search, commands, persistence and programmatic answers.

#![forbid(unsafe_code)]

use crate::model::text::Direction;
use std::borrow::Cow;
use std::fmt::Display;

/// GDI draws the isolates of Unicode (U+2066 to U+2069) as boxes and does not follow them. It follows these older marks,
/// which it does not draw. An RLM on each side separates the run from what is around it, as an isolate would.
const LRE: char = '\u{202a}';
const RLE: char = '\u{202b}';
const PDF: char = '\u{202c}';
const RLM: char = '\u{200f}';

/// Direction of a value inside a label read from right to left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    Left,
    /// The one of its first letter.
    Own,
}

impl Run {
    fn mark(self, raw: &str) -> char {
        let arabic_or_hebrew = |c: char| matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}');
        match raw.chars().find(|c| c.is_alphabetic()) {
            Some(c) if self == Run::Own && arabic_or_hebrew(c) => RLE,
            _ => LRE,
        }
    }
}

/// A title can contain formatting from another program, even a premature end.
/// Preserve joining characters and vowel signs. Paragraph boundaries would end the run.
fn isolate(dir: Direction, run: Run, raw: &str) -> Cow<'_, str> {
    if dir == Direction::Ltr || raw.is_empty() {
        return raw.into();
    }
    let mut out = String::with_capacity(raw.len() + 12);
    out.extend([RLM, run.mark(raw)]);
    for c in raw.chars() {
        match c {
            '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{206f}' => continue,
            '\u{2028}' | '\u{2029}' => out.push(' '),
            _ if c.is_control() => out.push(' '),
            _ => out.push(c),
        }
    }
    out.extend([PDF, RLM]);
    out.into()
}

/// Names and titles take their direction from the first strong character.
pub(super) fn name(raw: &str) -> Cow<'_, str> {
    isolate(Direction::current(), Run::Own, raw)
}

/// Paths, keyboard shortcuts, command identifiers and decimal values.
pub(super) fn technical(raw: &str) -> Cow<'_, str> {
    technical_in(Direction::current(), raw)
}

pub(super) fn technical_in(dir: Direction, raw: &str) -> Cow<'_, str> {
    isolate(dir, Run::Left, raw)
}

/// Command titles are translated, identifiers are ASCII. Neither should
/// determine the direction of a target that follows the colon.
pub(super) fn command(dir: Direction, title: &str, argument: Option<&str>) -> String {
    let Some(argument) = argument else { return title.to_owned() };
    let title = isolate(dir, if title.is_ascii() { Run::Left } else { Run::Own }, title);
    let argument = isolate(dir, Run::Own, argument);
    format!("{title}: {argument}")
}

fn run(key: &str, slot: &str) -> Run {
    match (key, slot) {
        ("workspaces.preview.will-start", "application") => Run::Left,
        // This is the localized title, not a command identifier.
        ("shortcuts.only-moves", "command") => Run::Own,
        (
            _,
            "keys" | "command" | "code" | "file" | "example" | "option" | "n" | "count" | "all" | "bad" | "done"
            | "first" | "last" | "most" | "number" | "percent" | "visible" | "width" | "height" | "screen_width"
            | "screen_height" | "line",
        ) => Run::Left,
        ("tabs.spoken" | "switcher.spoken.tab" | "panes.spoken.row" | "panes.spoken.column", "place") => Run::Left,
        _ => Run::Own,
    }
}

pub(super) fn value(key: &str, slot: &str, v: &dyn Display) -> String {
    let raw = v.to_string();
    isolate(Direction::current(), run(key, slot), &raw).into_owned()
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

/// Each wrapped line is a separate paragraph for GDI. Close and reopen runs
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
                LRE | RLE => open.push(c),
                PDF => {
                    open.pop();
                }
                _ => {}
            }
        }
        line.insert_str(0, &prefix);
        line.extend(std::iter::repeat_n(PDF, open.chars().count()));
    }
}

/// A fixed Windows buffer must not end inside a surrogate pair or leave a run open.
pub(super) fn copy_label(to: &mut [u16], label: &str, dir: Direction) {
    let mut used = 0;
    let mut open = 0;
    for c in label.chars() {
        let depth = match c {
            LRE | RLE if dir == Direction::Rtl => open + 1,
            PDF if open > 0 => open - 1,
            _ => open,
        };
        if used + c.len_utf16() + depth >= to.len() {
            break;
        }
        used += c.encode_utf16(&mut to[used..]).len();
        open = depth;
    }
    to[used..used + open].fill(PDF as u16);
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
        assert_eq!(label, format!("{RLM}{LRE}tabs.activate{PDF}{RLM}: {RLM}{RLE}{target}{PDF}{RLM}"));
        assert_eq!(command(Ltr, "tabs.activate", Some(target)), format!("tabs.activate: {target}"));
    }

    /// Failed with isolates: each mark was a box, as wide as a letter.
    #[test]
    fn the_marks_are_not_drawn() {
        use crate::platform::gfx::{Canvas, Face};
        let c = Canvas::new(1, 1, 96);
        for raw in ["Report", "تقرير Q4", r"C:\App (x86)\", "2026"] {
            for run in [Run::Left, Run::Own] {
                let shown = isolate(Rtl, run, raw);
                assert_ne!(shown, raw);
                for face in [Face::Text, Face::Strong, Face::Title] {
                    // A run of its own can be rounded by a pixel. A box takes more than ten.
                    let more = c.measure(&shown, face) - c.measure(raw, face);
                    assert!(more.abs() <= 2, "{raw}: {more}");
                }
            }
        }
    }

    #[test]
    fn a_name_keeps_the_direction_of_its_first_letter() {
        for (raw, mark) in [("AB مشروع", LRE), ("مشروع AB", RLE), ("(42) مشروع", RLE), ("שלום", RLE), ("2026", LRE)]
        {
            assert_eq!(Run::Own.mark(raw), mark, "{raw}");
            assert_eq!(Run::Left.mark(raw), LRE, "{raw}");
        }
    }

    #[test]
    fn nested_labels_keep_their_own_runs() {
        let group = isolate(Rtl, Run::Own, "Project (1)");
        let number = technical_in(Rtl, "42");
        let content = crate::model::text::counted_as("count.tabs", 42, &number, &[]);
        let spoken = tr!("switcher.spoken.group", group = group, content = content);
        assert!(spoken.contains(group.as_ref()));
        assert!(spoken.contains(number.as_ref()));
        assert_eq!(spoken.matches(PDF).count(), 2);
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
            assert_eq!(isolate(Rtl, run("", slot), raw), format!("{RLM}{LRE}{raw}{PDF}{RLM}"));
            assert!(matches!(isolate(Ltr,run("",slot),raw),Cow::Borrowed(s) if s==raw));
        }
        assert_eq!(run("workspaces.preview.will-start", "application"), Run::Left);
        assert_eq!(run("shortcuts.only-moves", "command"), Run::Own);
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
        let title = isolate(Rtl, run("", "window"), raw);
        assert_eq!(format!("فتح {title} (2)"), "فتح \u{200f}\u{202b}(42) مَ\u{200d}لف.txt  A\u{202c}\u{200f} (2)");
        assert_eq!(isolate(Ltr, Run::Own, raw), raw);
        assert!(isolate(Rtl, Run::Own, "").is_empty());
    }

    #[test]
    fn each_wrapped_line_and_truncated_utf16_label_is_balanced() {
        let mut lines = [format!("abc {LRE}1"), "23".to_string(), format!("4{PDF}.")];
        balance(&mut lines, Rtl);
        assert_eq!(lines, [format!("abc {LRE}1{PDF}"), format!("{LRE}23{PDF}"), format!("{LRE}4{PDF}.")]);
        let label = format!("{LRE}a😀b{PDF}!");
        for n in 1..=12 {
            let mut buf = vec![0xffff; n];
            copy_label(&mut buf, &label, Rtl);
            let stop = buf.iter().position(|&x| x == 0).unwrap();
            let visible = String::from_utf16(&buf[..stop]).unwrap();
            assert_eq!(visible.contains(LRE), visible.contains(PDF));
            assert!(visible.replace(PDF, "").is_empty() || label.starts_with(visible.trim_end_matches(PDF)));
        }
    }
}
