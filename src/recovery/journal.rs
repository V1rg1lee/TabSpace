//! Recovery journal: the original state of each window, written before any change.
//!
//! It contains no window title. The file is replaced atomically.

#![forbid(unsafe_code)]

use crate::model::geom::Rect;
use crate::platform::window::Win;
use crate::recovery::dressed::Dressed;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Original display state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Normal,
    Maximized,
    Minimized,
}

/// Window as it was before joining a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub win: Win,
    pub pid: u32,
    /// Creation date of the process: avoids touching a window that reused the identifier.
    pub born: u64,
    pub show: Show,
    /// Real position when it joined.
    pub rect: Rect,
    /// "Normal" position remembered by Windows (work area coordinates).
    pub normal: Rect,
    /// Virtual desktop to come back to while the window is being moved to another one, else 0.
    pub desktop: u128,
    /// Kept above the other windows by TabSpace, with its group. It was not before.
    pub raised: bool,
}

/// Complete content of the journal.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Journal {
    /// Program that wrote this journal (number and creation date). A late guardian must not replay the
    /// journal of the next run.
    pub owner: Option<(u32, u64)>,
    pub entries: Vec<Entry>,
    /// Virtual desktops created for a move that has not ended.
    pub desktops: Vec<u128>,
    /// Windows that share the button of their group in the taskbar. Kept until what they said before is back.
    pub taskbar: Vec<Dressed>,
}

/// State folder: `TABSPACE_DIR`, else `state` next to the executable.
pub fn state_dir() -> PathBuf {
    env::var_os("TABSPACE_DIR").map(PathBuf::from).unwrap_or_else(|| {
        let exe = env::current_exe().unwrap_or_default();
        exe.parent().unwrap_or(Path::new(".")).join("state")
    })
}

/// Names shared by the programs of one TabSpace, such as its window class. `TABSPACE_INSTANCE` sets a second TabSpace
/// apart: the bench runs its own without disturbing the one in daily use.
pub fn instance_name(base: &str) -> String {
    env::var("TABSPACE_INSTANCE").map_or_else(|_| base.to_owned(), |i| format!("{base}-{i}"))
}

pub fn journal_path() -> PathBuf {
    state_dir().join("journal.txt")
}

impl Journal {
    pub fn to_text(&self) -> String {
        let mut s = String::from("tabspace-journal 1\n");
        if let Some((pid, born)) = self.owner {
            s += &format!("p {pid} {born}\n");
        }
        for e in &self.entries {
            let show = match e.show {
                Show::Normal => 'n',
                Show::Maximized => 'x',
                Show::Minimized => 'm',
            };
            let (a, b) = (e.rect, e.normal);
            s += &format!(
                "w {} {} {} {show} {} {} {} {} {} {} {} {} {:x}\n",
                e.win.0, e.pid, e.born, a.l, a.t, a.r, a.b, b.l, b.t, b.r, b.b, e.desktop
            );
            if e.raised {
                s += &format!("t {}\n", e.win.0);
            }
        }
        for d in &self.desktops {
            s += &format!("d {d:x}\n");
        }
        for b in &self.taskbar {
            s += &format!("b {}\n", b.encode());
        }
        s + "end\n"
    }

    /// Reads a journal back; damaged lines are ignored one by one.
    pub fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            match f.as_slice() {
                ["w", rest @ ..] => out.entries.extend(parse_entry(rest)),
                ["p", pid, born] => out.owner = pid.parse().ok().zip(born.parse().ok()),
                ["t", win] => {
                    let of = |e: &&mut Entry| win.parse() == Ok(e.win.0);
                    out.entries.iter_mut().filter(of).for_each(|e| e.raised = true);
                }
                ["b", rest @ ..] => out.taskbar.extend(Dressed::decode(rest)),
                ["d", id] => out.desktops.extend(u128::from_str_radix(id, 16)),
                _ => {}
            }
        }
        out
    }

    fn is_empty(&self) -> bool {
        self.entries.is_empty() && self.desktops.is_empty() && self.taskbar.is_empty()
    }

    /// Reads the journal; `None` if it does not exist or contains nothing.
    pub fn load(path: &Path) -> Option<Self> {
        // A damaged letter costs its line only, not the return of every window.
        let j = Self::parse(&String::from_utf8_lossy(&fs::read(path).ok()?));
        (!j.is_empty()).then_some(j)
    }

    /// Writes the journal, or removes it if it is empty.
    ///
    /// # Errors Any file system error. The caller must then change no window.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.is_empty() {
            return match fs::remove_file(path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.to_text())?;
        fs::rename(&tmp, path)
    }
}

