//! Scénarios de fiabilité : pannes, identité des fenêtres, groupes mémorisés, réglages, Snap et Win+D.

use super::*;
use tabspace::model::settings::Settings;
use tabspace::platform::window::process_birth;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SMTO_ABORTIFHUNG, SW_HIDE, SW_SHOW, SendMessageTimeoutW, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_QUERYENDSESSION,
};

fn session_text() -> String {
    fs::read_to_string(state_dir().join("groupes.txt")).unwrap_or_default()
}

/// Journal de diagnostic écrit depuis `from`.
fn diary(from: usize) -> String {
    let all = fs::read_to_string(state_dir().join("diagnostic.log")).unwrap_or_default();
    all.get(from..).unwrap_or(&all).to_owned()
}

fn diary_len() -> usize {
    fs::metadata(state_dir().join("diagnostic.log")).map_or(0, |m| m.len() as usize)
}

fn write_settings(change: impl FnOnce(&mut Settings)) {
    let mut s = Settings::default();
    change(&mut s);
    let _ = fs::create_dir_all(state_dir());
    fs::write(state_dir().join("reglages.txt"), s.to_text()).expect("réglages du banc");
}

fn control() -> Win {
    // SAFETY: classe terminée par zéro.
    Win::from_hwnd(unsafe { FindWindowW(win::wide(tabspace::app::CONTROL_CLASS).as_ptr(), std::ptr::null()) })
}

fn tell(message: u32, w: usize) {
    let mut out = 0;
    // SAFETY: message sans pointeur vers la fenêtre de contrôle du TabSpace du banc.
    unsafe { SendMessageTimeoutW(control().hwnd(), message, w, 0, SMTO_ABORTIFHUNG, 2000, &mut out) };
}

pub fn guard_of(main: u32) -> Option<u32> {
    let out = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "(Get-CimInstance Win32_Process -Filter \"ParentProcessId={main} AND Name='tabspace.exe'\").ProcessId"
            ),
        ])
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).split_whitespace().next()?.parse().ok()
}

