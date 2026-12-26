//! Comparaison équitable : le même protocole, les mêmes fenêtres et les mêmes instruments pour TabSpace
//! et WindowTabs. Rien ici ne lit l'état interne de TabSpace : tout est observé de l'extérieur.
//!
//! `BANC_PRODUIT=tabspace|windowtabs`, `BANC_WINDOWTABS=<exe>`, `BANC_GROUPES=1..4`, puis `banc comparer`.

use super::*;
use std::path::Path;
use tabspace::platform::window::from_win32;
use windows_sys::Win32::Foundation::{FILETIME, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows_sys::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowRect};

/// Produit mesuré : son processus principal et ses auxiliaires.
pub struct Product {
    pub main: Child,
    pub pids: Vec<u32>,
    is_tabspace: bool,
}

impl Drop for Product {
    fn drop(&mut self) {
        if self.is_tabspace {
            order("quit");
            pause(500);
        }
        // Processus lancé par ce banc ; WindowTabs n'offre pas d'arrêt par commande.
        let _ = self.main.kill();
        let _ = self.main.wait();
    }
}

/// Fenêtres visibles d'un ensemble de processus.
fn windows_of(pids: &[u32]) -> Vec<(Win, Rect)> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        // SAFETY: `out` est le Vec passé à EnumWindows, vivant pendant l'appel.
        unsafe { (*(out as *mut Vec<Win>)).push(Win::from_hwnd(h)) };
        1
    }
    let mut all: Vec<Win> = Vec::new();
    // SAFETY: appel synchrone.
    unsafe { EnumWindows(Some(each), (&raw mut all) as LPARAM) };
    all.into_iter()
        .filter(|w| w.visible() && pids.contains(&w.owner_ids().0))
        .filter_map(|w| {
            let mut r = RECT::default();
            // SAFETY: `r` est valide en écriture.
            unsafe { GetWindowRect(w.hwnd(), &mut r) };
            Some((w, from_win32(r))).filter(|x| x.1.w() > 60 && x.1.h() > 8)
        })
        .collect()
}

/// Barre d'onglets : fenêtre du produit posée au bord haut de `under`.
pub fn strip(pids: &[u32], under: Win) -> Option<(Win, Rect)> {
    let v = under.visible_rect()?;
    windows_of(pids)
        .into_iter()
        .filter(|(_, r)| r.t < v.t + 40 && r.b > v.t - 60 && r.h() < 90 && r.l < v.r && r.r > v.l)
        .max_by_key(|(_, r)| r.w())
}

/// (temps processeur en ms, mémoire privée, ensemble de travail) cumulés.
pub fn usage(pids: &[u32]) -> (f64, f64, f64) {
    let mut sum = (0.0, 0.0, 0.0);
    for &pid in pids {
        // SAFETY: droits de lecture ; poignée fermée par `Handle` ; structures de la taille annoncée.
        unsafe {
            let h = win::Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid));
            let mut t = [FILETIME::default(); 4];
            let [a, b, c, d] = &mut t;
            GetProcessTimes(h.0, a, b, c, d);
            let of = |f: &FILETIME| (u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime)) as f64 / 10_000.0;
            let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
            let size = mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            GetProcessMemoryInfo(h.0, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size);
            sum.0 += of(&t[2]) + of(&t[3]);
            sum.1 += m.PrivateUsage as f64 / 1_048_576.0;
            sum.2 += m.WorkingSetSize as f64 / 1_048_576.0;
        }
    }
    sum
}

/// Couleur réellement affichée à l'écran.
fn pixel(x: i32, y: i32) -> u32 {
    // SAFETY: contexte de l'écran rendu aussitôt.
    unsafe {
        let dc = GetDC(std::ptr::null_mut());
        let c = GetPixel(dc, x, y);
        ReleaseDC(std::ptr::null_mut(), dc);
        c
    }
}

fn stats(v: &mut [f64]) -> String {
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!("médiane {:.1} ms, 95 % {:.1} ms, max {:.1} ms (n={})", at(0.5), at(0.95), at(1.0), v.len())
}

fn json_path(p: &Path) -> String {
    p.display().to_string().replace('\\', "\\\\")
}

