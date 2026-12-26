//! Menus et icône de la zone de notification.

use super::*;

pub(super) fn open_menu(menu: Menu, control: Win, can_move: bool) -> usize {
    let space = if can_move { MF_STRING } else { MF_GRAYED };
    let items: &[(usize, u32, &str)] = match menu {
        Menu::Tray => &[
            (1, MF_STRING, "Nouveau groupe…\tCtrl+Alt+G"),
            (0, MF_SEPARATOR, ""),
            (9, MF_STRING, "Tout restaurer et quitter\tCtrl+Alt+Maj+Q"),
        ],
        Menu::Tab(..) => &[
            (2, MF_STRING, "Détacher cette fenêtre"),
            (3, MF_STRING, "Ajouter des fenêtres…"),
            (4, space, "Envoyer le groupe vers un nouveau bureau"),
            (5, MF_STRING, "Dissoudre le groupe"),
            (0, MF_SEPARATOR, ""),
            (6, MF_STRING, "Fermer cette fenêtre"),
        ],
    };
    let (x, y) = win::cursor();
    // SAFETY: le menu est créé, affiché et détruit ici ; les textes vivent pendant chaque ajout.
    unsafe {
        let m = CreatePopupMenu();
        for &(id, flags, text) in items {
            AppendMenuW(m, flags, id, wide(text).as_ptr());
        }
        control.activate();
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, x, y, 0, control.hwnd(), ptr::null());
        DestroyMenu(m);
        r as usize
    }
}

impl App {
    pub(super) fn on_choice(&mut self, menu: Menu, choice: usize) {
        match (menu, choice) {
            (Menu::Tray, 1) => self.open_picker(None),
            (Menu::Tray, 9) => self.quit(),
            (Menu::Tab(gid, w), c) => {
                let Some(g) = self.index(gid) else { return };
                match c {
                    2 => self.detach(w),
                    3 => self.open_picker(Some(gid)),
                    4 => self.send_to_new_space(g),
                    5 => self.dissolve(g),
                    6 => w.request_close(),
                    _ => {
                        self.groups[g].tabs.active().activate();
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn tray(&self, action: u32) {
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
        for (to, c) in d.szTip.iter_mut().zip(wide("TabSpace (prototype)")) {
            *to = c;
        }
        // SAFETY: structure complète, texte terminé par zéro.
        unsafe { Shell_NotifyIconW(action, &d) };
    }
}
