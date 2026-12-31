//! The film of the README: the real TabSpace, with applications opened by `tests/real-apps.ps1 open -demo`, in front of plain
//! backgrounds that hide the rest of both screens. Each scene is written in the folder `BENCH_SHOTS` as it was on the screen,
//! with the time of every picture: only the parts of 32 pixels that changed since the picture before.

use super::commanding::asks;
use super::mission::{click_on, middle, seen};
use super::*;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread::JoinHandle;
use tabspace::model::input::Binding;
use tabspace::platform::screens::known;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_ESCAPE, VK_F2, VK_F9, VK_F11, VK_RETURN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, DI_NORMAL, DrawIconEx, GetCursorInfo, GetIconInfo, ICONINFO,
};

const PART: usize = 32;

/// A scene being filmed, until it is dropped.
struct Film(Arc<AtomicBool>, Option<JoinHandle<()>>);

impl Drop for Film {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
        if let Some(t) = self.1.take() {
            let _ = t.join();
        }
    }
}

impl Film {
    fn roll(name: &str, area: Rect) -> Result<Self, String> {
        let folder = env::var("BENCH_SHOTS").map_err(|_| "BENCH_SHOTS: folder for the scenes")?;
        let file = File::create(PathBuf::from(folder).join(format!("{name}.film"))).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let seen = stop.clone();
        let thread = std::thread::spawn(move || {
            let _ = record(BufWriter::with_capacity(1 << 22, file), area, &seen);
        });
        pause(350);
        Ok(Self(stop, Some(thread)))
    }
}

fn record(mut out: impl Write, area: Rect, stop: &AtomicBool) -> std::io::Result<()> {
    let (w, h) = (area.w() as usize, area.h() as usize);
    let head = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w as i32,
        biHeight: -(h as i32),
        biPlanes: 1,
        biBitCount: 32,
        ..Default::default()
    };
    let info = BITMAPINFO { bmiHeader: head, ..Default::default() };
    out.write_all(&(w as u32).to_le_bytes())?;
    out.write_all(&(h as u32).to_le_bytes())?;
    let mut before = vec![0u8; w * h * 4];
    let began = Instant::now();
    // SAFETY: objects of this function, freed at its end; `bits` covers `w * h * 4` bytes until then, and nothing draws there
    // while the slice is read, after `GdiFlush`.
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if !bmp.is_null() && !bits.is_null() {
            let old = SelectObject(dc, bmp);
            while !stop.load(Ordering::Relaxed) {
                let turn = Instant::now();
                BitBlt(dc, 0, 0, w as i32, h as i32, screen, area.l, area.t, SRCCOPY | CAPTUREBLT);
                pointer(dc, area);
                GdiFlush();
                let now = std::slice::from_raw_parts(bits.cast::<u8>(), w * h * 4);
                changes(&mut out, began.elapsed().as_millis() as u32, now, &mut before, w, h)?;
                std::thread::sleep(Duration::from_millis(33).saturating_sub(turn.elapsed()));
            }
            SelectObject(dc, old);
            DeleteObject(bmp);
        }
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
    out.flush()
}

/// The pointer is not part of a copy of the screen: drawn where it is, with its real shape.
fn pointer(dc: HDC, area: Rect) {
    let mut c = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    let mut i = ICONINFO::default();
    // SAFETY: structures of this function; the bitmaps given by `GetIconInfo` are freed here.
    unsafe {
        if GetCursorInfo(&mut c) == 0 || c.flags & CURSOR_SHOWING == 0 || GetIconInfo(c.hCursor, &mut i) == 0 {
            return;
        }
        let (x, y) = (c.ptScreenPos.x - area.l - i.xHotspot as i32, c.ptScreenPos.y - area.t - i.yHotspot as i32);
        DrawIconEx(dc, x, y, c.hCursor, 0, 0, 0, std::ptr::null_mut(), DI_NORMAL);
        DeleteObject(i.hbmMask);
        DeleteObject(i.hbmColor);
    }
}