pub fn launch(is_tabspace: bool, guinea: &[PathBuf]) -> Result<Product, String> {
    let main = if is_tabspace {
        Command::new(exe("tabspace.exe")).spawn()
    } else {
        let path = PathBuf::from(env::var("BANC_WINDOWTABS").map_err(|_| "BANC_WINDOWTABS absent")?);
        let dir = path.parent().ok_or("dossier de WindowTabs")?;
        let list = guinea.iter().map(|p| format!("\"{}\"", json_path(p))).collect::<Vec<_>>().join(",");
        // Mêmes réglages que les essais de WindowTabs : seules nos fenêtres reçoivent des onglets, et les
        // fonctions que TabSpace n'a pas sont coupées, pour ne pas les compter dans la mesure.
        let settings = format!(
            "{{\"enableTabbingByDefault\":false,\"includedPaths\":[{list}],\"autoGroupingPaths\":[{list}],\
             \"automaticUpdates\":false,\"runAtStartup\":false,\"replaceAltTab\":false,\"combineIconsInTaskbar\":false,\
             \"hideInactiveTabs\":false,\"enableCtrlNumberHotKey\":false,\"enableHoverActivate\":false,\
             \"autoHideMode\":\"Never\",\"alignment\":\"Left\",\"language\":\"en\",\
             \"tabAppearance\":{{\"tabMaxWidth\":160,\"tabHeight\":28,\"tabOverlap\":0,\"tabHeightOffset\":0}}}}"
        );
        fs::write(dir.join("WindowTabsSettings.json"), settings).map_err(|e| e.to_string())?;
        Command::new(&path).current_dir(dir).spawn()
    }
    .map_err(|e| e.to_string())?;
    Ok(Product { pids: vec![main.id()], main, is_tabspace })
}

/// Point à cliquer pour l'onglet `i`, d'après la géométrie publique de chaque produit.
fn tab_at(p: &Product, bar: Rect, n: usize, i: usize, dpi: u32) -> (i32, i32) {
    if p.is_tabspace {
        let r = tab_rects(n, Rect { b: bar.t + scale(36, dpi), ..bar }, dpi)[i];
        (r.l + scale(60, dpi).min(r.w() / 3), (r.t + r.b) / 2)
    } else {
        let w = scale(160, dpi).min(bar.w() / n as i32);
        (bar.l + w * i as i32 + w * 2 / 5, (bar.t + bar.b) / 2)
    }
}