/// Tue un TabSpace lancé par ce banc.
fn kill(pid: u32) -> bool {
    Command::new("taskkill")
        .args(["/F", "/PID", &pid.to_string()])
        .stdout(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Le gardien est tué : un autre prend sa place, puis protège vraiment.
pub fn guard_relaunched() -> Check {
    let mut s = trio()?;
    let log = diary_len();
    let me = s.proto.0.id();
    let first = guard_of(me).ok_or("gardien introuvable")?;
    ensure!(kill(first), "gardien non tué");
    ensure!(until(|| diary(log).contains("gardien disparu, relancé")), "gardien non relancé : {}", diary(log));
    let second = guard_of(me).ok_or("aucun nouveau gardien")?;
    ensure!(second != first, "même gardien");
    pause(200);
    s.proto.0.kill().map_err(|e| e.to_string())?;
    let back = || [&s.a, &s.b, &s.c].iter().all(|g| g.win.rect() == Some(g.start));
    ensure!(until(back), "le second gardien n'a pas rendu les fenêtres");
    Ok(())
}

/// Un gardien en retard ne défait pas les groupes du lancement suivant.
pub fn late_guard() -> Check {
    let s = trio()?;
    let before = one()?;
    // Gardien d'un programme déjà mort : il voit tout de suite la fin, et trouve le journal d'un autre.
    let mut dead =
        Command::new("cmd").args(["/C", "exit"]).creation_flags(0x0800_0000).spawn().map_err(|e| e.to_string())?;
    let pid = dead.id();
    let _ = dead.wait();
    let log = diary_len();
    let st = Command::new(exe("tabspace.exe")).args(["--surveille", &pid.to_string()]).status();
    ensure!(st.is_ok(), "gardien non lancé");
    ensure!(diary(log).contains("journal d'un autre lancement"), "refus non consigné : {}", diary(log));
    let after = steady()?;
    ensure!(
        after.frame == before.frame && after.tabs.len() == 3 && journal_path().exists(),
        "groupe défait : {after:?}"
    );
    drop(s);
    Ok(())
}

/// Numéros réutilisés, ou Windows redémarré : un vieux journal ne touche aucune fenêtre.
pub fn stale_journal() -> Check {
    let g = Guinea::new("Alpha", (150, 220, 800, 520), &[]);
    let pid = g.win.owner_ids().0;
    let born = process_birth(pid).ok_or("date de création illisible")?;
    let entry = |pid, born| Entry {
        win: g.win,
        pid,
        born,
        show: Show::Normal,
        rect: Rect::new(10, 10, 300, 200),
        normal: Rect::new(10, 10, 300, 200),
        desktop: 0,
    };
    for (case, e) in [("processus différent", entry(pid + 4, born)), ("date différente", entry(pid, born - 1))] {
        let j = Journal { entries: vec![e], owner: Some((1, 1)), ..Journal::default() };
        j.save(&journal_path()).map_err(|e| e.to_string())?;
        let p = Proto::start();
        pause(300);
        ensure!(g.win.rect() == Some(g.start), "{case} : la fenêtre a été déplacée");
        ensure!(!journal_path().exists(), "{case} : journal périmé conservé");
        drop(p);
    }
    // Contre-épreuve : avec la bonne identité, la même entrée déplace bien la fenêtre.
    Journal { entries: vec![entry(pid, born)], ..Journal::default() }
        .save(&journal_path())
        .map_err(|e| e.to_string())?;
    let p = Proto::start();
    ensure!(until(|| g.win.rect() == Some(Rect::new(10, 10, 300, 200))), "entrée valable ignorée");
    drop(p);
    // L'écran d'origine a été débranché : la fenêtre doit revenir en vue, avec sa taille.
    let away = Rect::new(31_000, 9_000, 31_500, 9_400);
    Journal { entries: vec![Entry { rect: away, normal: away, ..entry(pid, born) }], ..Journal::default() }
        .save(&journal_path())
        .map_err(|e| e.to_string())?;
    let p = Proto::start();
    ensure!(
        until(|| g.win.rect().is_some_and(|r| r.w() == 500 && Monitor::shows(Rect { b: r.t + 30, ..r }))),
        "fenêtre rendue hors des écrans : {:?}",
        g.win.rect()
    );
    drop(p);
    Ok(())
}

fn order_of(g: &GroupView) -> Vec<Win> {
    g.tabs.iter().map(|t| t.0).collect()
}

/// Les groupes survivent à un arrêt, à un plantage, puis au remplacement d'une fenêtre par une autre.
pub fn remembered() -> Check {
    let Set { a, b, c, mut proto } = trio()?;
    let (from, to) = (one()?.tab_point(2), one()?.tab_point(0));
    drag(from, (to.0 - 20, to.1), 20);
    let want = steady()?;
    ensure!(order_of(&want) == [c.win, a.win, b.win], "ordre de départ : {want:?}");
    // Un simple changement d'onglet n'est écrit qu'à l'arrêt : il doit l'être.
    let (x, y) = want.tab_point(1);
    click(x, y);
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(a.win))), "clic sans effet ({})", front());
    let want = steady()?;
    drop(proto);
    ensure!(until(|| a.win.rect() == Some(a.start)), "Alpha non rendue à l'arrêt");
    proto = Proto::again();
    let g = steady()?;
    ensure!(order_of(&g) == order_of(&want) && g.frame == want.frame, "après arrêt : {g:?} au lieu de {want:?}");
    ensure!(g.active == want.active, "onglet actif perdu");
    // Plantage : le gardien rend les places, le lancement suivant reforme le groupe.
    proto.0.kill().map_err(|e| e.to_string())?;
    ensure!(until(|| c.win.rect() == Some(c.start) && !journal_path().exists()), "non rendues après plantage");
    proto = Proto::again();
    let g = steady()?;
    ensure!(order_of(&g) == order_of(&want) && g.frame == want.frame, "après plantage : {g:?}");
    // Comme après un redémarrage de Windows : une fenêtre d'origine n'existe plus.
    drop(proto);
    drop(a);
    proto = Proto::again();
    ensure!(steady()?.tabs.len() == 2 && dump().contains("attendus=1"), "une fenêtre devait être attendue");
    let late = Guinea::new("Retardataire", (300, 200, 500, 380), &[]);
    late.win.activate();
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 3)), "fenêtre attendue ignorée ({})", front());
    let g = steady()?;
    ensure!(order_of(&g) == [c.win, late.win, b.win], "place perdue : {g:?}");
    ensure!(dump().contains("attendus=0"), "attente non terminée");
    // Une fenêtre de plus n'est pas attendue : elle reste seule.
    let extra = Guinea::new("Etrangere", (1000, 200, 420, 300), &[]);
    extra.win.activate();
    pause(400);
    ensure!(one()?.tabs.len() == 3 && extra.win.rect() == Some(extra.start), "fenêtre non attendue absorbée");
    // Dissous par l'utilisateur : oublié.
    order(&format!("dissolve {}", b.win.0));
    ensure!(until(|| groups().is_empty()) && session_text().is_empty(), "groupe dissous encore mémorisé");
    drop(proto);
    Ok(())
}

