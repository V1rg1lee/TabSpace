//! Groupes mémorisés : de quoi les reformer au prochain lancement.
//!
//! Aucun titre de fenêtre n'est conservé, seulement l'exécutable et la classe de chaque fenêtre.

use crate::model::geom::Rect;
use crate::model::settings::Regroup;

/// Fenêtre mémorisée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub handle: isize,
    pub pid: u32,
    /// Date de création du processus : distingue une fenêtre d'une autre qui aurait repris son numéro.
    pub born: u64,
    pub class: String,
    pub exe: String,
}

impl Slot {
    fn same_window(&self, o: &Self) -> bool {
        (self.handle, self.pid, self.born) == (o.handle, o.pid, o.born)
    }
    fn same_app(&self, o: &Self) -> bool {
        self.class == o.class && self.exe.eq_ignore_ascii_case(&o.exe)
    }
}

/// Groupe mémorisé, onglets dans l'ordre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGroup {
    pub active: usize,
    pub frame: Rect,
    pub slots: Vec<Slot>,
}

const HEADER: &str = "tabspace-groupes 1";

pub fn to_text(groups: &[SavedGroup]) -> String {
    let mut s = format!("{HEADER}\n");
    for g in groups {
        let f = g.frame;
        s += &format!("g\t{}\t{}\t{}\t{}\t{}\n", g.active, f.l, f.t, f.r, f.b);
        for o in &g.slots {
            // Un nom de classe peut contenir n'importe quoi : il ne doit pas casser le format.
            let class = o.class.replace(['\t', '\n', '\r'], " ");
            s += &format!("f\t{}\t{}\t{}\t{class}\t{}\n", o.handle, o.pid, o.born, o.exe);
        }
    }
    s
}

/// Relit les groupes ; une ligne abîmée ne fait perdre qu'elle-même.
pub fn parse(text: &str) -> Vec<SavedGroup> {
    let mut out: Vec<SavedGroup> = Vec::new();
    for line in text.lines() {
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            ["g", active, l, t, r, b] => {
                let n: Vec<i32> = [l, t, r, b].iter().filter_map(|v| v.parse().ok()).collect();
                let frame = if let [l, t, r, b] = n[..] { Rect::new(l, t, r, b) } else { Rect::default() };
                out.push(SavedGroup { active: active.parse().unwrap_or(0), frame, slots: Vec::new() });
            }
            ["f", handle, pid, born, class, exe] => {
                if let (Some(g), Ok(handle), Ok(pid), Ok(born)) =
                    (out.last_mut(), handle.parse(), pid.parse(), born.parse())
                {
                    let (class, exe) = ((*class).to_owned(), (*exe).to_owned());
                    g.slots.push(Slot { handle, pid, born, class, exe });
                }
            }
            _ => {}
        }
    }
    out.retain(|g| !g.slots.is_empty());
    out
}

/// Groupe dont toutes les fenêtres ne sont pas (encore) là.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Awaited {
    saved: SavedGroup,
    found: Vec<Option<isize>>,
    /// Groupe déjà reformé avec les premières fenêtres revenues.
    pub gid: Option<u32>,
}

impl Awaited {
    pub fn new(saved: SavedGroup, gid: Option<u32>) -> Self {
        Self { found: vec![None; saved.slots.len()], saved, gid }
    }
    /// Attend les fenêtres d'un groupe qui ne figurent pas dans `present`.
    pub fn hold(saved: SavedGroup, present: &[isize], gid: Option<u32>) -> Self {
        let found = saved.slots.iter().map(|s| Some(s.handle).filter(|h| present.contains(h))).collect();
        Self { saved, found, gid }
    }
    /// Retire une fenêtre du groupe mémorisé : l'utilisateur l'en a sortie ou l'a fermée.
    pub fn remove(&mut self, handle: isize) {
        if let Some(i) = self.found.iter().position(|f| *f == Some(handle)) {
            self.found.remove(i);
            self.saved.slots.remove(i);
        }
    }
    /// Propose une fenêtre ; renvoie sa place si elle était attendue.
    pub fn offer(&mut self, w: &Slot, rule: Regroup) -> Option<usize> {
        let free = |i: &usize| self.found[*i].is_none();
        let slots = &self.saved.slots;
        let exact = (0..slots.len()).filter(free).find(|&i| slots[i].same_window(w));
        let i = match rule {
            Regroup::Never => None,
            Regroup::SameWindows => exact,
            Regroup::Applications => exact.or_else(|| (0..slots.len()).filter(free).find(|&i| slots[i].same_app(w))),
        }?;
        self.found[i] = Some(w.handle);
        Some(self.found[..i].iter().flatten().count())
    }
    pub fn members(&self) -> Vec<isize> {
        self.found.iter().flatten().copied().collect()
    }
    /// Onglet actif mémorisé, s'il est revenu.
    pub fn active(&self) -> Option<isize> {
        self.found.get(self.saved.active).copied().flatten()
    }
    pub fn frame(&self) -> Rect {
        self.saved.frame
    }
    pub fn missing(&self) -> Vec<Slot> {
        self.saved.slots.iter().zip(&self.found).filter(|(_, f)| f.is_none()).map(|(s, _)| s.clone()).collect()
    }
    pub fn saved(&self) -> &SavedGroup {
        &self.saved
    }
}