pub fn compare() -> Check {
    let is_tabspace = env::var("BANC_PRODUIT").as_deref() != Ok("windowtabs");
    let count: usize = env::var("BANC_GROUPES").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    // Une copie de l'exécutable par groupe : WindowTabs groupe d'office par application.
    let dir = env::temp_dir().join("tabspace-comparaison");
    let _ = fs::create_dir_all(&dir);
    let mut exes = Vec::new();
    for g in 0..count {
        let to = dir.join(format!("cobaye{g}.exe"));
        fs::copy(exe("cobaye.exe"), &to).map_err(|e| e.to_string())?;
        exes.push(to);
    }
    let mut sets: Vec<Vec<Guinea>> = Vec::new();
    for (g, path) in exes.iter().enumerate() {
        // Assez écartés pour que la barre d'un groupe ne passe pas pour celle de son voisin.
        let at = 130 * g as i32;
        let h = if count > 1 { 400 } else { 520 };
        let names = ["Alpha", "Beta", "Gamma"];
        sets.push(names.iter().map(|n| Guinea::with(path, n, (200 + at, 220 + at, 800, h), &[])).collect());
    }
    let first: Vec<Win> = sets[0].iter().map(|g| g.win).collect();
    if is_tabspace {
        // Groupes créés une fois, puis repris au lancement mesuré, comme WindowTabs reforme les siens.
        let p = Proto::start();
        for s in &sets {
            order(&format!("group {} {} {}", s[0].win.0, s[1].win.0, s[2].win.0));
            pause(300);
        }
        pause(400);
        drop(p);
        pause(400);
    }
    let t = Instant::now();
    let mut p = launch(is_tabspace, &exes)?;
    let ready = |p: &Product| {
        let bars: Vec<Win> = sets.iter().flatten().filter_map(|g| strip(&p.pids, g.win)).map(|b| b.0).collect();
        let mut distinct = bars.clone();
        distinct.sort_by_key(|w| w.0);
        distinct.dedup();
        !bars.is_empty() && distinct.len() == count
    };
    while !ready(&p) && t.elapsed().as_secs() < 15 {
        pause(5);
    }
    ensure!(ready(&p), "groupes non formés : {:?}", windows_of(&p.pids));
    println!("    démarrage : {} ms jusqu'aux barres de {count} groupe(s) de 3 fenêtres", t.elapsed().as_millis());
    pause(1500);
    if is_tabspace {
        p.pids.extend(fiabilite::guard_of(p.main.id()));
    }
    PRODUCT.store(p.main.id(), Ordering::Relaxed);
    pause(4000);
    let (cpu, private, working) = usage(&p.pids);
    let t = Instant::now();
    pause(15_000);
    let idle = usage(&p.pids).0 - cpu;
    println!(
        "    au repos : mémoire privée {private:.1} Mo, ensemble de travail {working:.1} Mo, processeur {idle:.0} ms en {:.0} s",
        t.elapsed().as_secs_f32()
    );
    if count > 1 {
        return Ok(());
    }
    // Étalonnage : chaque onglet cliqué doit amener une fenêtre différente.
    let front_one = || first.iter().copied().find(|w| *w == win::foreground()).unwrap_or(first[0]);
    let (_, bar) = strip(&p.pids, front_one()).ok_or("barre introuvable")?;
    let dpi = Monitor::at_rect(bar).dpi;
    let points: Vec<(i32, i32)> = (0..3).map(|i| tab_at(&p, bar, 3, i, dpi)).collect();
    let mut order_of = Vec::new();
    for &(x, y) in &points {
        click(x, y);
        pause(350);
        order_of.push(win::foreground());
    }
    let mut seen = order_of.clone();
    seen.sort_by_key(|w| w.0);
    seen.dedup();
    ensure!(
        seen.len() == 3 && seen.iter().all(|w| first.contains(w)),
        "onglets non reconnus sur {bar:?} : {order_of:?}"
    );
    let v = order_of[2].visible_rect().ok_or("fenêtre perdue")?;
    let (cx, cy) = ((v.l + v.r) / 2, (v.t + v.b) / 2);
    let mut colors = Vec::new();
    for &(x, y) in &points {
        click(x, y);
        pause(350);
        colors.push(pixel(cx, cy));
    }
    ensure!(colors[0] != colors[1] && colors[1] != colors[2] && colors[0] != colors[2], "couleurs identiques");
    // Activation : clic, puis fenêtre au premier plan. Affichage : clic, puis pixel changé à l'écran.
    let (mut active, mut shown) = (Vec::new(), Vec::new());
    for i in 0..120 {
        let k = (i + 1) % 3;
        move_to(points[k].0, points[k].1);
        pause(70);
        let t = Instant::now();
        press(points[k].0, points[k].1);
        // Relâché aussitôt : garder le bouton enfoncé pourrait retarder un produit qui attend la fin du clic.
        button(MOUSEEVENTF_LEFTUP);
        if i < 60 {
            while win::foreground() != order_of[k] && t.elapsed().as_millis() < 1000 {
                std::hint::spin_loop();
            }
            active.push(t.elapsed().as_secs_f64() * 1000.0);
        } else {
            while pixel(cx, cy) != colors[k] && t.elapsed().as_millis() < 1000 {}
            shown.push(t.elapsed().as_secs_f64() * 1000.0);
        }
    }
    println!("    clic vers fenêtre active : {}", stats(&mut active));
    println!("    clic vers pixels affichés : {}", stats(&mut shown));
    let before = usage(&p.pids).0;
    let work = || is_tabspace.then(|| dump().lines().next().unwrap_or("").to_owned());
    let stats_before = work();
    let t = Instant::now();
    for i in 0..100 {
        let (x, y) = points[(i + 1) % 3];
        click(x, y);
        pause(45);
    }
    let took = t.elapsed().as_secs_f64();
    pause(400);
    println!(
        "    100 changements en {took:.1} s : processeur {:.0} ms, soit {:.1} ms par changement",
        usage(&p.pids).0 - before,
        (usage(&p.pids).0 - before) / 100.0
    );
    if let (Some(a), Some(b)) = (stats_before, work()) {
        println!("      (interne : {a} -> {b})");
    }
    // Déplacement par la barre de titre : retard de la barre d'onglets sur la fenêtre.
    let a = front_one();
    let v = a.visible_rect().ok_or("fenêtre perdue")?;
    let (bw, bar) = strip(&p.pids, a).ok_or("barre introuvable")?;
    let from = (v.r - 260, v.t + 16);
    move_to(from.0, from.1);
    pause(60);
    press(from.0, from.1);
    pause(60);
    let (mut window, mut late) = (Vec::new(), Vec::new());
    for i in 1..=80 {
        let d = if i <= 40 { i * 6 } else { (80 - i) * 6 };
        let t = Instant::now();
        move_to(from.0 + d, from.1 + d / 2);
        let moved = |w: Win, l: i32| w.visible_rect().is_some_and(|r| (r.l - l - d).abs() <= 1);
        while !moved(a, v.l) && t.elapsed().as_millis() < 150 {
            std::hint::spin_loop();
        }
        let mine = t.elapsed();
        while !moved(bw, bar.l) && t.elapsed().as_millis() < 150 {
            std::hint::spin_loop();
        }
        window.push(mine.as_secs_f64() * 1000.0);
        late.push((t.elapsed() - mine).as_secs_f64() * 1000.0);
        pause(8);
    }
    button(MOUSEEVENTF_LEFTUP);
    println!("    déplacement, fenêtre : {}", stats(&mut window));
    println!("    déplacement, retard de la barre sur la fenêtre : {}", stats(&mut late));
    pause(700);
    // Redimensionnement : quand les autres onglets ont-ils la nouvelle taille ?
    let v = a.visible_rect().ok_or("fenêtre perdue")?;
    drag((v.r - 1, v.b - 1), (v.r + 119, v.b + 79), 20);
    let t = Instant::now();
    let same = || {
        let r = a.visible_rect().unwrap_or_default();
        first.iter().all(|w| w.visible_rect().is_some_and(|o| o.close_to(r, 1)))
    };
    while !same() && t.elapsed().as_millis() < 2000 {
        pause(1);
    }
    if same() {
        println!("    autres onglets à la nouvelle taille {} ms après le relâchement", t.elapsed().as_millis());
    } else {
        println!("    les autres onglets ne prennent la nouvelle taille qu'à leur activation");
    }
    Ok(())
}