/// Windows ferme la session : les applications partent avant nous, le groupe reste mémorisé.
pub fn session_end() -> Check {
    let Set { a, b, c, proto } = trio()?;
    let saved = session_text();
    ensure!(saved.matches("\nf\t").count() == 3, "groupe non mémorisé : {saved}");
    tell(WM_QUERYENDSESSION, 0);
    drop(a);
    drop(b);
    ensure!(until(|| groups().is_empty()), "le groupe devait disparaître");
    ensure!(session_text() == saved, "les fenêtres fermées avec la session ont été oubliées");
    tell(WM_ENDSESSION, 0);
    ensure!(c.win.visible(), "Gamma a disparu");
    drop(proto);
    Ok(())
}

/// Une application se cache (zone de notification), puis revient.
pub fn hidden_and_back() -> Check {
    let s = trio()?;
    let log = diary_len();
    s.b.win.show_async(SW_HIDE);
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "onglet d'une fenêtre cachée");
    ensure!(diary(log).contains("cachée par son application"), "non consigné : {}", diary(log));
    steady()?;
    keys(&[VK_MENU]);
    keys(&[VK_MENU]);
    s.b.win.show_async(SW_SHOW);
    pause(60);
    s.b.win.activate();
    ensure!(
        until(|| one().is_ok_and(|g| g.tabs.len() == 3)),
        "la fenêtre revenue n'a pas repris sa place ({})",
        front()
    );
    let g = steady()?;
    ensure!(order_of(&g) == [s.a.win, s.b.win, s.c.win], "ordre : {g:?}");
    Ok(())
}

/// Une application exclue n'est jamais touchée ; exclure en cours de route libère ses fenêtres.
pub fn excluded() -> Check {
    let a = Guinea::new("Alpha", (150, 220, 800, 520), &[]);
    let b = Guinea::new("Beta", (420, 300, 620, 420), &[]);
    write_settings(|s| s.exclude("cobaye.exe"));
    let p = Proto::again();
    order(&format!("group {} {}", a.win.0, b.win.0));
    pause(400);
    ensure!(groups().is_empty() && a.win.rect() == Some(a.start) && b.win.rect() == Some(b.start), "exclusion ignorée");
    ensure!(!journal_path().exists(), "journal écrit pour rien");
    drop(p);
    let s = trio()?;
    order(&format!("exclude {}", s.a.win.0));
    ensure!(until(|| groups().is_empty()), "les fenêtres exclues sont restées groupées");
    let text = fs::read_to_string(state_dir().join("reglages.txt")).unwrap_or_default();
    ensure!(text.contains("exclure = cobaye.exe"), "exclusion non enregistrée");
    ensure!([&s.a, &s.b, &s.c].iter().all(|g| g.win.visible() && !g.win.minimized()), "fenêtre perdue");
    Ok(())
}

/// La croix : agit au relâchement, et seulement si le bouton a été enfoncé dessus.
pub fn close_cross() -> Check {
    let s = trio()?;
    let g = one()?;
    let cross = |g: &GroupView, i: usize| {
        let (x, y) = g.tab_point(i);
        let w = tab_rects(g.tabs.len(), g.frame, g.dpi())[i].w();
        (x - scale(50, g.dpi()).min(w / 2) + w - scale(16, g.dpi()), y)
    };
    let (x, y) = cross(&g, 1);
    // Enfoncé sur la croix, relâché ailleurs : renoncement.
    drag((x, y), (x, y + 200), 6);
    pause(200);
    ensure!(s.b.win.exists() && one()?.tabs.len() == 3, "fermée malgré le renoncement");
    // Enfoncé ailleurs, relâché sur la croix.
    let e = g.empty_point();
    drag(e, (e.0 - 1, e.1), 1);
    ensure!(s.b.win.exists(), "fermée sans clic sur la croix");
    // Bouton du milieu enfoncé hors des onglets, relâché sur l'un d'eux.
    let ((ex, ey), (tx, ty)) = (g.empty_point(), one()?.tab_point(1));
    move_to(ex, ey);
    pause(30);
    button(MOUSEEVENTF_MIDDLEDOWN);
    move_to(tx, ty);
    pause(30);
    button(MOUSEEVENTF_MIDDLEUP);
    pause(300);
    ensure!(s.b.win.exists(), "fermée par un clic du milieu commencé ailleurs");
    let log = diary_len();
    let (x, y) = cross(&one()?, 1);
    click(x, y);
    ensure!(until(|| !s.b.win.exists()), "la croix ne ferme pas");
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 2)), "onglet fermé encore là");
    ensure!(diary(log).contains("fermeture demandée par TabSpace (Cross)"), "origine non consignée : {}", diary(log));
    steady()?;
    // Une fenêtre qui part toute seule ne doit pas nous être attribuée.
    let mut s = s;
    let log = diary_len();
    let _ = s.a.child.kill();
    ensure!(until(|| diary(log).contains("suite :")), "départ non consigné : {}", diary(log));
    let d = diary(log);
    ensure!(
        d.contains("aucune fermeture demandée") && d.contains("son programme est terminé"),
        "mauvaise explication : {d}"
    );
    Ok(())
}

