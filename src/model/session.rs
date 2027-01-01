//! Remembered groups: what is needed to restore them at the next start.
//!
//! No window title is kept, only the executable and the class of each window.

use crate::model::geom::Rect;
use crate::model::look::{Look, Marks};
use crate::model::settings::Regroup;
use crate::model::split::Split;
use crate::model::stack::{self, Stack};

/// Remembered window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub handle: isize,
    pub pid: u32,
    /// Creation date of the process: tells a window from another one that reused its number.
    pub born: u64,
    pub class: String,
    pub exe: String,
    /// What the user gave to its tab.
    pub marks: Marks,
}

impl Slot {
    fn same_window(&self, o: &Self) -> bool {
        (self.handle, self.pid, self.born) == (o.handle, o.pid, o.born)
    }
    fn same_app(&self, o: &Self) -> bool {
        self.class == o.class && self.exe.eq_ignore_ascii_case(&o.exe)
    }
}

/// Virtual desktop of a remembered group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub id: u128,
    /// Given by the user, empty if none. Finds the desktop again if Windows changed its identifier.
    pub name: String,
}

impl Space {
    /// This desktop among those that exist (identifier and name): the same one, else the only one with its name.
    pub fn find(&self, all: &[(u128, &str)]) -> Option<u128> {
        if all.iter().any(|d| d.0 == self.id) {
            return Some(self.id);
        }
        let mut named = all.iter().filter(|d| !self.name.is_empty() && d.1 == self.name);
        let found = named.next()?.0;
        named.next().is_none().then_some(found)
    }
}

/// Remembered group, tabs in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGroup {
    /// Its own number, which a shortcut remembers. 0 in the files of the versions before 0.5.2.
    pub key: u64,
    /// Name given by the user, empty if none.
    pub name: String,
    pub look: Look,
    /// Virtual desktop where it was, if known.
    pub space: Option<Space>,
    pub active: usize,
    pub frame: Rect,
    pub maximized: bool,
    /// Tabs shown at once, by their place in `slots`. `None`: only the active one, as in the versions before 0.5.4.
    pub split: Option<Split<usize>>,
    /// Which tabs they hold is in the marks of each. None in the files of the versions before 0.6.2.
    pub stacks: Vec<Stack>,
    pub slots: Vec<Slot>,
}

const HEADER: &str = "tabspace-groups 1";

pub fn to_text(groups: &[SavedGroup]) -> String {
    let mut s = format!("{HEADER}\n");
    for g in groups {
        let f = g.frame;
        s += &format!("g\t{}\t{}\t{}\t{}\t{}\n", g.active, f.l, f.t, f.r, f.b);
        // Lines of their own: older versions ignore them.
        if g.maximized {
            s += "z\t1\n";
        }
        if g.key != 0 {
            s += &format!("k\t{:x}\n", g.key);
        }
        if !g.name.is_empty() {
            s += &format!("n\t{}\n", clean_name(&g.name));
        }
        if let Some(at) = &g.space {
            s += &format!("s\t{:x}\t{}\n", at.id, clean_name(&at.name));
        }
        if let Some(v) = &g.split {
            s += &format!("v\t{}\n", v.to_text());
        }
        for t in &g.stacks {
            s += &format!("t\t{t}\n");
        }
        // The same goes for these: `l` about the group, `m` about the window written just before.
        for (key, value) in g.look.lines() {
            s += &format!("l\t{key}\t{value}\n");
        }
        for o in &g.slots {
            // A class name can contain anything: it must not break the format.
            let class = o.class.replace(['\t', '\n', '\r'], " ");
            s += &format!("f\t{}\t{}\t{}\t{class}\t{}\n", o.handle, o.pid, o.born, o.exe);
            for (key, value) in o.marks.lines() {
                s += &format!("m\t{key}\t{value}\n");
            }
        }
    }
    s
}

