//! Registre des fenêtres groupées : identité, crochets d'événements, apparence, particularités.

use super::*;
use crate::platform::icon::Icon;
use crate::platform::window::Identity;

/// Délai minimal entre deux lectures d'icône : certains titres changent plusieurs fois par seconde.
const ICON_EVERY: Duration = Duration::from_secs(1);

/// Une fenêtre qui se ferme est d'abord annoncée cachée, puis détruite : on attend pour trancher.
const HIDDEN_FOR_REAL: Duration = Duration::from_millis(100);

/// Au-delà, une demande de réduction ou de rappel restée sans effet est considérée comme perdue.
const LOST: Duration = Duration::from_secs(1);

/// Présence d'une fenêtre groupée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Presence {
    Here,
    /// Cachée depuis trop peu de temps pour savoir si elle se ferme.
    Fading,
    Hidden,
    /// Détruite, ou numéro repris par une autre fenêtre.
    Gone,
}

/// Origine d'une demande de fermeture, pour le journal de diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    Cross,
    MiddleClick,
    Menu,
}

#[derive(Debug)]
pub(super) struct Member {
    pub id: Identity,
    pub exe: String,
    pub class: String,
    pub title: String,
    pub icon: Option<Icon>,
    icon_read: Instant,
    /// Format fixe : seule sa position est suivie.
    pub rigid: bool,
    /// Application (Electron surtout) qui refuse de laisser la place de la barre une fois agrandie :
    /// elle remplit l'écran comme une fenêtre normale.
    pub stubborn: bool,
    asked: Option<(Asked, Instant)>,
    /// Première fois où la fenêtre a été vue cachée.
    hidden: Option<Instant>,
    /// Demandes en route : leur effet ne doit pas passer pour un geste de l'utilisateur.
    minimizing: Option<Instant>,
    restoring: Option<Instant>,
    /// Retour à la taille normale demandé : exécuté après une réduction, il ferait réapparaître la fenêtre.
    unzooming: Option<Instant>,
}

fn pending(t: Option<Instant>) -> bool {
    t.is_some_and(|t| t.elapsed() < LOST)
}

impl Member {
    /// Ce que la barre montre de cette fenêtre : son titre et la date de lecture de son icône.
    pub fn look(&self) -> (String, Instant) {
        (self.title.clone(), self.icon_read)
    }
    pub fn read(id: Identity) -> Self {
        let w = id.win;
        Self {
            id,
            exe: win::process_path(id.pid).unwrap_or_default(),
            class: w.class(),
            title: w.title(),
            icon: Icon::of(w),
            icon_read: Instant::now(),
            rigid: !w.resizable(),
            stubborn: false,
            asked: None,
            hidden: None,
            minimizing: None,
            restoring: None,
            unzooming: None,
        }
    }
    /// Relit le titre, et l'icône si elle date. Renvoie vrai si la barre doit être redessinée.
    fn reread(&mut self) -> bool {
        let title = self.id.win.title();
        if title == self.title {
            return false;
        }
        self.title = title;
        if self.icon_read.elapsed() > ICON_EVERY {
            self.icon = Icon::of(self.id.win);
            self.icon_read = Instant::now();
        }
        true
    }
    pub fn slot(&self) -> Slot {
        let Identity { win, pid, born, .. } = self.id;
        Slot { handle: win.0, pid, born, class: self.class.clone(), exe: self.exe.clone() }
    }
    /// « fenêtre 0x… programme.exe » : assez pour enquêter, sans titre ni dossier.
    pub fn label(&self) -> String {
        format!("fenêtre {} {}", self.id.win.0, stem(&self.exe))
    }
    /// Demande de fermeture faite par TabSpace, s'il y en a eu une.
    pub fn request(&self) -> String {
        self.asked.map_or_else(
            || "aucune fermeture demandée par TabSpace".into(),
            |(who, t)| format!("fermeture demandée par TabSpace ({who:?}) il y a {} ms", t.elapsed().as_millis()),
        )
    }
}