/// Réductions à des moments quelconques, avec une application lente : aucune ne reste affichée.
pub fn minimize_storm() -> Check {
    let a = Guinea::new("Alpha", (150, 220, 800, 520), &[]);
    let b = Guinea::new("Beta", (420, 300, 620, 420), &["perso", "lent=250"]);
    let c = Guinea::new("Gamma", (90, 330, 700, 460), &[]);
    let p = Proto::start();
    order(&format!("group {} {} {}", a.win.0, b.win.0, c.win.0));
    steady()?;
    let all = [a.win, b.win, c.win];
    let log = diary_len();
    let (mut worst, mut seed) = (0, 12_345u32);
    for i in 0..18 {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let r = (seed >> 16) as usize;
        let g = one()?;
        let (x, y) = g.tab_point(r % 3);
        click(x, y);
        if r & 8 != 0 {
            all[r / 16 % 3].show_async(SW_MAXIMIZE);
        }
        pause(((r >> 6) % 160) as u64);
        let t = Instant::now();
        all[(r >> 4) % 3].show_async(SW_MINIMIZE);
        ensure!(
            until(|| all.iter().all(|w| w.minimized())),
            "tour {i} : reste affiché {:?}",
            all.map(|w| w.minimized())
        );
        worst = worst.max(t.elapsed().as_millis());
        pause(((r >> 9) % 200) as u64);
        ensure!(all.iter().all(|w| w.minimized()), "tour {i} : une fenêtre est réapparue");
        let back = all[(r >> 5) % 3];
        back.show_async(SW_RESTORE);
        ensure!(until(|| all.iter().all(|w| !w.minimized())), "tour {i} : retour incomplet");
        pause(250);
        ensure!(until(|| one().is_ok_and(|g| g.shown && !g.min)), "tour {i} : barre absente");
        // Rappelée par un autre programme, elle peut revenir derrière une fenêtre de l'utilisateur.
        raise(back);
        let v = back.visible_rect().unwrap_or_default();
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
        steady()?;
    }
    let again = diary(log).matches("réduction incomplète").count();
    println!("    18 réductions, la plus longue {worst} ms, {again} relance(s) nécessaire(s)");
    drop(p);
    Ok(())
}

/// Barre compacte : 28 pixels logiques, et retour à la normale sans relancer.
pub fn compact_bar() -> Check {
    let s = trio()?;
    let g = one()?;
    let bar = |g: &GroupView| g.bar.and_then(|b| b.rect()).unwrap_or_default();
    let (top, bottom) = (bar(&g).t, g.frame.b);
    order("set barre compacte");
    pause(500);
    let g = one()?;
    ensure!(g.aligned() && g.frame.t - bar(&g).t == scale(28, g.dpi()), "compacte : {g:?}");
    ensure!(bar(&g).t == top && g.frame.b == bottom, "la barre ou le bas a bougé");
    order("set barre normale");
    pause(500);
    let g = steady()?;
    ensure!(bar(&g).t == top && g.frame.b == bottom, "retour à la normale : {g:?}");
    for t in ["sombre", "clair", "systeme"] {
        order(&format!("set theme {t}"));
    }
    steady()?;
    drop(s);
    Ok(())
}