/// Characters that nobody sees and that change how the others are read: marks of direction, spaces without width. A name
/// that comes from a file could pass for another one.
const fn hidden(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

/// Name fit for the bar and for the file: one line, 40 characters at most.
pub fn clean_name(name: &str) -> String {
    let visible = name.chars().filter(|c| !hidden(*c));
    let flat: String = visible.map(|c| if c.is_control() { ' ' } else { c }).collect();
    flat.trim().chars().take(40).collect::<String>().trim_end().to_owned()
}

/// Reads the groups back; a damaged line loses only itself.
pub fn parse(text: &str) -> Vec<SavedGroup> {
    let mut out: Vec<SavedGroup> = Vec::new();
    for line in text.lines() {
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            ["g", active, l, t, r, b] => {
                let n: Vec<i32> = [l, t, r, b].iter().filter_map(|v| v.parse().ok()).collect();
                let frame = if let [l, t, r, b] = n[..] { Rect::new(l, t, r, b) } else { Rect::default() };
                out.push(SavedGroup {
                    key: 0,
                    name: String::new(),
                    look: Look::default(),
                    space: None,
                    active: active.parse().unwrap_or(0),
                    frame,
                    maximized: false,
                    split: None,
                    stacks: Vec::new(),
                    slots: Vec::new(),
                });
            }
            ["z", "1"] => {
                if let Some(g) = out.last_mut() {
                    g.maximized = true;
                }
            }
            ["k", key] => {
                if let (Some(g), Ok(key)) = (out.last_mut(), u64::from_str_radix(key, 16)) {
                    g.key = key;
                }
            }
            ["n", name] => {
                if let Some(g) = out.last_mut() {
                    g.name = clean_name(name);
                }
            }
            ["s", id, name] => {
                if let (Some(g), Ok(id)) = (out.last_mut(), u128::from_str_radix(id, 16)) {
                    g.space = Some(Space { id, name: clean_name(name) });
                }
            }
            ["v", layout] => {
                if let Some(g) = out.last_mut() {
                    g.split = Split::read(layout);
                }
            }
            ["t", stack] => {
                if let (Some(g), Some(s)) = (out.last_mut(), Stack::read(stack))
                    && g.stacks.len() < stack::MOST
                    && g.stacks.iter().all(|o| o.id != s.id)
                {
                    g.stacks.push(s);
                }
            }
            ["l", key, value] => {
                if let Some(g) = out.last_mut() {
                    g.look.read(key, value);
                }
            }
            ["m", key, value] => {
                if let Some(s) = out.last_mut().and_then(|g| g.slots.last_mut()) {
                    s.marks.read(key, value);
                }
            }
            ["f", handle, pid, born, class, exe] => {
                if let (Some(g), Ok(handle), Ok(pid), Ok(born)) =
                    (out.last_mut(), handle.parse(), pid.parse(), born.parse())
                {
                    let (class, exe) = ((*class).to_owned(), (*exe).to_owned());
                    g.slots.push(Slot { handle, pid, born, class, exe, marks: Marks::default() });
                }
            }
            _ => {}
        }
    }
    out.retain(|g| !g.slots.is_empty());
    for g in &mut out {
        g.split = g.split.take().and_then(|s| s.within(g.slots.len()));
    }
    out
}

/// Group whose windows are not all there (yet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Awaited {
    saved: SavedGroup,
    found: Vec<Option<isize>>,
    /// Group already restored with the first windows that came back.
    pub gid: Option<u32>,
}

impl Awaited {
    pub fn new(saved: SavedGroup, gid: Option<u32>) -> Self {
        Self { found: vec![None; saved.slots.len()], saved, gid }
    }
    /// Waits for the windows of a group that are not in `present`.
    pub fn hold(saved: SavedGroup, present: &[isize], gid: Option<u32>) -> Self {
        let found = saved.slots.iter().map(|s| Some(s.handle).filter(|h| present.contains(h))).collect();
        Self { saved, found, gid }
    }
    /// Removes a window from the remembered group: the user took it out or closed it.
    pub fn remove(&mut self, handle: isize) {
        if let Some(i) = self.found.iter().position(|f| *f == Some(handle)) {
            self.found.remove(i);
            self.saved.slots.remove(i);
            self.saved.split = self.saved.split.take().and_then(|s| s.without(i));
        }
    }
    /// Tabs that were visible together, among the windows that are back.
    pub fn split(&self) -> Option<Split<isize>> {
        self.saved.split.as_ref()?.map(|i| self.found.get(i).copied().flatten())
    }
    /// The user arranged the group another way: the remembered layout does not come back.
    pub fn forget_split(&mut self) {
        self.saved.split = None;
    }
    /// Offers a window; gives its place if it was awaited.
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
    /// Remembered active tab, if it is back.
    pub fn active(&self) -> Option<isize> {
        self.found.get(self.saved.active).copied().flatten()
    }
    pub fn frame(&self) -> Rect {
        self.saved.frame
    }
    pub fn missing(&self) -> Vec<Slot> {
        self.saved.slots.iter().zip(&self.found).filter(|(_, f)| f.is_none()).map(|(s, _)| s.clone()).collect()
    }
    /// Windows that are back, with what was remembered of each.
    pub fn found(&self) -> impl Iterator<Item = (isize, &Slot)> {
        self.found.iter().zip(&self.saved.slots).filter_map(|(f, s)| Some(((*f)?, s)))
    }
    pub fn saved(&self) -> &SavedGroup {
        &self.saved
    }
}

