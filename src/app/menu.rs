//! Menus et icône de la zone de notification.

use super::*;
use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_WARNING, NIM_MODIFY};
use windows_sys::Win32::UI::WindowsAndMessaging::{HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING};

/// Menu à ouvrir une fois le contrôleur libéré, car Windows y fait tourner sa propre boucle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Tray,
    Tab(u32, Win),
}

/// Choix de l'utilisateur dans un menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Choice {
    New,
    ForgetWaiting,
    Theme(ThemeChoice),
    Bar(BarSize),
    Regroup(Regroup),
    Hotkeys(bool),
    Include(String),
    Quit,
    Detach,
    Add,
    ToNewSpace,
    Dissolve,
    Exclude,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Item {
    Line,
    Do(Choice, String),
    /// Option d'un réglage, cochée ou non.
    Option(Choice, &'static str, bool),
    Off(&'static str),
    Sub(&'static str, Vec<Item>),
}

/// Remplit un menu ; `choices` reçoit les choix dans l'ordre de leurs identifiants (1, 2, 3…).
fn build(items: &[Item], choices: &mut Vec<Choice>) -> HMENU {
    // SAFETY: appel sans argument.
    let m = unsafe { CreatePopupMenu() };
    for i in items {
        let (flags, id, text) = match i {
            Item::Line => (MF_SEPARATOR, 0, ""),
            Item::Off(text) => (MF_STRING | MF_GRAYED, 0, *text),
            Item::Sub(text, inner) => (MF_POPUP, build(inner, choices) as usize, *text),
            Item::Do(c, text) => {
                choices.push(c.clone());
                (MF_STRING, choices.len(), text.as_str())
            }
            Item::Option(c, text, on) => {
                choices.push(c.clone());
                (if *on { MF_CHECKED } else { MF_STRING }, choices.len(), *text)
            }
        };
        // SAFETY: le texte vit pendant l'appel ; un sous-menu est détruit avec son parent.
        unsafe { AppendMenuW(m, flags, id, wide(text).as_ptr()) };
    }
    m
}

/// Ouvre un menu et attend le choix. Aucun emprunt du contrôleur ne doit être en cours.
pub(super) fn open(items: &[Item], control: Win) -> Option<Choice> {
    let mut choices = Vec::new();
    let m = build(items, &mut choices);
    let (x, y) = win::cursor();
    control.activate();
    // SAFETY: menu créé juste au-dessus, détruit ici une seule fois.
    let id = unsafe {
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, x, y, 0, control.hwnd(), ptr::null());
        DestroyMenu(m);
        r as usize
    };
    (id > 0).then(|| choices.swap_remove(id - 1))
}

impl App {
    pub(super) fn menu_items(&self, menu: Menu) -> Vec<Item> {
        match menu {
            Menu::Tray => self.tray_items(),
            Menu::Tab(_, w) => self.tab_items(w),
        }
    }

    fn tray_items(&self) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let s = &self.settings;
        let mut items = vec![act(Choice::New, "Nouveau groupe…\tCtrl+Alt+G")];
        if self.waiting.iter().any(|a| !a.missing().is_empty()) {
            items.push(act(Choice::ForgetWaiting, "Ne plus attendre les fenêtres absentes"));
        }
        let theme = |t, text| Item::Option(Choice::Theme(t), text, s.theme == t);
        let bar = |b, text| Item::Option(Choice::Bar(b), text, s.bar == b);
        let regroup = |r, text| Item::Option(Choice::Regroup(r), text, s.regroup == r);
        let excluded: Vec<Item> = if s.excluded().is_empty() {
            vec![Item::Off("Aucune. Clic droit sur un onglet pour en ajouter une.")]
        } else {
            let undo = |e: &String| Item::Do(Choice::Include(e.clone()), format!("Autoriser de nouveau {e}"));
            s.excluded().iter().map(undo).collect()
        };
        let themes = vec![
            theme(ThemeChoice::System, "Comme Windows"),
            theme(ThemeChoice::Light, "Clair"),
            theme(ThemeChoice::Dark, "Sombre"),
        ];
        let regroups = vec![
            regroup(Regroup::Applications, "Avec les mêmes applications"),
            regroup(Regroup::SameWindows, "Seulement si les fenêtres sont encore ouvertes"),
            regroup(Regroup::Never, "Jamais"),
        ];
        items.extend([
            Item::Line,
            Item::Sub("Thème", themes),
            Item::Sub("Hauteur de la barre", vec![bar(BarSize::Normal, "Normale"), bar(BarSize::Compact, "Compacte")]),
            Item::Sub("Au démarrage, reformer les groupes", regroups),
            Item::Sub("Applications exclues", excluded),
            Item::Option(Choice::Hotkeys(!s.hotkeys), "Raccourcis clavier", s.hotkeys),
            Item::Line,
            act(Choice::Quit, "Tout restaurer et quitter\tCtrl+Alt+Maj+Q"),
        ]);
        items
    }

    fn tab_items(&self, w: Win) -> Vec<Item> {
        let act = |c, text: &str| Item::Do(c, text.to_owned());
        let app = self.reg.get(w).map_or("cette application", |m| stem(&m.exe));
        let space = "Envoyer le groupe vers un nouveau bureau";
        vec![
            act(Choice::Detach, "Détacher cette fenêtre"),
            act(Choice::Add, "Ajouter des fenêtres…"),
            if self.spaces_ok { act(Choice::ToNewSpace, space) } else { Item::Off(space) },
            act(Choice::Dissolve, "Dissoudre le groupe"),
            Item::Line,
            act(Choice::Exclude, &format!("Ne jamais grouper {app}")),
            act(Choice::Close, "Fermer cette fenêtre"),
        ]
    }

    pub(super) fn on_choice(&mut self, menu: Menu, choice: Option<Choice>) {
        let tab = if let Menu::Tab(gid, w) = menu { self.index(gid).map(|g| (g, gid, w)) } else { None };
        match (choice, tab) {
            (Some(Choice::New), _) => self.open_picker(None),
            (Some(Choice::Quit), _) => self.quit(),
            (Some(Choice::ForgetWaiting), _) => {
                self.waiting.clear();
                self.save_session();
            }
            (Some(Choice::Theme(t)), _) => self.set(|s| s.theme = t),
            (Some(Choice::Bar(b)), _) => self.set(|s| s.bar = b),
            (Some(Choice::Regroup(r)), _) => self.set(|s| s.regroup = r),
            (Some(Choice::Hotkeys(on)), _) => self.set(|s| s.hotkeys = on),
            (Some(Choice::Include(e)), _) => self.set(|s| s.include(&e)),
            (Some(Choice::Detach), Some((_, _, w))) => self.detach(w),
            (Some(Choice::Add), Some((_, gid, _))) => self.open_picker(Some(gid)),
            (Some(Choice::ToNewSpace), Some((g, ..))) => self.send_to_new_space(g),
            (Some(Choice::Dissolve), Some((g, ..))) => self.dissolve(g, Why::Dissolved),
            (Some(Choice::Exclude), Some((_, _, w))) => self.exclude(w),
            (Some(Choice::Close), Some((_, _, w))) => {
                self.reg.close(w, Asked::Menu);
            }
            // Menu refermé sans choix : le clavier revient à l'application.
            (None, Some((g, ..))) => {
                self.groups[g].tabs.active().activate();
            }
            _ => {}
        }
    }

    /// Change un réglage, l'enregistre et l'applique aussitôt.
    pub(super) fn set(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.settings.clone();
        change(&mut self.settings);
        if self.settings == before {
            return;
        }
        self.save_settings();
        if self.settings.hotkeys != before.hotkeys {
            self.bind_keys();
        }
        self.theme = Theme::current(self.settings.theme);
        for g in 0..self.groups.len() {
            if self.settings.bar != before.bar {
                let dpi = self.groups[g].monitor().dpi;
                // Le haut de la barre ne bouge pas : les fenêtres gagnent ou rendent la différence.
                self.groups[g].frame.t += self.bar_height(dpi) - scale(before.bar.height(), dpi);
                self.align(g);
                self.arm(g, Timer::Verify, SETTLE_MS);
            }
            self.render(g);
        }
    }

    fn icon_data(&self) -> NOTIFYICONDATAW {
        let mut d = NOTIFYICONDATAW {
            cbSize: mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.control.hwnd(),
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: TRAY,
            // SAFETY: icône du système, jamais libérée.
            hIcon: unsafe { LoadIconW(ptr::null_mut(), IDI_APPLICATION) },
            ..Default::default()
        };
        fill(&mut d.szTip, "TabSpace");
        d
    }

    pub(super) fn tray(&self, action: u32) {
        let d = self.icon_data();
        // SAFETY: structure complète, texte terminé par zéro.
        unsafe { Shell_NotifyIconW(action, &d) };
    }

    /// Prévient l'utilisateur d'un problème qu'il doit connaître.
    pub(super) fn notify(&self, text: &str) {
        let mut d = self.icon_data();
        d.uFlags |= NIF_INFO;
        d.dwInfoFlags = NIIF_WARNING;
        fill(&mut d.szInfoTitle, "TabSpace");
        fill(&mut d.szInfo, text);
        // SAFETY: structure complète, textes terminés par zéro.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &d) };
    }
}

/// Copie un texte dans un tampon fixe, coupé si nécessaire et toujours terminé par zéro.
fn fill(to: &mut [u16], text: &str) {
    let room = to.len() - 1;
    for (t, c) in to.iter_mut().zip(text.encode_utf16().take(room)) {
        *t = c;
    }
}