/// Time, number of parts, then for each its number and its pixels.
fn changes(out: &mut impl Write, at: u32, now: &[u8], before: &mut [u8], w: usize, h: usize) -> std::io::Result<()> {
    let across = w.div_ceil(PART);
    let rows = |part: usize| {
        let (x, y) = (part % across * PART, part / across * PART);
        let wide = PART.min(w - x) * 4;
        (y..(y + PART).min(h)).map(move |y| (y * w + x) * 4..(y * w + x) * 4 + wide)
    };
    let new: Vec<usize> =
        (0..across * h.div_ceil(PART)).filter(|&p| rows(p).any(|r| now[r.clone()] != before[r])).collect();
    out.write_all(&at.to_le_bytes())?;
    out.write_all(&(new.len() as u32).to_le_bytes())?;
    for p in new {
        out.write_all(&(p as u32).to_le_bytes())?;
        for r in rows(p) {
            out.write_all(&now[r.clone()])?;
            before[r.clone()].copy_from_slice(&now[r]);
        }
    }
    Ok(())
}

/// The hand: slow at both ends.
fn glide((x, y): (i32, i32), ms: u64) {
    let from = win::cursor();
    let began = Instant::now();
    loop {
        let t = (began.elapsed().as_millis() as f64 / ms as f64).min(1.0);
        let s = t * t * (3.0 - 2.0 * t);
        move_to(from.0 + (f64::from(x - from.0) * s) as i32, from.1 + (f64::from(y - from.1) * s) as i32);
        if t >= 1.0 {
            return;
        }
        pause(8);
    }
}

fn carry(from: (i32, i32), to: (i32, i32), ms: u64) {
    glide(from, 450);
    pause(120);
    press(from.0, from.1);
    pause(120);
    glide(to, ms);
    pause(500);
    button(MOUSEEVENTF_LEFTUP);
}

fn touch(at: (i32, i32), ms: u64) {
    glide(at, ms);
    pause(100);
    click(at.0, at.1);
}

fn type_slowly(text: &str) {
    for c in text.chars() {
        commanding::write(&c.to_string());
        pause(85);
    }
}

fn go(id: u32) -> Check {
    asks(&["screen-spaces", "switch", &format!("id:{id}")])
}

fn mission() -> Result<super::mission::Seen, String> {
    order("mission-control");
    ensure!(until(|| seen().is_some_and(|s| win::foreground().0 == s.win)), "Mission Control does not open");
    pause(250);
    seen().ok_or_else(|| "closed at once".into())
}

fn is_room(id: u32) -> impl Fn(&&(u128, Rect, usize)) -> bool {
    move |s| s.0 >> 96 != 0 && s.0 as u32 == id
}

fn name_room(id: u32, other: u32, name: &str) -> Check {
    mission()?;
    // A click on the selected one would go there: from another one.
    for to in [other, id] {
        if seen().is_some_and(|o| o.selected as u32 != to) {
            click_on(seen().and_then(|o| o.spaces.iter().find(is_room(to)).map(|s| s.1)).ok_or("no such Space")?);
            pause(150);
        }
    }
    keys(&[VK_F2]);
    ensure!(until(|| win::foreground().class() == "TabSpaceRename"), "no field");
    commanding::write(name);
    keys(&[VK_RETURN]);
    pause(200);
    for _ in 0..3 {
        if seen().is_some() {
            keys(&[VK_ESCAPE]);
            pause(200);
        }
    }
    ensure!(until(|| seen().is_none()), "still open");
    Ok(())
}