/// True if window `now` is the one remembered as `slot`: the very same one, or the only one of its application, both in what
/// is remembered and among the open windows. Otherwise a name given to one document would go to another.
pub fn beyond_doubt(slot: &Slot, now: &Slot, remembered: &[Slot], open: &[Slot]) -> bool {
    let alone = |all: &[Slot]| all.iter().filter(|s| s.same_app(now)).count() == 1;
    slot.same_window(now) || slot.same_app(now) && alone(remembered) && alone(open)
}

/// Matches the remembered groups with the open windows: first identical windows, in all groups, and only then
/// windows of the same application. `elsewhere`: windows of the other virtual desktops, taken only if they are the very
/// same ones, since Windows also keeps there windows that no user ever sees.
pub fn plan(groups: Vec<SavedGroup>, open: &[Slot], elsewhere: &[Slot], rule: Regroup) -> Vec<Awaited> {
    if rule == Regroup::Never {
        return Vec::new();
    }
    let mut out: Vec<Awaited> = groups.into_iter().map(|g| Awaited::new(g, None)).collect();
    for w in elsewhere {
        out.iter_mut().find_map(|a| a.offer(w, Regroup::SameWindows));
    }
    let mut left: Vec<&Slot> = open.iter().collect();
    for pass in [Regroup::SameWindows, rule] {
        left.retain(|w| !out.iter_mut().any(|a| a.offer(w, pass).is_some()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::bar::Side;
    use crate::model::look::Tint;

    fn slot(handle: isize, exe: &str) -> Slot {
        Slot {
            handle,
            pid: handle as u32 * 10,
            born: 7,
            class: "Main window".into(),
            exe: exe.into(),
            marks: Marks::default(),
        }
    }
    fn group(slots: Vec<Slot>) -> SavedGroup {
        SavedGroup {
            key: 0,
            name: String::new(),
            look: Look::default(),
            space: None,
            active: 1,
            frame: Rect::new(-10, 20, 300, 400),
            maximized: false,
            split: None,
            stacks: Vec::new(),
            slots,
        }
    }

    #[test]
    fn a_name_holds_nothing_that_cannot_be_seen() {
        assert_eq!(clean_name("Gift\u{202e}txt\u{200b}.exe\u{7}"), "Gifttxt.exe");
        assert_eq!(clean_name("\u{feff}\u{2066}"), "");
        assert_eq!(
            clean_name(" \u{c9}t\u{e9} \u{1f468}\u{200d}\u{1f4bb} "),
            "\u{c9}t\u{e9} \u{1f468}\u{200d}\u{1f4bb}"
        );
    }

    #[test]
    fn a_space_is_found_by_its_identifier_then_by_a_name_that_is_not_shared() {
        let s = Space { id: 7, name: "Work".into() };
        assert_eq!(s.find(&[(1, "Work"), (7, "Renamed")]), Some(7));
        assert_eq!(s.find(&[(1, "Work"), (2, "")]), Some(1), "same name, new identifier");
        assert_eq!(s.find(&[(1, "Work"), (2, "Work")]), None, "two desktops with this name");
        assert_eq!(Space { id: 7, name: String::new() }.find(&[(1, ""), (2, "Work")]), None);
    }

    #[test]
    fn the_space_is_remembered_and_older_files_have_none() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe")]);
        let old = to_text(std::slice::from_ref(&g));
        assert!(!old.contains("\ns\t"));
        assert_eq!(parse(&old)[0].space, None);
        g.space = Some(Space { id: u128::MAX - 3, name: "Work".into() });
        assert_eq!(parse(&to_text(std::slice::from_ref(&g))), [g]);
    }

    #[test]
    fn a_window_of_another_desktop_comes_back_only_if_it_is_the_same_one() {
        let saved = vec![group(vec![slot(1, "a.exe"), slot(2, "b.exe")])];
        let got = plan(saved.clone(), &[], &[slot(1, "a.exe"), slot(9, "b.exe")], Regroup::Applications);
        assert_eq!(got[0].members(), [1], "9 is the same application, but not the same window");
        assert_eq!(plan(saved, &[slot(9, "b.exe")], &[], Regroup::Applications)[0].members(), [9]);
    }

    #[test]
    fn text_round_trip_and_damage() {
        let g = vec![group(vec![slot(1, r"C:\My games\a.exe"), slot(2, "b.exe")]), group(vec![slot(3, "c.exe")])];
        let text = to_text(&g);
        assert_eq!(parse(&text), g);
        for cut in (0..text.len()).filter(|&i| text.is_char_boundary(i)) {
            assert!(parse(&text[..cut]).len() <= 2);
        }
        assert!(parse("anything\nf\t1\t2\t3\tx\ty").is_empty());
    }

    #[test]
    fn a_name_is_kept_and_a_file_without_names_still_reads() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe")]);
        let old = to_text(std::slice::from_ref(&g));
        assert!(!old.contains("\nn\t"), "a group without a name is written as before");
        assert_eq!(parse(&old)[0].name, "");
        g.name = "Work \u{e9}t\u{e9}".into();
        assert_eq!(parse(&to_text(&[g.clone()])), [g]);
        assert_eq!(clean_name("  a\tb\nc  "), "a b c");
        assert_eq!(clean_name(&"x".repeat(99)).len(), 40);
    }

    #[test]
    fn a_group_keeps_its_number_and_an_older_file_has_none() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe")]);
        assert!(!to_text(std::slice::from_ref(&g)).contains("\nk\t"));
        g.key = u64::MAX - 7;
        let text = to_text(std::slice::from_ref(&g));
        assert_eq!(parse(&text), [g]);
        // 0.5.1 knows only one line with two parts, `n`.
        assert!(text.lines().any(|l| l.starts_with("k\t") && l.split('\t').count() == 2));
        assert_eq!(parse(&text.replace("k\t", "k\tz"))[0].key, 0, "damaged");
    }

    #[test]
    fn what_the_user_gave_is_kept_and_an_older_file_has_none() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe")]);
        let old = to_text(std::slice::from_ref(&g));
        assert!(!old.contains("\nl\t") && !old.contains("\nm\t"), "written as 0.5.0 did");
        assert_eq!(parse(&old), [g.clone()]);
        g.slots[1].marks =
            Marks { name: "Budget".into(), pinned: true, tint: Some(Tint::Green), size: None, stack: None };
        g.look = Look { side: Some(Side::Left), on_top: true, ..Look::default() };
        let text = to_text(std::slice::from_ref(&g));
        assert_eq!(parse(&text), [g.clone()]);
        // 0.5.0 knows a line by its letter and by its number of parts: `l` and `m` mean nothing to it.
        assert!(text.lines().filter(|l| l.starts_with(['l', 'm'])).all(|l| l.split('\t').count() == 3));
        let odd = text.replace("side\tleft", "side\tmiddle").replace("green", "octarine") + "m\tlater\tx\n";
        let back = &parse(&odd)[0];
        assert_eq!((back.look.side, back.slots[1].marks.tint, back.slots.len()), (None, None, 2));
    }

    #[test]
    fn stacks_are_kept_and_an_older_file_has_none() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe"), slot(3, "c.exe")]);
        let old = to_text(std::slice::from_ref(&g));
        assert!(!old.contains("\nt\t"), "written as before without them");
        assert_eq!(parse(&old)[0].stacks, []);
        g.stacks = vec![
            Stack { id: 4, name: "Budget".into(), tint: Some(Tint::Green), folded: true },
            Stack { id: 2, ..Stack::default() },
        ];
        g.slots[1].marks.stack = Some(4);
        g.slots[2].marks.stack = Some(2);
        let text = to_text(std::slice::from_ref(&g));
        assert_eq!(parse(&text), [g]);
        assert_eq!(parse(&text.replace("t\t2 open", "t\t4 open"))[0].stacks.len(), 1, "two with one number");
        // Older versions know a line by its letter: `t` and the mark `stack` mean nothing to them.
        assert!(text.lines().filter(|l| l.starts_with("t\t")).all(|l| l.split('\t').count() == 2));
    }

    #[test]
    fn a_name_goes_back_only_to_a_window_that_is_known() {
        let new = |h, exe: &str| Slot { pid: 9999, born: 50, ..slot(h, exe) };
        let all = [slot(1, "a.exe"), slot(2, "b.exe"), slot(3, "b.exe")];
        assert!(beyond_doubt(&all[1], &slot(2, "b.exe"), &all, &[slot(2, "b.exe"), slot(4, "b.exe")]), "itself");
        let open = [new(7, "a.exe"), new(8, "b.exe")];
        assert!(beyond_doubt(&all[0], &open[0], &all, &open), "the only one of its application");
        assert!(!beyond_doubt(&all[1], &open[1], &all, &open), "two were remembered");
        assert!(!beyond_doubt(&all[0], &open[0], &all, &[new(7, "a.exe"), new(9, "a.exe")]), "two are open");
    }

    #[test]
    fn a_tab_in_a_class_name_does_not_break_the_file() {
        let mut s = slot(1, "a.exe");
        s.class = "a\tb".into();
        assert_eq!(parse(&to_text(&[group(vec![s])]))[0].slots[0].class, "a b");
    }

    #[test]
    fn identical_windows_win_over_windows_of_the_same_application() {
        // Two groups contain the same application: each must find its own window.
        let saved =
            vec![group(vec![slot(1, "x.exe"), slot(2, "y.exe")]), group(vec![slot(3, "x.exe"), slot(4, "z.exe")])];
        let open = [slot(3, "x.exe"), slot(4, "z.exe"), slot(2, "y.exe"), slot(1, "x.exe")];
        let p = plan(saved, &open, &[], Regroup::Applications);
        assert_eq!((p[0].members(), p[1].members()), (vec![1, 2], vec![3, 4]));
    }

    #[test]
    fn a_reused_handle_is_not_the_same_window() {
        let mut stranger = slot(1, "other.exe");
        stranger.born = 99;
        let p = plan(
            vec![group(vec![slot(1, "x.exe"), slot(2, "y.exe")])],
            &[stranger, slot(2, "y.exe")],
            &[],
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
        assert_eq!(plan(saved(), &open, &[], Regroup::Applications)[0].members(), [80, 70]);
        assert!(plan(saved(), &open, &[], Regroup::SameWindows)[0].members().is_empty());
        assert!(plan(saved(), &open, &[], Regroup::Never).is_empty());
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

    #[test]
    fn restart_preserves_normal_bounds_of_maximized_split_groups() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe")]);
        g.split = Split::read("row 0:3000 1:7000");
        g.maximized = true;
        let saved = to_text(std::slice::from_ref(&g));
        assert_eq!(parse(&saved), [g.clone()]);
        g.maximized = false;
        assert_eq!(parse(&saved.replace("z\t1\n", "")), [g]);
    }

    #[test]
    fn visible_tabs_are_remembered_and_come_back_with_their_windows() {
        let mut g = group(vec![slot(1, "a.exe"), slot(2, "b.exe"), slot(3, "c.exe")]);
        g.split = Split::read("row 0:2000 1:3000 2:5000");
        assert_eq!(parse(&to_text(&[g.clone()])), vec![g.clone()]);
        // Without that line, as in a file of 0.5.3, a single tab is visible.
        let old: String =
            to_text(&[g.clone()]).lines().filter(|l| !l.starts_with('v')).map(|l| format!("{l}\n")).collect();
        assert_eq!(parse(&old), vec![SavedGroup { split: None, ..g.clone() }]);
        // A pane whose tab is not in the file.
        let bad = to_text(&[g.clone()]).replace("2:5000", "7:5000");
        assert_eq!(parse(&bad)[0].split, Split::read("row 0:2 1:3"));

        let mut a = Awaited::hold(g, &[1, 3], None);
        assert_eq!(a.split(), Split::with_parts(crate::model::split::Axis::Row, &[(1_isize, 2), (3, 5)]));
        assert_eq!(a.offer(&slot(2, "b.exe"), Regroup::SameWindows), Some(1));
        assert_eq!(a.split().map(|s| s.len()), Some(3));
        a.remove(1);
        assert_eq!(a.split(), Split::with_parts(crate::model::split::Axis::Row, &[(2_isize, 3), (3, 5)]));
        a.remove(2);
        assert_eq!(a.split(), None);
    }
}
