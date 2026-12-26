//! Vie des groupes : adoption, départ, dissolution, fin du programme.

use super::*;

impl App {
    // --- Vie des groupes ---------------------------------------------------------------------

    /// Prépare une fenêtre à entrer dans un groupe. Le journal est écrit avant tout changement.
    pub(super) fn adopt(&mut self, w: Win) -> bool {
        let (pid, tid) = w.owner_ids();
        if !w.exists() || self.group_of(w).is_some() || pid == std::process::id() || win::is_elevated(pid) {
            return false;
        }
        let Some(entry) = w.snapshot() else { return false };
        self.journal.entries.retain(|e| e.win != w);
        self.journal.entries.push(entry);
        if self.journal.save(&journal_path()).is_err() {
            self.journal.entries.pop();
            return false;
        }
        let hooks = self.hooks.entry((pid, tid)).or_insert_with(|| {
            let hook = |a, b| hook(a, b, pid, tid);
            let set = [
                hook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
                hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE),
                hook(EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
            ];
            (set, 0)
        });
        hooks.1 += 1;
        let look = self.look(w);
        self.looks.insert(w, look);
        // SAFETY: lecture d'un style.
        if unsafe { GetWindowLongPtrW(w.hwnd(), GWL_STYLE) as u32 } & WS_THICKFRAME == 0 {
            self.rigid.push(w);
        }
        true
    }

    /// Oublie une fenêtre : crochets, icône et entrée du journal.
    pub(super) fn release(&mut self, w: Win, ids: (u32, u32)) {
        self.looks.remove(&w);
        self.rigid.retain(|&r| r != w);
        self.stubborn.retain(|&r| r != w);
        self.journal.entries.retain(|e| e.win != w);
        // Un échec laisse une entrée en trop, sans danger : elle est vérifiée avant usage.
        let _ = self.journal.save(&journal_path());
        if let Some(h) = self.hooks.get_mut(&ids) {
            h.1 -= 1;
            if h.1 == 0 {
                // SAFETY: crochets posés par `adopt`, retirés une seule fois.
                h.0.iter().for_each(|&k| unsafe {
                    UnhookWinEvent(k);
                });
                self.hooks.remove(&ids);
            }
        }
    }

    pub(super) fn look(&self, w: Win) -> Look {
        let mut icon = w.icon();
        if icon.is_null()
            && let Some(path) = win::process_path(w.owner_ids().0)
        {
            let mut info = SHFILEINFOW::default();
            let size = mem::size_of::<SHFILEINFOW>() as u32;
            // SAFETY: chemin terminé par zéro, `info` de la taille annoncée. L'icône vit autant que nous.
            unsafe {
                SHGetFileInfoW(
                    wide(&path).as_ptr(),
                    FILE_ATTRIBUTE_NORMAL,
                    &mut info,
                    size,
                    SHGFI_ICON | SHGFI_SMALLICON,
                );
            }
            icon = info.hIcon;
        }
        Look { title: w.title(), icon: IconId(icon as isize) }
    }

    pub(super) fn create(&mut self, wins: &[Win]) {
        let taken: Vec<Win> = wins.iter().copied().filter(|&w| self.adopt(w)).collect();
        let Some(tabs) = Tabs::new(&taken) else { return };
        let frame = taken
            .iter()
            .find(|w| !w.minimized() && !w.zoomed() && !w.fullscreen())
            .and_then(|w| w.visible_rect())
            .unwrap_or_else(|| {
                let m = Monitor::at_rect(tabs.active().rect().unwrap_or_default());
                let (dx, dy) = (m.work.w() / 8, m.work.h() / 8);
                Rect::new(m.work.l + dx, m.work.t + dy, m.work.r - dx, m.work.b - dy)
            });
        let m = Monitor::at_rect(frame);
        let id = self.next_id;
        self.next_id += 1;
        self.groups.push(Group {
            id,
            tabs,
            bar: create_window("TabSpaceBarre", WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW),
            canvas: None,
            frame: fit_below_bar(frame, m.work, scale(BAR, m.dpi)),
            maximized: None,
            unzooming: None,
            settling: false,
            minimized: false,
            fullscreen: false,
            interactive: false,
            following: false,
            bar_shown: false,
            tries: 0,
            hover: None,
            drop_hint: false,
        });
        let g = self.groups.len() - 1;
        let active = self.groups[g].tabs.active();
        active.activate();
        self.align(g);
        self.show_bar(g, true);
        self.arm(g, Timer::Verify, SETTLE_MS);
    }

