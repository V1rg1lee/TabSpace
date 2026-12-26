//! Groupes mémorisés et réglages : lecture, écriture, retour des fenêtres attendues.

use super::*;
use crate::platform::window::Identity;
use std::io::{self, ErrorKind};

fn session_path() -> PathBuf {
    state_dir().join("groupes.txt")
}
fn settings_path() -> PathBuf {
    state_dir().join("reglages.txt")
}

/// Remplace un fichier d'un seul coup : une coupure laisse l'ancien contenu ou le nouveau.
fn replace(path: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(state_dir())?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

pub(super) fn load_settings(diary: &Diary) -> Settings {
    match fs::read_to_string(settings_path()) {
        Ok(t) => Settings::parse(&t),
        Err(e) => {
            if e.kind() != ErrorKind::NotFound {
                diary.note(&format!("réglages illisibles, valeurs par défaut : {e}"));
            }
            Settings::default()
        }
    }
}

fn slot(w: Win) -> Option<Slot> {
    let Identity { pid, born, .. } = Identity::of(w)?;
    Some(Slot { handle: w.0, pid, born, class: w.class(), exe: win::process_path(pid)? })
}

impl App {
    pub(super) fn save_settings(&self) {
        if let Err(e) = replace(&settings_path(), &self.settings.to_text()) {
            self.diary.note(&format!("réglages impossibles à enregistrer : {e}"));
            self.notify("Les réglages n'ont pas pu être enregistrés.");
        }
    }

    fn saved(&self, g: &Group) -> SavedGroup {
        let mut slots: Vec<Slot> = g.tabs.items().iter().filter_map(|&w| self.reg.get(w)).map(Member::slot).collect();
        if let Some(a) = self.waiting.iter().find(|a| a.gid == Some(g.id)) {
            slots.extend(a.missing());
        }
        // Un groupe agrandi reprendra la taille qu'il avait avant.
        SavedGroup { active: g.tabs.active_index(), frame: g.maximized.map_or(g.frame, |m| m.before), slots }
    }

    /// Mémorise les groupes une dernière fois, onglet actif compris.
    pub(super) fn save_session_for_good(&mut self) {
        self.written.clear();
        self.save_session();
    }

    /// Mémorise les groupes, si leur composition ou leur place a changé. Le seul changement d'onglet
    /// actif n'écrit rien : il est trop fréquent.
    pub(super) fn save_session(&mut self) {
        // Pendant la fermeture de session, les applications partent une à une : ne rien oublier.
        if self.ending {
            return;
        }
        let mut all: Vec<SavedGroup> = self.groups.iter().map(|g| self.saved(g)).collect();
        all.extend(self.waiting.iter().filter(|a| a.gid.is_none()).map(|a| a.saved().clone()));
        let same = all.len() == self.written.len()
            && all.iter().zip(&self.written).all(|(a, b)| a.frame == b.frame && a.slots == b.slots);
        if same {
            return;
        }
        let done = if all.is_empty() {
            fs::remove_file(session_path()).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
        } else {
            replace(&session_path(), &session::to_text(&all))
        };
        match done {
            Ok(()) => self.written = all,
            Err(e) => self.diary.note(&format!("groupes impossibles à mémoriser : {e}")),
        }
    }

    /// Au lancement : reforme les groupes dont au moins deux fenêtres sont ouvertes, attend les autres.
    pub(super) fn recall(&mut self) {
        let text = match fs::read_to_string(session_path()) {
            Ok(t) => t,
            Err(e) if e.kind() == ErrorKind::NotFound => return,
            Err(e) => {
                // Mis de côté : la prochaine écriture effacerait les groupes de l'utilisateur.
                let kept = fs::rename(session_path(), session_path().with_extension("illisible")).is_ok();
                return self.diary.note(&format!("groupes mémorisés illisibles (copie gardée : {kept}) : {e}"));
            }
        };
        let saved = session::parse(&text);
        let open: Vec<Slot> = win::applications().into_iter().filter_map(slot).collect();
        self.waiting = session::plan(saved, &open, self.settings.regroup);
        for i in 0..self.waiting.len() {
            self.gather(i);
        }
        self.waiting.retain(|a| !a.missing().is_empty() || a.gid.is_none());
        self.diary.note(&format!("{} groupe(s) repris, {} en attente", self.groups.len(), self.waiting.len()));
        self.save_session();
    }

    /// Reforme un groupe attendu si deux de ses fenêtres sont là.
    fn gather(&mut self, i: usize) {
        let a = &self.waiting[i];
        let wins: Vec<Win> = a.members().into_iter().map(Win).filter(|w| w.is_application()).collect();
        if a.gid.is_none() && wins.len() > 1 {
            let (active, frame) = (a.active().map(Win), a.frame());
            let frame = bring_into(frame, Monitor::at_rect(frame).work);
            self.waiting[i].gid = self.form(&wins, active, Some(frame));
        }
    }

    /// Une fenêtre cachée par son application (zone de notification) reprendra sa place à son retour.
    pub(super) fn expect_back(&mut self, g: usize, w: Win) {
        if self.settings.regroup == Regroup::Never {
            return;
        }
        let gr = &self.groups[g];
        let present: Vec<isize> = gr.tabs.items().iter().filter(|&&o| o != w).map(|o| o.0).collect();
        let held = Awaited::hold(self.saved(gr), &present, Some(gr.id));
        let gid = gr.id;
        self.waiting.retain(|a| a.gid != Some(gid));
        self.waiting.push(held);
    }

    /// Une fenêtre hors groupe passe devant : était-elle attendue ?
    pub(super) fn welcome(&mut self, w: Win) {
        if self.waiting.is_empty() || !w.is_application() {
            return;
        }
        let Some(s) = slot(w).filter(|s| !self.settings.excludes(&s.exe)) else { return };
        let rule = self.settings.regroup;
        let found = self.waiting.iter_mut().enumerate().find_map(|(i, a)| a.offer(&s, rule).map(|at| (i, at)));
        let Some((i, at)) = found else { return };
        self.diary.note(&format!("retour d'une fenêtre attendue : fenêtre {} {}", w.0, stem(&s.exe)));
        if let Some(g) = self.waiting[i].gid.and_then(|id| self.index(id)) {
            self.join(g, w);
            self.groups[g].tabs.reorder(w, at);
            self.render(g);
        } else {
            self.gather(i);
        }
        self.waiting.retain(|a| !a.missing().is_empty() || a.gid.is_none());
        self.save_session();
    }
}
