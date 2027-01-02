//! The picture of a group: a sign of TabSpace, the icon of one of its applications, or a file of the user.
//!
//! A file chosen by the user is checked, then copied into the state folder: the original can go, and its path is written
//! nowhere. Nothing is ever downloaded.

#![forbid(unsafe_code)]

use super::*;
use crate::model::app_id;
use crate::model::ico;
use crate::model::look::{Emblem, Picture};
use crate::platform::icon::Icon;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{self, Read};
use std::rc::Rc;

/// Icons kept in memory. Beyond, the oldest one is read again when it is needed.
const KEPT: usize = 32;
/// Files of the user kept in the state folder, before those that serve no more are removed.
const FILES: usize = 32;

/// Number of its file, none for the logo, and its width.
type Loaded = ((Option<u64>, i32), Rc<Icon>);

thread_local! {
    static ICONS: RefCell<VecDeque<Loaded>> = const { RefCell::new(VecDeque::new()) };
}

/// What to draw.
#[derive(Debug, Clone)]
pub(super) enum Sign {
    Glyph(&'static str),
    /// Icon of this window.
    Of(Win),
    Kept(Rc<Icon>),
}

impl PartialEq for Sign {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Self::Glyph(a), Self::Glyph(b)) => a == b,
            (Self::Of(a), Self::Of(b)) => a == b,
            (Self::Kept(a), Self::Kept(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl Eq for Sign {}

impl Sign {
    /// In the middle of `r`, for the usual size of an icon beside a text.
    pub fn draw(&self, c: &mut Canvas, reg: &Registry, r: Rect, side: i32, ink: u32) {
        let (x, y) = ((r.l + r.r - side) / 2, (r.t + r.b - side) / 2);
        match self {
            Self::Glyph(g) => c.text(g, r, Face::Symbol, Align::Center, ink),
            Self::Of(w) => c.icon(reg.get(*w).and_then(|m| m.icon.as_ref()), x, y, side),
            Self::Kept(i) => c.icon(Some(i), x, y, side),
        }
    }
}

fn folder() -> PathBuf {
    state_dir().join("icons")
}
fn file_of(number: u64) -> PathBuf {
    folder().join(format!("{number:016x}.ico"))
}

/// The logo, or the file of the user with this number.
fn kept(number: Option<u64>, side: i32) -> Option<Rc<Icon>> {
    ICONS.with_borrow_mut(|all| {
        if let Some(i) = all.iter().position(|k| k.0 == (number, side)) {
            return Some(all[i].1.clone());
        }
        let icon = match number {
            None => Icon::logo(side)?,
            Some(n) => {
                let path = file_of(n);
                // It may have been changed since it was copied.
                ico::is_sound(&read(&path)?).then(|| Icon::read(&path, side))??
            }
        };
        if all.len() == KEPT {
            all.pop_front();
        }
        all.push_back(((number, side), Rc::new(icon)));
        all.back().map(|k| k.1.clone())
    })
}

/// A file no longer than an icon may be.
fn read(path: &Path) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    fs::File::open(path).ok()?.take(ico::MOST as u64 + 1).read_to_end(&mut out).ok()?;
    Some(out)
}

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

/// Copies the file that the user chose. Does not draw: any thread will do.
pub(super) fn take_in(path: &Path) -> Result<u64, &'static str> {
    let bytes = read(path).ok_or(tr!("icon-file.cannot-read"))?;
    if !ico::is_sound(&bytes) {
        return Err(tr!("icon-file.not-an-icon"));
    }
    let number = ico::number(&bytes);
    if !file_of(number).exists() {
        tidy();
        write(&file_of(number), &bytes).map_err(|_| tr!("icon-file.cannot-copy"))?;
    }
    Ok(number)
}

/// Beyond a number of files, removes those that no group and no workspace names.
fn tidy() {
    let all: Vec<PathBuf> = fs::read_dir(folder()).into_iter().flatten().flatten().map(|e| e.path()).collect();
    let stem = |p: &Path| p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_owned();
    let theirs: Vec<&PathBuf> = all.iter().filter(|p| u64::from_str_radix(&stem(p), 16).is_ok()).collect();
    if theirs.len() < FILES {
        return;
    }
    // The groups remembered now may name a picture that the file does not name yet.
    scribe::SCRIBE.settle();
    let profiles = fs::read_dir(state_dir().join("profiles")).into_iter().flatten().flatten().map(|e| e.path());
    let texts: Vec<String> =
        profiles.chain([persist::session_path()]).filter_map(|p| fs::read_to_string(p).ok()).collect();
    for p in theirs {
        if !texts.iter().any(|t| t.contains(&stem(p))) {
            let _ = fs::remove_file(p);
        }
    }
}

/// File with a sign of TabSpace on a tile of this color: the taskbar only takes files.
fn tile(name: &str, e: Emblem, tint: Option<Tint>) -> Option<PathBuf> {
    let color = tint.map_or_else(|| "plain".to_owned(), Tint::word);
    let path = folder().join(format!("{name}-{color}.ico"));
    if path.exists() {
        return Some(path);
    }
    let back = tint.map_or(0x44_546a, |t| t.rgb(false));
    let ink = if matches!(tint, Some(Tint::Custom(_))) { crate::platform::theme::ink_on(back) } else { 0xffffff };
    let image = |side: i32| {
        let all = Rect::new(0, 0, side, side);
        // At this density, the sign takes six tenths of the tile.
        let mut c = Canvas::new(side, side, (side * 576 / 100) as u32);
        let mut mask = |f: &dyn Fn(&mut Canvas)| {
            c.fill(all, 0, 0, 0);
            f(&mut c);
            c.levels()
        };
        let shape = mask(&|c| c.fill(all, side / 5, side / 5, 0xff_ffff));
        let sign = mask(&|c| c.text(e.glyph(), all, Face::Symbol, Align::Center, 0xff_ffff));
        let point = |(a, s): (u8, u8)| u32::from(a) << 24 | gfx::mix(back, ink, s.into()) & 0xff_ffff;
        (side as u32, shape.into_iter().zip(sign).map(point).collect())
    };
    write(&path, &ico::build(&[16, 24, 32, 48].map(image))).ok()?;
    Some(path)
}

impl App {
    /// The picture that the user gave to a group, if there is one and if it can be shown.
    pub(super) fn sign_of(&self, g: usize) -> Option<Sign> {
        let gr = &self.groups[g];
        match gr.look.picture.as_ref()? {
            Picture::Emblem(e) => Some(Sign::Glyph(e.glyph())),
            Picture::Active => Some(Sign::Of(gr.tabs.active())),
            // Its application may have left the group: another one stands for it until it is back.
            Picture::Application(program) => Some(Sign::Of(self.tab_of(g, program).unwrap_or(gr.tabs.active()))),
            Picture::TabSpace => kept(None, 32).map(Sign::Kept),
            Picture::File(n) => kept(Some(*n), 32).map(Sign::Kept),
        }
    }