/// Ctrl+Alt+Maj+flèche déplace l'onglet actif ; le nouvel ordre est mémorisé.
pub fn keyboard() -> Check {
    let s = trio()?;
    keys(&[VK_CONTROL, VK_MENU, VK_RIGHT]);
    ensure!(until(|| win::foreground() == s.b.win), "Ctrl+Alt+Droite");
    keys(&[VK_CONTROL, VK_MENU, VK_SHIFT, VK_RIGHT]);
    ensure!(until(|| one().is_ok_and(|g| order_of(&g) == [s.a.win, s.c.win, s.b.win])), "Maj+Droite : {:?}", one());
    ensure!(one()?.active == Some(s.b.win), "l'onglet déplacé doit rester actif");
    // Sélecteur entièrement au clavier.
    let d = Guinea::new("Delta", (300, 300, 640, 420), &[]);
    let e = Guinea::new("Epsilon", (340, 340, 640, 420), &[]);
    order("picker");
    ensure!(until(|| win::foreground().class() == "TabSpaceChoix"), "sélecteur absent ({})", front());
    for w in [e.win, d.win] {
        // Les fenêtres sont listées de la plus haute à la plus basse, hors groupes existants.
        let at = win::applications().iter().filter(|w| ![s.a.win, s.b.win, s.c.win].contains(w)).position(|x| *x == w);
        ensure!(at.is_some_and(|i| i < 2), "fenêtre du banc absente de la liste");
    }
    for k in [VK_DOWN, VK_SPACE, VK_DOWN, VK_SPACE, VK_RETURN] {
        keys(&[k]);
        pause(30);
    }
    ensure!(until(|| groups().len() == 2), "groupe non créé au clavier");
    let g = groups()[1].clone();
    ensure!(g.tabs.iter().all(|t| [d.win, e.win].contains(&t.0)), "mauvaises fenêtres : {g:?}");
    order("set raccourcis non");
    keys(&[VK_CONTROL, VK_MENU, VK_LEFT]);
    let f = win::foreground();
    pause(200);
    ensure!(win::foreground() == f, "raccourci encore actif");
    Ok(())
}

/// Les écrans changent sous le groupe : il suit sa fenêtre active et reste entier.
pub fn display_change() -> Check {
    let s = trio()?;
    let g = one()?;
    // Ce que fait Windows quand un écran disparaît : chaque fenêtre est déplacée séparément.
    s.a.win.place(g.frame.offset(-60, 90), ZOrder::Keep);
    s.b.win.place(g.frame.offset(30, 10), ZOrder::Keep);
    tell(WM_DISPLAYCHANGE, 32);
    pause(1100);
    let g2 = steady()?;
    ensure!(g2.frame == g.frame.offset(-60, 90), "cadre {:?} au lieu de {:?}", g2.frame, g.frame.offset(-60, 90));
    // Agrandi : le groupe continue de remplir la zone de travail.
    s.a.win.show_async(SW_MAXIMIZE);
    pause(500);
    tell(WM_DISPLAYCHANGE, 32);
    pause(1100);
    let g3 = steady()?;
    let m = Monitor::at_rect(g3.frame);
    ensure!(g3.max && g3.frame.b == m.work.b && g3.frame.t == m.work.t + scale(36, m.dpi), "agrandi : {g3:?}");
    Ok(())
}

/// Bureau virtuel temporaire : ce qui s'y passe ne touche pas les fenêtres de l'utilisateur.
struct Isolated {
    sp: Spaces,
    home: u128,
    here: u128,
    theirs: Vec<(Win, Option<Rect>, bool)>,
}

impl Isolated {
    fn go(&self, to: u128) -> bool {
        for key in [VK_RIGHT, VK_LEFT] {
            for _ in 0..8 {
                if self.sp.current() == Some(to) {
                    return true;
                }
                keys(&[VK_LWIN, VK_CONTROL, key]);
                pause(450);
            }
        }
        self.sp.current() == Some(to)
    }
    fn enter() -> Result<Self, String> {
        let sp = Spaces::open();
        let home = sp.current().ok_or("bureaux virtuels indisponibles")?;
        let theirs = win::applications().into_iter().map(|w| (w, w.rect(), w.minimized())).collect();
        let here = sp.create().ok_or("bureau non créé")?;
        // Noté sur le disque : un essai interrompu ne doit pas laisser ce bureau à l'utilisateur.
        let _ = fs::create_dir_all(state_dir());
        let _ = fs::write(temporary_path(), format!("{here:x} {home:x}"));
        let it = Self { sp, home, here, theirs };
        ensure!(it.go(here), "bureau temporaire inaccessible");
        pause(300);
        Ok(it)
    }
    fn untouched(&self) -> Check {
        for (w, r, m) in &self.theirs {
            ensure!(
                !w.exists() || (w.rect() == *r && w.minimized() == *m),
                "fenêtre étrangère modifiée : {}",
                w.class()
            );
        }
        Ok(())
    }
}

