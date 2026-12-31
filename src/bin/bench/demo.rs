//! Pictures for the documentation: dedicated test windows only, in front of a plain background that hides the rest of
//! the screen. Written as bitmaps in the folder `BENCH_SHOTS`.

use super::dragging::Hold;
use super::*;
use std::path::PathBuf;
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GdiFlush, GetDC, ReleaseDC, SRCCOPY, SelectObject,
};

/// Saves a part of the screen.
pub fn shot(name: &str, r: Rect) -> Check {
    let folder = PathBuf::from(env::var("BENCH_SHOTS").map_err(|_| "BENCH_SHOTS: folder for the pictures")?);
    let (w, h) = (r.w(), r.h());
    let size = w as usize * h as usize * 4;
    let head = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        ..Default::default()
    };
    let info = BITMAPINFO { bmiHeader: head, ..Default::default() };
    // SAFETY: every object is created, used and freed here; `bits` covers `size` bytes until `DeleteObject`.
    let pixels = unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        ensure!(!bmp.is_null() && !bits.is_null(), "no bitmap");
        let old = SelectObject(dc, bmp);
        BitBlt(dc, 0, 0, w, h, screen, r.l, r.t, SRCCOPY | CAPTUREBLT);
        GdiFlush();
        let pixels = std::slice::from_raw_parts(bits.cast::<u8>(), size).to_vec();
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
        pixels
    };
    let mut out = Vec::with_capacity(size + 54);
    out.extend(b"BM");
    for v in [54 + size as u32, 0, 54, 40, w as u32, h.wrapping_neg() as u32, 1 | 32 << 16] {
        out.extend(v.to_le_bytes());
    }
    out.resize(54, 0);
    out.extend(pixels);
    std::fs::write(folder.join(format!("{name}.bmp")), out).map_err(|e| e.to_string())
}

pub fn app(title: &str, at: (i32, i32, i32, i32), icon: &str) -> TestWindow {
    TestWindow::new(title, at, &[icon])
}

pub fn demo() -> Check {
    for theme in ["dark", "light"] {
        let _back = TestWindow::new("Background", (-20, -60, 1960, 1200), &["plain"]);
        let left = [
            app("Quarterly report", (150, 220, 800, 520), "icon=14"),
            app("Pictures", (170, 240, 800, 520), "icon=108"),
            app("Music for the long evenings of winter, volume 2", (190, 260, 800, 520), "icon=103"),
            app("Settings", (210, 280, 800, 520), "icon=109"),
        ];
        let right = [app("Notes", (1080, 330, 720, 460), "icon=97"), app("Archive", (1100, 350, 720, 460), "icon=165")];
        let _p = Instance::start();
        order(&format!("set theme {theme}"));
        for w in [&left[..], &right[..]] {
            let list: Vec<String> = w.iter().map(|t| t.win.0.to_string()).collect();
            order(&format!("group {}", list.join(" ")));
        }
        ensure!(until(|| groups().len() == 2), "groups missing");
        order(&format!("rename {} Work", left[0].win.0));
        order("set previews yes");
        pause(400);
        let g = groups();
        for (g, i) in [(&g[1], 0), (&g[0], 0)] {
            let (x, y) = g.tab_point(i)?;
            click(x, y);
            pause(300);
        }
        let name = |s: &str| format!("{s}-{theme}");
        let g = groups();
        let near = |g: &GroupView, h: i32| Rect::new(g.frame.l - 20, g.frame.t - 56, g.frame.r + 20, g.frame.t + h);
        let (x, y) = g[0].tab_point(1)?;
        move_to(x, y);
        pause(150);
        shot(&name("bar"), near(&g[0], 90))?;
        pause(700);
        shot(&name("preview"), near(&g[0], 280))?;
        // A tab carried to the other group.
        let all = Rect::new(100, 130, 1860, 840);
        let mut h = Hold::on(g[0].tab_point(1)?);
        h.to((g[1].layout().gap(1), g[1].frame.t - 14), 25);
        pause(150);
        shot(&name("move"), all)?;
        h.to((1300, 260), 10);
        h.to((950, 765), 10);
        pause(150);
        shot(&name("detach"), Rect::new(100, 130, 1860, 1025))?;
        keys(&[windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE]);
        pause(80);
        h.rest();
        let mut h = Hold::on(g[1].empty_point()?);
        h.to((g[0].layout().gap(2), g[0].frame.t - 14), 25);
        pause(250);
        shot(&name("merge"), Rect::new(0, 130, 1100, 840))?;
        h.rest();
        pause(500);
        let g = one()?;
        shot(&name("merged"), near(&g, 90))?;
        order("set bar compact");
        pause(400);
        shot(&name("compact"), near(&g, 90))?;
    }
    Ok(())
}