pub fn film() -> Check {
    let all: Vec<Monitor> = known().iter().map(|k| k.monitor).collect();
    let [m, n] = all[..] else { return Err("two screens are needed".into()) };
    let guests: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split([' ', ','])
        .filter_map(|w| w.parse().ok())
        .map(Win)
        .collect();
    let named = |what: &str| {
        guests
            .iter()
            .copied()
            .find(|w| w.title().contains(what))
            .ok_or(format!("no window {what}: real-apps.ps1 open -demo"))
    };
    let (code, notes, news, plan) = (named("server")?, named("Reading")?, named("Announcement")?, named("Roadmap")?);
    let (terminal, history, talk) = (named("Terminal")?, named("atlas-history")?, named("Atlas talk")?);

    // A little larger than the screen, whose corners and borders would show.
    let back = |m: &Monitor| {
        let r = m.full;
        let w = TestWindow::new("Background", (r.l, r.t, 600, 400), &["plain", "class=TabSpaceBenchBack"]);
        w.win.place(Rect::new(r.l, r.t - 60, r.r, r.b + 40), win::ZOrder::Keep);
        w
    };
    let _backs = [back(&m), back(&n)];
    let put = |w: Win, m: &Monitor, x: i32, y: i32, wide: i32, high: i32| {
        w.place(Rect::new(m.work.l + x, m.work.t + y, m.work.l + x + wide, m.work.t + y + high), win::ZOrder::Keep);
        raise(w);
    };
    let main_places = |scattered: bool| {
        if scattered {
            put(code, &m, 100, 330, 880, 600);
            put(history, &m, 620, 130, 900, 560);
            put(terminal, &m, 1160, 470, 640, 480);
        } else {
            put(history, &m, 140, 215, 1080, 700);
            put(code, &m, 140, 215, 1080, 700);
            put(terminal, &m, 1270, 400, 500, 430);
        }
    };
    // Behind the notes, in the same Space.
    put(talk, &m, 460, 190, 1000, 640);
    put(notes, &m, 330, 130, 1260, 800);
    put(news, &n, 140, 110, 1000, 740);
    put(plan, &n, 140, 110, 1000, 740);
    // Without their list of files.
    for w in [code, talk, notes, news, plan] {
        raise(w);
        let r = w.visible_rect().ok_or("window closed")?;
        click(r.l + 300, r.t + 14);
        pause(900);
        if until(|| win::foreground() == w) {
            keys(&[VK_CONTROL, u16::from(b'B')]);
            pause(500);
        }
    }
    main_places(false);
    pause(600);

    let both =
        Rect::new(m.full.l.min(n.full.l), m.full.t.min(n.full.t), m.full.r.max(n.full.r), m.full.b.max(n.full.b));
    let app = super::screens::start(|s| {
        s.theme = tabspace::model::settings::ThemeChoice::Dark;
        s.screens.give_full("code.exe", true);
        s.bind(Binding::parse("Ctrl+Alt+F9 screen-spaces.toggle-full").expect("a shortcut of the film"));
    });
    let first = |m: &Monitor| super::screens::second_space(m);
    let (a, b) = first(&m)?;
    let (c, d) = first(&n)?;
    super::screens::send(plan, d);
    super::screens::send(talk, b);
    super::screens::send(notes, b);
    for (id, other, name) in [(a, b, "Development"), (b, a, "Research"), (c, d, "News"), (d, c, "Planning")] {
        name_room(id, other, name)?;
    }
    order(&format!("group {} {}", code.0, history.0));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    order(&format!("rename {} Atlas", code.0));
    order(&format!("look {} color teal", code.0));
    order(&format!("name-tab {} History", history.0));
    order(&format!("select {}", code.0));
    // The one that will go to its Space by the mouse waits below.
    raise(terminal);
    pause(600);

    move_to(m.work.l + 1500, m.work.t + 640);
    {
        let _film = Film::roll("1-tabs", m.work)?;
        let t = terminal.visible_rect().ok_or("no terminal")?;
        let to = one()?.empty_point()?;
        carry((t.l + 170, t.t + 16), (to.0.min(one()?.frame.l + 700), to.1), 1000);
        ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "not joined");
        pause(900);
        for i in [1, 0] {
            touch(one()?.tab_point(i)?, 450);
            pause(900);
        }
    }
    {
        let _film = Film::roll("2-split", m.work)?;
        let g = one()?;
        let f = g.frame;
        carry(g.tab_point(2)?, (f.r - 90, (f.t + f.b) / 2), 900);
        ensure!(until(|| one().is_ok_and(|g| g.split.is_some())), "not split");
        pause(700);
        let seam = one()?.split.and_then(|s| s.dividers.first()?.rect()).ok_or("no separator")?;
        let at = middle(seam);
        carry(at, (at.0 + 170, at.1), 800);
        glide((at.0 + 120, f.b + 40), 400);
        pause(800);
    }
    let tabs: Vec<Win> = one()?.tabs.iter().map(|t| t.0).collect();
    order(&format!("workspace save-group {} Release day", tabs[0].0));
    pause(500);
    super::screens::send(notes, a);
    pause(700);
    {
        let _film = Film::roll("3-mission", m.full)?;
        let o = mission()?;
        pause(1200);
        let card = o.cards.iter().find(|c| c.0 == 0).ok_or("no window alone")?.1;
        let to = o.spaces.iter().find(is_room(b)).ok_or("no Space")?.1;
        carry((card.l + 200, card.t + 30), middle(to), 900);
        pause(1100);
        // It is the selected one after the drop: a click goes there.
        touch(middle(o.spaces.iter().find(is_room(b)).ok_or("no Space")?.1), 200);
        ensure!(until(|| seen().is_none()), "still open");
        pause(900);
    }
    go(a)?;
    ensure!(until(|| super::screens::out(notes)), "the notes did not go to their Space");
    move_to(m.work.l + 1500, m.work.t + 700);
    pause(400);
    {
        let _film = Film::roll("4-screens", both)?;
        pause(700);
        go(b)?;
        pause(1400);
        go(a)?;
        pause(1100);
        glide((n.work.r - 80, n.work.b - 60), 500);
        go(d)?;
        pause(1400);
        go(c)?;
        pause(700);
    }
    super::screens::send(talk, a);
    pause(500);
    raise(talk);
    let t = talk.visible_rect().ok_or("no video")?;
    click(t.l + 300, t.t + 14);
    ensure!(until(|| win::foreground() == talk), "the video is not in front: {}", front());
    // Beside the video, which shows its buttons when the pointer moves over it. Then the name of the last Space goes away.
    move_to(m.full.l + 4, (m.full.t + m.full.b) / 2);
    pause(1800);
    {
        // Without the taskbar: the full screen covers it, but not what comes between.
        let _film = Film::roll("5-full", m.work)?;
        let there_and_back = [VK_CONTROL, VK_MENU, VK_F9];
        pause(900);
        keys(&[VK_F11]);
        ensure!(until(|| talk.covers_screen()), "the video is not in full screen");
        ensure!(until(|| super::screens::out(code)), "the full screen has no Space of its own");
        pause(1300);
        keys(&there_and_back);
        ensure!(until(|| super::screens::out(talk) && !super::screens::out(code)), "the rest is not back");
        pause(1500);
        keys(&there_and_back);
        ensure!(until(|| talk.covers_screen() && super::screens::out(code)), "the video is not back");
        pause(1700);
    }
    keys(&[VK_F11]);
    ensure!(until(|| !talk.covers_screen() && !super::screens::out(code)), "the full screen did not end");
    pause(500);
    super::screens::send(talk, b);
    order(&format!("dissolve {}", code.0));
    pause(500);
    main_places(true);
    pause(500);
    move_to(m.work.l + 1500, m.work.b - 40);
    // A real click: the palette then belongs to this window.
    let t = terminal.visible_rect().ok_or("no terminal")?;
    click(t.l + 200, t.t + 14);
    glide((m.work.l + 1500, m.work.b - 30), 200);
    pause(500);
    {
        let _film = Film::roll("6-palette", m.work)?;
        pause(500);
        asks(&["palette", "open"])?;
        ensure!(until(|| win::foreground().class() == "TabSpacePalette"), "no palette: {}", front());
        pause(400);
        type_slowly("release");
        pause(900);
        println!("    palette: {:?}", commanding::palette().map(|p| p.entries.first().map(|e| e.title.clone())));
        keys(&[VK_RETURN]);
        pause(1700);
        println!("    then in front: {}", win::foreground().class());
        if groups().is_empty() {
            keys(&[VK_RETURN]);
        }
        let done = until(|| one().is_ok_and(|g| g.tabs.len() == 3));
        println!("    group back: {done}, {} group(s)", groups().len());
        pause(1100);
        order("workspace close");
        pause(1700);
    }
    go(b)?;
    // TabSpace looks once more at where they came back.
    pause(900);
    put(talk, &m, 1230, 60, 620, 420);
    put(notes, &m, 60, 60, 620, 460);
    pause(300);
    go(a)?;
    order(&format!("select {}", code.0));
    pause(1800);
    {
        let _film = Film::roll("7-quit", m.work)?;
        pause(1100);
        keys(&[VK_CONTROL, VK_MENU, VK_SHIFT, u16::from(b'Q')]);
        let home = until(|| groups().is_empty() && guests.iter().all(|w| !super::screens::out(*w)));
        println!("    every window back: {home}");
        pause(1900);
    }
    drop(app);
    Ok(())
}