impl Drop for Isolated {
    fn drop(&mut self) {
        self.go(self.home);
        if self.sp.remove(self.here, self.home) {
            let _ = fs::remove_file(temporary_path());
        }
    }
}

fn temporary_path() -> PathBuf {
    state_dir().join("bureau-essai.txt")
}

/// Supprime le bureau temporaire d'un essai interrompu, s'il en reste un.
pub fn remove_leftover_desktop() {
    let Ok(text) = fs::read_to_string(temporary_path()) else { return };
    let ids: Vec<u128> = text.split_whitespace().filter_map(|s| u128::from_str_radix(s, 16).ok()).collect();
    if let [here, home] = ids[..] {
        let sp = Spaces::open();
        // Windows ramène l'utilisateur et ses fenêtres éventuelles sur le bureau de départ.
        println!("bureau temporaire supprimé : {}", sp.remove(here, home));
    }
    let _ = fs::remove_file(temporary_path());
}

/// Supprime les bureaux cités dans `BANC_BUREAUX`, seulement s'ils sont vides et sans être devant.
pub fn remove_empty_desktops() -> Check {
    unsafe extern "system" fn each(h: windows_sys::Win32::Foundation::HWND, out: isize) -> i32 {
        // SAFETY: `out` est le Vec passé à EnumWindows, vivant pendant l'appel.
        unsafe { (*(out as *mut Vec<Win>)).push(Win::from_hwnd(h)) };
        1
    }
    let mut all: Vec<Win> = Vec::new();
    // SAFETY: appel synchrone.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows(Some(each), (&raw mut all) as isize) };
    let sp = Spaces::open();
    let home = sp.current().ok_or("bureaux virtuels indisponibles")?;
    for id in env::var("BANC_BUREAUX").unwrap_or_default().split_whitespace() {
        let d = u128::from_str_radix(&id.replace('-', ""), 16).map_err(|e| e.to_string())?;
        let there: Vec<String> = all.iter().filter(|w| sp.desktop_of(**w) == d).map(|w| w.class()).collect();
        let removed = d != home && there.is_empty() && sp.remove(d, home);
        println!("    {id} : {} fenêtre(s) {there:?}, supprimé : {removed}", there.len());
    }
    Ok(())
}

fn native(codes: &[u16]) {
    only_ours(win::foreground(), "un raccourci");
    keys(codes);
}

/// Suites de touches essayées avec Win, chacune depuis une fenêtre libre.
const SNAPS: [(&str, &[u16]); 5] = [
    ("gauche", &[VK_LEFT]),
    ("droite", &[VK_RIGHT]),
    ("gauche haut", &[VK_LEFT, VK_UP]),
    ("droite bas", &[VK_RIGHT, VK_DOWN]),
    ("gauche droite", &[VK_LEFT, VK_RIGHT]),
];

/// Garde Win enfoncée pendant toute la suite, comme à la main : l'assistant d'ancrage n'apparaît qu'après.
fn snap_with(keys_of: &[u16]) {
    only_ours(win::foreground(), "un raccourci");
    key_part(VK_LWIN, true);
    for &k in keys_of {
        key_part(k, true);
        key_part(k, false);
        pause(500);
    }
    key_part(VK_LWIN, false);
    pause(500);
    if !win::foreground().class().starts_with("TabSpaceCobaye") {
        keys(&[VK_LWIN, VK_ESCAPE]);
        pause(300);
    }
}