fn parse_entry(f: &[&str]) -> Option<Entry> {
    let [win, pid, born, show, nums @ .., desktop] = f else { return None };
    let n: Vec<i32> = nums.iter().map(|x| x.parse()).collect::<Result<_, _>>().ok()?;
    let &[a, b, c, d, e, g, h, i] = n.as_slice() else { return None };
    Some(Entry {
        win: Win(win.parse().ok()?),
        pid: pid.parse().ok()?,
        born: born.parse().ok()?,
        show: match *show {
            "n" => Show::Normal,
            "x" => Show::Maximized,
            "m" => Show::Minimized,
            _ => return None,
        },
        rect: Rect::new(a, b, c, d),
        normal: Rect::new(e, g, h, i),
        desktop: u128::from_str_radix(desktop, 16).ok()?,
        raised: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recovery::dressed::dress;

    fn sample() -> Journal {
        let e = |w, show| Entry {
            win: Win(w),
            pid: 42,
            born: 133_000_000_000,
            show,
            rect: Rect::new(-1428, -1180, 492, -148),
            normal: Rect::new(1, 2, 3, 4),
            desktop: u128::MAX - 5,
            raised: show == Show::Maximized,
        };
        Journal {
            owner: Some((4242, 133_000_000_001)),
            entries: vec![e(65_552, Show::Normal), e(7, Show::Maximized), e(9, Show::Minimized)],
            desktops: vec![0x1234_5678],
            taskbar: vec![Dressed {
                win: Win(7),
                pid: 42,
                born: 133_000_000_000,
                before: Default::default(),
                wrote: dress(9, "Work | home", None, true),
            }],
        }
    }

    #[test]
    fn text_round_trip() {
        assert_eq!(Journal::parse(&sample().to_text()), sample());
    }

    #[test]
    fn a_truncated_file_still_yields_every_complete_line() {
        let text = sample().to_text();
        for cut in 0..text.len() {
            let got = Journal::parse(&text[..cut]);
            let whole = text[..cut].lines().filter(|l| l.starts_with("w ")).count();
            assert!(got.entries.len() + 1 >= whole, "cut at {cut}");
        }
    }

    #[test]
    fn a_record_of_the_taskbar_alone_is_kept() {
        let p = env::temp_dir().join(format!("tabspace-test-b-{}.txt", std::process::id()));
        let j = Journal { taskbar: sample().taskbar, ..Journal::default() };
        j.save(&p).expect("write");
        assert_eq!(Journal::load(&p), Some(j));
        Journal::default().save(&p).expect("removal");
    }

    #[test]
    fn a_damaged_letter_costs_its_line_only() {
        let p = env::temp_dir().join(format!("tabspace-test-d-{}.txt", std::process::id()));
        let mut bytes = sample().to_text().into_bytes();
        let at = bytes.windows(2).position(|w| w == b"b ").expect("the record of the taskbar");
        // No text of Windows nor of Rust has this byte alone.
        bytes[at + 2] = 0xff;
        fs::write(&p, bytes).expect("write");
        let back = Journal::load(&p).expect("a journal");
        assert_eq!((back.entries, back.desktops), (sample().entries, sample().desktops));
        Journal::default().save(&p).expect("removal");
    }

    #[test]
    fn saving_an_empty_journal_removes_the_file() {
        let p = env::temp_dir().join(format!("tabspace-test-{}.txt", std::process::id()));
        sample().save(&p).expect("write");
        assert_eq!(Journal::load(&p), Some(sample()));
        Journal::default().save(&p).expect("suppression");
        assert!(Journal::load(&p).is_none() && !p.exists());
    }
}