/// Pictures of what 0.5.1 adds: pins, names, colors, several tabs in hand, sides.
pub fn demo_tabs() -> Check {
    for theme in ["dark", "light"] {
        let _back = TestWindow::new("Background", (-20, -60, 1960, 1200), &["plain"]);
        let left = [
            app("Mail", (150, 220, 800, 520), "icon=20"),
            app("Calendar", (170, 240, 800, 520), "icon=109"),
            app("Quarterly report", (190, 260, 800, 520), "icon=14"),
            app("Pictures", (210, 280, 800, 520), "icon=108"),
            app("Untitled 3", (230, 300, 800, 520), "icon=97"),
        ];
        let right = [
            app("Notes", (1080, 330, 720, 460), "icon=97"),
            app("Archive", (1100, 350, 720, 460), "icon=165"),
            app("Music", (1120, 370, 720, 460), "icon=103"),
        ];
        let _p = Instance::start();
        order(&format!("set theme {theme}"));
        let ids = |w: &[TestWindow]| w.iter().map(|t| t.win.0.to_string()).collect::<Vec<_>>().join(" ");
        order(&format!("group {}", ids(&left)));
        order(&format!("group {}", ids(&right)));
        ensure!(until(|| groups().len() == 2), "groups missing");
        let (l, r) = (left[0].win.0, right[0].win.0);
        order(&format!("rename {l} Work"));
        order(&format!("look {l} color teal"));
        order(&format!("look {l} icon work"));
        order(&format!("pin {}", ids(&left[..2])));
        order(&format!("name-tab {} Budget 2027", left[4].win.0));
        order(&format!("tab-color {} orange", left[4].win.0));
        order(&format!("tab-color {} blue", left[2].win.0));
        pause(300);
        let find = |w: Win| groups().into_iter().find(|g| g.tabs.iter().any(|t| t.0 == w)).ok_or("group lost");
        let (x, y) = find(left[2].win)?.tab_point(2)?;
        click(x, y);
        pause(300);
        let g = find(left[0].win)?;
        let name = |s: &str| format!("{s}-{theme}");
        shot(&name("tabs"), Rect::new(g.frame.l - 20, g.frame.t - 56, g.frame.r + 20, g.frame.t + 90))?;
        // Two tabs in hand.
        super::experience::click_with(&[VK_CONTROL], g.tab_point(4)?);
        let mut h = Hold::on(g.tab_point(4)?);
        let to = find(right[0].win)?;
        h.to((to.layout().gap(1), to.frame.t - 14), 25);
        pause(200);
        shot(&name("choose"), Rect::new(100, 130, 1860, 840))?;
        keys(&[windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE]);
        pause(80);
        h.rest();
        keys(&[windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE]);
        order(&format!("look {l} side left"));
        order(&format!("look {r} side right"));
        order(&format!("look {r} bar icons"));
        move_to(1000, 900);
        pause(600);
        shot(&name("sides"), Rect::new(100, 130, 1860, 840))?;
    }
    Ok(())
}

/// Several tabs visible at once, in both themes, then the steps of a short animation.
pub fn demo_split() -> Check {
    for theme in ["light", "dark"] {
        let _back = TestWindow::new("Background", (-20, -60, 1960, 1200), &["plain"]);
        let at = (360, 260, 1200, 640);
        let wins = [
            app("Report", at, "icon=14"),
            app("Figures", at, "icon=165"),
            app("Notes", at, "icon=97"),
            app("Mail", at, "icon=20"),
        ];
        let _p = Instance::start();
        order(&format!("set theme {theme}"));
        let first = wins[0].win.0;
        order(&format!("group {}", wins.iter().map(|w| w.win.0.to_string()).collect::<Vec<_>>().join(" ")));
        ensure!(until(|| groups().len() == 1), "group missing");
        order(&format!("rename {first} Work"));
        order(&format!("look {first} color teal"));
        order(&format!("look {first} icon work"));
        order(&format!("select {first}"));
        pause(600);
        let area = Rect::new(280, 160, 1660, 960);
        let name = |s: &str| format!("split-{s}-{theme}");
        let mut step = 0;
        let mut frame = || {
            step += 1;
            if theme == "light" { shot(&format!("split-step-{step}"), area) } else { Ok(()) }
        };
        let f = one()?.frame;
        move_to(f.l + 300, f.b + 30);
        frame()?;
        // The second tab, to the right of its group.
        let mut h = Hold::on(one()?.tab_point(1)?);
        h.to((f.r - 90, (f.t + f.b) / 2), 20);
        pause(600);
        shot(&name("drop"), area)?;
        frame()?;
        h.rest();
        pause(300);
        move_to(f.l + 300, f.b + 30);
        pause(200);
        shot(&name("row"), area)?;
        frame()?;
        let seam = || -> Result<(i32, i32), String> {
            let r = one()?.split.and_then(|s| s.dividers.first()?.rect()).ok_or("no separator")?;
            Ok(((r.l + r.r) / 2, (r.t + r.b) / 2))
        };
        let mut h = Hold::on(seam()?);
        h.by(170, 0, 20);
        pause(200);
        shot(&name("separator"), area)?;
        frame()?;
        h.rest();
        order(&format!("pane add {}", wins[2].win.0));
        pause(500);
        shot(&name("three"), area)?;
        frame()?;
        order(&format!("pane show {} column", wins[1].win.0));
        pause(500);
        shot(&name("column"), area)?;
        frame()?;
        order(&format!("pane close {first}"));
        pause(400);
        frame()?;
    }
    Ok(())
}