/// Win+flèches : le groupe, barre comprise, occupe la même case qu'une fenêtre seule.
pub fn snap() -> Check {
    let iso = Isolated::enter()?;
    let mut cells = Vec::new();
    for (name, k) in SNAPS {
        let w = Guinea::new("Temoin", (300, 250, 800, 520), &[]);
        w.win.activate();
        let v = w.win.visible_rect().unwrap_or_default();
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
        snap_with(k);
        let cell = w.win.visible_rect().ok_or("témoin perdu")?;
        println!("    témoin {name} : {cell:?}, ancrée={}", w.win.arranged());
        // Libérée, une fenêtre reprend la place qu'elle avait, et non une case.
        cells.push(Some(cell).filter(|_| w.win.arranged()));
    }
    let mut wrong = Vec::new();
    for ((name, k), cell) in SNAPS.into_iter().zip(cells) {
        let s = trio()?;
        let above = |g: &GroupView| Rect { t: g.frame.t - scale(36, g.dpi()), ..g.frame };
        let home = above(&steady()?);
        snap_with(k);
        let g = steady()?;
        let whole = above(&g);
        println!("    groupe {name} : barre comprise {whole:?}");
        if !whole.close_to(cell.unwrap_or(home), 2) {
            wrong.push(name);
        }
        let (x, y) = g.tab_point(1);
        click(x, y);
        ensure!(until(|| win::foreground() == s.b.win), "{name} : onglet inactif une fois ancré");
        ensure!(steady()?.frame == g.frame, "{name} : le cadre change avec l'onglet");
        drop(s);
    }
    ensure!(wrong.is_empty(), "case différente de celle d'une fenêtre seule : {wrong:?}");
    iso.untouched()
}

/// Un panneau de Windows (menu Démarrer, notification) a le clavier : un clic sur un onglet l'active quand même.
pub fn shell_panel() -> Check {
    let panel = || win::foreground().class() == "Windows.UI.Core.CoreWindow";
    if panel() {
        // Menu resté ouvert : la touche Windows le referme.
        keys(&[VK_LWIN]);
        ensure!(until(|| !panel()), "un panneau de Windows était déjà ouvert");
        pause(500);
    }
    let _s = trio()?;
    for i in 0..3 {
        keys(&[VK_LWIN]);
        let open = until(panel);
        pause(400);
        let front_before = front();
        let g = one()?;
        // Le premier onglet : les autres peuvent être cachés par le menu.
        let (x, y) = g.tab_point(0);
        click(x, y);
        let done = until(|| win::foreground() == g.tabs[0].0);
        println!("    panneau devant : {open} ({front_before}), essai {i}, onglet activé : {done}");
        ensure!(open, "le menu Démarrer ne s'est pas ouvert ({front_before})");
        ensure!(done, "essai {i} : onglet non activé (devant : {})", front());
        steady()?;
        println!("    après l'onglet 0 : {} ; onglets en {:?} et {:?}", front(), g.tab_point(0), g.tab_point(2));
        let (x, y) = g.tab_point(2);
        // SAFETY: appel sans pointeur.
        let under = || Win::from_hwnd(unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) });
        ensure!(until(|| Some(under()) == g.bar), "essai {i} : le panneau ne se referme pas ({})", front());
        click(x, y);
        ensure!(until(|| win::foreground() == g.tabs[2].0), "essai {i} : clic suivant sans effet");
        println!("    après l'onglet 2 : {}", front());
        ensure!(one()?.bar.is_some_and(Win::refuses_activation), "la barre est restée activable");
    }
    Ok(())
}

/// Win+D : le groupe disparaît, puis revient entier.
pub fn show_desktop() -> Check {
    let iso = Isolated::enter()?;
    let s = trio()?;
    let f = one()?.frame;
    for turn in 0..3 {
        native(&[VK_LWIN, b'D'.into()]);
        pause(900);
        let seen = |g: &Guinea| !g.win.minimized() && on_top(g.win);
        println!(
            "    Win+D {turn} : réduites {:?}, barre visible {}",
            [&s.a, &s.b, &s.c].map(|g| g.win.minimized()),
            one()?.shown
        );
        ensure!(![&s.a, &s.b, &s.c].iter().any(|g| seen(g)), "une fenêtre reste affichée");
        ensure!(!one()?.bar.is_some_and(|b| b.visible() && on_top(b)), "la barre reste affichée");
        keys(&[VK_LWIN, b'D'.into()]);
        pause(1200);
        let g = steady()?;
        ensure!(g.frame.close_to(f, 1) && g.tabs.iter().all(|t| !t.0.minimized()), "retour {turn} : {g:?}");
        let (x, y) = g.tab_point(turn % 3);
        click(x, y);
        ensure!(until(|| win::foreground() == g.tabs[turn % 3].0), "onglets inactifs au retour");
        steady()?;
    }
    drop(s);
    iso.untouched()
}