/// Rapproche les groupes mémorisés des fenêtres ouvertes : d'abord les fenêtres identiques, dans
/// tous les groupes, puis seulement les fenêtres de même application.
pub fn plan(groups: Vec<SavedGroup>, open: &[Slot], rule: Regroup) -> Vec<Awaited> {
    if rule == Regroup::Never {
        return Vec::new();
    }
    let mut out: Vec<Awaited> = groups.into_iter().map(|g| Awaited::new(g, None)).collect();
    let mut left: Vec<&Slot> = open.iter().collect();
    for pass in [Regroup::SameWindows, rule] {
        left.retain(|w| !out.iter_mut().any(|a| a.offer(w, pass).is_some()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(handle: isize, exe: &str) -> Slot {
        Slot { handle, pid: handle as u32 * 10, born: 7, class: "Fenêtre principale".into(), exe: exe.into() }
    }
    fn group(slots: Vec<Slot>) -> SavedGroup {
        SavedGroup { active: 1, frame: Rect::new(-10, 20, 300, 400), slots }
    }

    #[test]
    fn text_round_trip_and_damage() {
        let g = vec![group(vec![slot(1, r"C:\Mes jeux\a.exe"), slot(2, "b.exe")]), group(vec![slot(3, "c.exe")])];
        let text = to_text(&g);
        assert_eq!(parse(&text), g);
        for cut in (0..text.len()).filter(|&i| text.is_char_boundary(i)) {
            assert!(parse(&text[..cut]).len() <= 2);
        }
        assert!(parse("n'importe quoi\nf\t1\t2\t3\tx\ty").is_empty());
    }

    #[test]
    fn a_tab_in_a_class_name_does_not_break_the_file() {
        let mut s = slot(1, "a.exe");
        s.class = "a\tb".into();
        assert_eq!(parse(&to_text(&[group(vec![s])]))[0].slots[0].class, "a b");
    }

    #[test]
    fn identical_windows_win_over_windows_of_the_same_application() {
        // Deux groupes contiennent la même application : chacun doit retrouver sa propre fenêtre.
        let saved =
            vec![group(vec![slot(1, "x.exe"), slot(2, "y.exe")]), group(vec![slot(3, "x.exe"), slot(4, "z.exe")])];
        let open = [slot(3, "x.exe"), slot(4, "z.exe"), slot(2, "y.exe"), slot(1, "x.exe")];
        let p = plan(saved, &open, Regroup::Applications);
        assert_eq!((p[0].members(), p[1].members()), (vec![1, 2], vec![3, 4]));
    }

    #[test]
    fn a_reused_handle_is_not_the_same_window() {
        let mut stranger = slot(1, "autre.exe");
        stranger.born = 99;
        let p = plan(
            vec![group(vec![slot(1, "x.exe"), slot(2, "y.exe")])],
            &[stranger, slot(2, "y.exe")],
            Regroup::Applications,
        );
        assert_eq!(p[0].members(), [2]);
        assert_eq!(p[0].missing().len(), 1);
    }

    #[test]
    fn after_a_reboot_only_the_application_rule_finds_windows() {
        let new = |h, exe: &str| Slot { pid: 9999, born: 50, ..slot(h, exe) };
        let saved = || vec![group(vec![slot(1, "x.exe"), slot(2, "y.exe")])];
        let open = [new(70, "Y.EXE"), new(80, "x.exe")];
        assert_eq!(plan(saved(), &open, Regroup::Applications)[0].members(), [80, 70]);
        assert!(plan(saved(), &open, Regroup::SameWindows)[0].members().is_empty());
        assert!(plan(saved(), &open, Regroup::Never).is_empty());
    }

    #[test]
    fn a_late_window_goes_back_to_its_place() {
        let mut a = Awaited::hold(group(vec![slot(1, "a"), slot(2, "b"), slot(3, "c")]), &[1, 3], Some(5));
        assert_eq!(a.missing(), [slot(2, "b")]);
        assert_eq!(a.offer(&slot(9, "d"), Regroup::Applications), None);
        assert_eq!(a.offer(&slot(2, "b"), Regroup::SameWindows), Some(1));
        assert!(a.missing().is_empty() && a.active() == Some(2));
        a.remove(1);
        assert_eq!(a.members(), [2, 3]);
    }
}