    pub(super) fn join(&mut self, g: usize, w: Win) {
        if self.adopt(w) {
            self.groups[g].tabs.push(w);
            self.select(g, w);
            self.align(g);
            self.arm(g, Timer::Verify, SETTLE_MS);
        }
    }

    /// Retire une fenêtre de son groupe et la laisse vivre. Un groupe d'une seule fenêtre disparaît.
    pub(super) fn leave(&mut self, w: Win) {
        let Some(g) = self.group_of(w) else { return };
        // Le processus peut être mort : on retrouve ses identifiants dans les crochets.
        let ids = self.ids(w);
        let was_active = self.groups[g].tabs.active() == w;
        if self.groups[g].tabs.len() > 1 {
            self.groups[g].tabs.remove(w);
        }
        let rest = self.groups[g].tabs.items().to_vec();
        self.release(w, ids);
        match rest.as_slice() {
            [last] => {
                let last = *last;
                if last != w {
                    let ids = self.ids(last);
                    self.release(last, ids);
                }
                let gone = self.groups.remove(g);
                // SAFETY: barre créée par `create`, détruite une seule fois.
                unsafe { DestroyWindow(gone.bar.hwnd()) };
            }
            _ => {
                // Fermée par notre croix, nous avons le droit de choisir la suite. Sinon Windows a
                // déjà choisi : forcer un autre premier plan séparerait l'image et le clavier.
                let next = self.groups[g].tabs.active();
                if was_active && self.closing.take_if(|c| *c == w).is_some() && !self.groups[g].minimized {
                    self.select(g, next);
                } else {
                    let front = root_owner(win::foreground());
                    self.groups[g].tabs.activate(front);
                }
                self.groups[g].tries = 0;
                self.refresh(g);
                self.arm(g, Timer::Settle, SETTLE_MS);
            }
        }
    }

    pub(super) fn ids(&self, w: Win) -> (u32, u32) {
        let live = w.owner_ids();
        if live.0 != 0 {
            return live;
        }
        let pid = self.journal.entries.iter().find(|e| e.win == w).map_or(0, |e| e.pid);
        self.hooks.keys().copied().find(|k| k.0 == pid).unwrap_or((pid, 0))
    }

    pub(super) fn dissolve(&mut self, g: usize) {
        for w in self.groups[g].tabs.items().to_vec() {
            self.leave(w);
        }
    }

    /// Écarte les fenêtres mortes ou cachées par leur application.
    pub(super) fn sweep(&mut self) {
        let gone: Vec<Win> =
            self.groups.iter().flat_map(|g| g.tabs.items()).copied().filter(|w| !w.visible()).collect();
        gone.into_iter().for_each(|w| self.leave(w));
    }

    pub(super) fn detach(&mut self, w: Win) {
        if let Some(g) = self.group_of(w) {
            let frame = self.groups[g].frame;
            self.leave(w);
            if w.zoomed() {
                w.unminimize();
            }
            w.place(frame.offset(48, 48), ZOrder::Keep);
            w.activate();
        }
    }

    /// Crée un bureau virtuel et y place le groupe entier. Dépend des interfaces non documentées.
    pub(super) fn send_to_new_space(&mut self, g: usize) {
        let wins = self.groups[g].tabs.items().to_vec();
        let Some(p) = Helper::prepare(&wins) else {
            self.spaces_ok = false;
            return;
        };
        self.journal.desktops.push(p.desktop);
        for (w, &from) in wins.iter().zip(&p.origins) {
            if let Some(e) = self.journal.entries.iter_mut().find(|e| e.win == *w && e.desktop == 0) {
                e.desktop = from;
            }
        }
        if self.journal.save(&journal_path()).is_ok() {
            let moves: Vec<(Win, u128)> = wins.iter().map(|&w| (w, p.desktop)).collect();
            self.spaces_ok = Helper::send(&moves);
        }
    }

    pub(super) fn quit(&mut self) {
        self.close_picker();
        for g in self.groups.drain(..) {
            // SAFETY: barre de ce fil, détruite une seule fois.
            unsafe { DestroyWindow(g.bar.hwnd()) };
        }
        recovery::recover(&self.journal);
        self.journal = Journal::default();
        // Un échec laisse un journal périmé ; le prochain lancement le rejouera sans danger.
        let _ = self.journal.save(&journal_path());
        self.tray(NIM_DELETE);
        // SAFETY: termine la boucle de messages.
        unsafe { PostQuitMessage(0) };
    }
}