#[derive(Debug)]
struct Hooks {
    handles: [HWINEVENTHOOK; 3],
    members: usize,
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for h in self.handles {
            // SAFETY: crochet posé par `Registry::enter` sur ce fil, retiré une seule fois.
            unsafe { UnhookWinEvent(h) };
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Registry {
    members: HashMap<Win, Member>,
    /// Un jeu de crochets par fil d'exécution surveillé, partagé entre ses fenêtres.
    hooks: HashMap<(u32, u32), Hooks>,
}

impl Registry {
    pub fn enter(&mut self, m: Member) {
        let (pid, tid) = (m.id.pid, m.id.tid);
        let hooks = self.hooks.entry((pid, tid)).or_insert_with(|| Hooks {
            handles: [
                hook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, pid, tid),
                hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_NAMECHANGE, pid, tid),
                hook(EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED, pid, tid),
            ],
            members: 0,
        });
        hooks.members += 1;
        self.members.insert(m.id.win, m);
    }
    /// Oublie une fenêtre. Ses identifiants viennent du registre : la fenêtre peut être déjà morte.
    pub fn remove(&mut self, w: Win) -> Option<Member> {
        let m = self.members.remove(&w)?;
        let key = (m.id.pid, m.id.tid);
        if let Some(h) = self.hooks.get_mut(&key) {
            h.members -= 1;
            if h.members == 0 {
                self.hooks.remove(&key);
            }
        }
        Some(m)
    }
    pub fn get(&self, w: Win) -> Option<&Member> {
        self.members.get(&w)
    }
    pub fn hook_sets(&self) -> usize {
        self.hooks.len()
    }
    pub fn rigid(&self, w: Win) -> bool {
        self.members.get(&w).is_some_and(|m| m.rigid)
    }
    pub fn stubborn(&self, w: Win) -> bool {
        self.members.get(&w).is_some_and(|m| m.stubborn)
    }
    pub fn set_rigid(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.rigid = true;
        }
    }
    pub fn set_stubborn(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.stubborn = true;
        }
    }
    pub fn reread(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(Member::reread)
    }
    /// Demande à l'application de fermer sa fenêtre ; elle peut refuser ou poser une question.
    ///
    /// Seul endroit du programme qui ferme une fenêtre étrangère.
    pub fn close(&mut self, w: Win, who: Asked) -> bool {
        let Some(m) = self.members.get_mut(&w).filter(|m| m.id.holds()) else { return false };
        m.asked = Some((who, Instant::now()));
        w.request_close();
        true
    }
    /// Réduit une fenêtre, sauf si c'est déjà fait ou demandé. Vrai si une demande est partie.
    pub fn minimize(&mut self, w: Win) -> bool {
        let Some(m) = self.members.get_mut(&w) else { return false };
        if pending(m.minimizing) || (w.minimized() && !pending(m.restoring)) {
            return false;
        }
        m.minimizing = Some(Instant::now());
        w.minimize();
        true
    }
    /// Rappelle une fenêtre réduite, ou sur le point de l'être.
    pub fn unminimize(&mut self, w: Win) {
        let Some(m) = self.members.get_mut(&w) else { return };
        if !pending(m.restoring) && (w.minimized() || pending(m.minimizing)) {
            m.restoring = Some(Instant::now());
            w.unminimize();
        }
    }
    /// Ramène une fenêtre agrandie à sa taille normale.
    pub fn unzoom(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.unzooming = Some(Instant::now());
        }
        w.unminimize();
    }
    /// La fenêtre est affichée à sa taille normale : la demande a été exécutée.
    pub fn unzoomed(&mut self, w: Win) {
        if let Some(m) = self.members.get_mut(&w) {
            m.unzooming = None;
        }
    }
    /// Vrai si la réduction annoncée répond à notre demande.
    pub fn expected_minimize(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(|m| pending(m.minimizing.take()))
    }
    /// Vrai si le rappel annoncé répond à notre demande.
    pub fn expected_restore(&mut self, w: Win) -> bool {
        self.members.get_mut(&w).is_some_and(|m| pending(m.restoring.take()) | pending(m.unzooming.take()))
    }
    /// Vrai si une fenêtre est réduite ou va l'être.
    pub fn going_down(&self, w: Win) -> bool {
        w.minimized() || self.members.get(&w).is_some_and(|m| pending(m.minimizing))
    }
    pub fn presence(&mut self, w: Win) -> Presence {
        let Some(m) = self.members.get_mut(&w).filter(|m| m.id.holds()) else { return Presence::Gone };
        if w.visible() {
            m.hidden = None;
            Presence::Here
        } else if m.hidden.get_or_insert_with(Instant::now).elapsed() < HIDDEN_FOR_REAL {
            Presence::Fading
        } else {
            Presence::Hidden
        }
    }
}