    /// Programs of a group, each one once.
    pub(super) fn programs_of(&self, g: usize) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for m in self.groups[g].tabs.items().iter().filter_map(|&w| self.reg.get(w)) {
            let program = program_of(&m.exe).to_lowercase();
            if app_id::is_program(&program) && !out.contains(&program) {
                out.push(program);
            }
        }
        out
    }

    pub(super) fn tab_of(&self, g: usize, program: &str) -> Option<Win> {
        let runs = |w: &&Win| self.reg.get(**w).is_some_and(|m| program_of(&m.exe).eq_ignore_ascii_case(program));
        self.groups[g].tabs.items().iter().find(runs).copied()
    }

    /// The same for the taskbar, which wants a file. `None`: it shows the icon of one of the windows.
    pub(super) fn taskbar_icon(&self, g: usize) -> Option<String> {
        let look = &self.groups[g].look;
        let path = match look.picture.as_ref()? {
            Picture::Emblem(e) => tile(look::name_of(&Emblem::ALL, e), *e, look.tint)?,
            // It would change with each tab, and the button would blink.
            Picture::Active => return None,
            Picture::Application(program) => PathBuf::from(&self.reg.get(self.tab_of(g, program)?)?.exe),
            Picture::TabSpace => std::env::current_exe().ok()?,
            Picture::File(n) => Some(file_of(*n)).filter(|p| p.exists())?,
        };
        Some(format!("{},0", path.to_str()?))
    }

    /// `groups.set-icon`, by the word of the command.
    pub(super) fn set_picture(&mut self, g: usize, word: &str) {
        let picture = match word {
            "file" => return self.choose_picture(g),
            "application" => {
                let exe = self.reg.get(self.groups[g].tabs.active()).map(|m| program_of(&m.exe).to_lowercase());
                exe.filter(|p| app_id::is_program(p)).map(Picture::Application)
            }
            _ => Picture::read(word),
        };
        self.change_look(g, |l| l.picture = picture);
    }

    fn choose_picture(&self, g: usize) {
        let key = self.groups[g].key;
        self.ask(move || space::Reply::Picture(key, files::icon().map(|p| take_in(&p))));
    }

    pub(super) fn picture_chosen(&mut self, key: u64, chosen: Result<u64, &'static str>) {
        match (chosen, self.groups.iter().position(|g| g.key == key)) {
            (Ok(n), Some(g)) => self.change_look(g, |l| l.picture = Some(Picture::File(n))),
            (Err(why), _) => self.notify(why),
            (Ok(_), None) => {}
        }
    }
}

/// Name of the file of a program.
fn program_of(exe: &str) -> &str {
    exe.rsplit(['\\', '/']).next().unwrap_or(exe)
}