/// Vrai si le milieu haut de la fenêtre est réellement ce que l'on voit à cet endroit.
fn on_top(w: Win) -> bool {
    let Some(r) = w.visible_rect() else { return false };
    // SAFETY: appel sans pointeur.
    let under = unsafe { GetAncestor(WindowFromPoint(POINT { x: (r.l + r.r) / 2, y: r.t + 12 }), GA_ROOT) };
    Win::from_hwnd(under) == w
}

/// Applications réelles malmenées pendant 50 s : aucune fenêtre ne doit disparaître.
///
/// `BANC_FENETRES` donne leurs numéros. Avec `BANC_TEMOIN=1`, les mêmes réductions et agrandissements
/// sont faits sans TabSpace, pour savoir si une disparition lui est due.
pub fn endurance() -> Check {
    let wins: Vec<Win> = env::var("BANC_FENETRES")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|v| v.parse().ok())
        .map(Win)
        .filter(|w| w.exists())
        .collect();
    ensure!(wins.len() > 1, "il faut au moins deux fenêtres réelles, lancées pour l'essai");
    let alone = env::var_os("BANC_TEMOIN").is_some();
    let name = |w: Win| {
        let p = win::process_path(w.owner_ids().0).unwrap_or_default();
        format!("{} {}", w.0, p.rsplit('\\').next().unwrap_or("?"))
    };
    let names: Vec<String> = wins.iter().map(|&w| name(w)).collect();
    let start: Vec<Option<Rect>> = wins.iter().map(|w| w.rect()).collect();
    let group = || order(&format!("group {}", wins.iter().map(|w| w.0.to_string()).collect::<Vec<_>>().join(" ")));
    let mut proto = (!alone).then(Proto::start);
    if proto.is_some() {
        group();
        pause(900);
    }
    let log = diary_len();
    let (began, mut seed, mut turns, mut kills) = (Instant::now(), 2026u32, 0, 0);
    let mut last = "départ";
    while began.elapsed().as_secs() < 50 {
        for (w, n) in wins.iter().zip(&names) {
            ensure!(w.exists(), "tour {turns}, après « {last} » : {n} a disparu.\n{}", diary(log));
        }
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let r = (seed >> 16) as usize;
        let w = wins[(r >> 3) % wins.len()];
        turns += 1;
        match r % 8 {
            0..=2 if !alone => {
                last = "clic sur un onglet";
                if let Some(g) = one().ok().filter(|g| g.shown) {
                    // Une fenêtre de l'utilisateur a pu passer devant pendant une réduction.
                    g.bar.into_iter().chain(g.active).for_each(raise);
                    let (x, y) = g.tab_point(r % g.tabs.len());
                    click(x, y);
                }
            }
            3 | 4 => {
                last = "agrandir puis restaurer";
                w.show_async(SW_MAXIMIZE);
                pause(500);
                w.show_async(SW_RESTORE);
            }
            5 | 6 => {
                last = "réduire puis rappeler";
                w.show_async(SW_MINIMIZE);
                if alone {
                    wins.iter().for_each(|w| w.show_async(SW_MINIMIZE));
                }
                ensure!(
                    until(|| wins.iter().all(|w| w.minimized())),
                    "tour {turns} : {} réduite, restent {:?} ; {:?}\n{}",
                    name(w),
                    wins.iter().filter(|w| !w.minimized()).map(|&w| name(w)).collect::<Vec<_>>(),
                    one(),
                    diary(log)
                );
                wins.iter().take(if alone { wins.len() } else { 1 }).for_each(|w| w.show_async(SW_RESTORE));
            }
            _ if !alone && kills < 3 => {
                last = "TabSpace tué, réparé, relancé";
                kills += 1;
                if let Some(p) = proto.as_mut() {
                    p.0.kill().map_err(|e| e.to_string())?;
                }
                ensure!(until(|| !journal_path().exists()), "gardien muet");
                proto = Some(Proto::again());
            }
            _ => last = "attente",
        }
        pause(350);
    }
    let retries = diary(log).matches("réduction incomplète").count();
    drop(proto);
    pause(900);
    for ((w, n), r) in wins.iter().zip(&names).zip(&start) {
        ensure!(w.exists() && w.visible(), "{n} a disparu à la fin\n{}", diary(log));
        if !alone && w.rect() != *r {
            println!("    {n} rendue en {:?} au lieu de {r:?}", w.rect());
        }
    }
    println!(
        "    {turns} actions sur {} fenêtres, {kills} arrêts brutaux, {retries} relance(s) de réduction",
        wins.len()
    );
    Ok(())
}
