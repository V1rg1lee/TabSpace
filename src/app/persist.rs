//! Remembered groups and settings: reading, writing, return of awaited windows.

#![forbid(unsafe_code)]

use super::*;
use crate::model::stack::{self, Stack};
use crate::platform::window::Identity;
use scribe::SCRIBE;
use std::io::{self, ErrorKind, Write};

pub(super) fn session_path() -> PathBuf {
    state_dir().join("groups.txt")
}
pub(super) fn settings_path() -> PathBuf {
    state_dir().join("settings.txt")
}

/// Replaces a file in one step: a power cut leaves the old content or the new one.
pub(super) fn replace(path: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(text.as_bytes())?;
    // Otherwise the new name may reach the disk before the content: the file would come back empty.
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path)
}

/// Reads a file that the user made through TabSpace, called `what` in the log. One that cannot be read is moved aside:
/// the next write would erase what is in it.
pub(super) fn read(path: &Path, what: &str, diary: &Diary) -> Option<String> {
    fs::read_to_string(path)
        .inspect_err(|e| {
            if e.kind() != ErrorKind::NotFound {
                let kept = fs::rename(path, path.with_extension("unreadable")).is_ok();
                diary.note(&format!("unreadable {what} (copy kept: {kept}): {e}"));
            }
        })
        .ok()
}

pub(super) fn load_settings(diary: &Diary) -> Settings {
    read(&settings_path(), "settings", diary).map_or_else(Settings::default, |t| Settings::parse(&t))
}

fn slot(w: Win) -> Option<Slot> {
    let Identity { pid, born, .. } = Identity::of(w)?;
    Some(Slot { handle: w.0, pid, born, class: w.class(), exe: win::process_path(pid)?, marks: Marks::default() })
}

/// Time before a change of active tab is written.
const ACTIVE_MS: u32 = 5000;

impl App {
    pub(super) fn save_settings(&self) {
        if let Err(e) = replace(&settings_path(), &self.settings.to_text()) {
            self.diary.note(&format!("settings cannot be saved: {e}"));
            self.notify(tr!("settings.not-saved"));
        }
    }

    pub(super) fn saved(&self, g: &Group) -> SavedGroup {
        let slot = |&w: &Win| {
            let mut s = self.reg.get(w)?.slot();
            s.marks.pinned = g.tabs.is_pinned(w);
            s.marks.stack = g.tabs.stack_of(w).map(|s| s.id);
            Some(s)
        };
        let mut slots: Vec<Slot> = g.tabs.items().iter().filter_map(slot).collect();
        let mut stacks = g.tabs.stacks().to_vec();
        if let Some(a) = self.waiting.iter().find(|a| a.gid == Some(g.id)) {
            let missing = a.missing();
            // A stack whose tabs are all awaited is no longer in the group.
            let gone = |s: &&Stack| g.tabs.stack(s.id).is_none() && missing.iter().any(|m| m.marks.stack == Some(s.id));
            stacks.extend(a.saved().stacks.iter().filter(gone).cloned());
            slots.extend(missing);
        }
        // Store the normal rectangle even while the work area is filled.
        SavedGroup {
            key: g.key,
            name: g.name.clone(),
            look: g.look.clone(),
            space: self
                .layout
                .iter()
                .flat_map(Layout::desktops)
                .find(|d| d.id == g.space)
                .map(|d| session::Space { id: d.id, name: d.name.clone() }),
            stacks,
            active: g.tabs.active_index(),
            frame: g.maximized.map_or(g.frame, |m| m.before),
            maximized: g.maximized.is_some(),
            split: g.split.as_ref().and_then(|s| s.map(|w| slots.iter().position(|o| o.handle == w.0))),
            slots,
        }
    }

    /// Remembers the groups one last time, active tab included.
    pub(super) fn save_session_for_good(&mut self) {
        self.written.clear();
        self.save_session();
        self.keep_local();
    }

    /// As above, and comes back once the disk has everything: TabSpace is about to stop.
    pub(super) fn save_session_and_wait(&mut self) {
        self.save_session_for_good();
        SCRIBE.settle();
    }

    /// Remembers the groups if their members or their place changed. A change of active tab, or of visible tabs, is written
    /// a little later: it is too frequent.
    pub(super) fn save_session(&mut self) {
        // During the end of the session, applications leave one by one: forget nothing.
        if self.ending {
            return;
        }
        if self.late.depth > 0 {
            self.late.session = true;
            return;
        }
        self.mind_taskbar();
        self.mind_tip();
        let again = SCRIBE.failed();
        if again {
            self.written.clear();
            self.write_local_again();
        }
        let mut all: Vec<SavedGroup> = self.groups.iter().map(|g| self.saved(g)).collect();
        all.extend(self.waiting.iter().filter(|a| a.gid.is_none()).map(|a| a.saved().clone()));
        let same = !again
            && all.len() == self.written.len()
            && all
                .iter()
                .zip(&self.written)
                .all(|(a, b)| SavedGroup { active: b.active, split: b.split.clone(), ..a.clone() } == *b);
        if same {
            // Written a little later, once for many changes: after a crash, the right tab comes back in front.
            if all.iter().zip(&self.written).any(|(a, b)| a != b) {
                self.arm_shared(Shared::Active, ACTIVE_MS);
            }
            return;
        }
        let text = (!all.is_empty()).then(|| session::to_text(&all));
        SCRIBE.hand(session_path(), text, "groups", &self.diary);
        self.written = all;
    }

    /// At startup: restores the groups with at least two open windows, waits for the others.
    pub(super) fn recall(&mut self) {
        let Some(text) = read(&session_path(), "remembered groups", &self.diary) else { return };
        let saved = session::parse(&text);
        let open: Vec<Slot> = win::applications().into_iter().filter_map(slot).collect();
        let elsewhere: Vec<Slot> = win::applications_elsewhere().into_iter().filter_map(slot).collect();
        self.waiting = session::plan(saved, &open, &elsewhere, self.settings.regroup);
        for i in 0..self.waiting.len() {
            self.gather(i);
        }
        self.waiting.retain(|a| !a.missing().is_empty() || a.gid.is_none());
        self.diary.note(&format!("{} group(s) restored, {} waiting", self.groups.len(), self.waiting.len()));
        self.save_session();
        if !self.groups.is_empty() {
            self.tell(Tip::Restored);
        }
    }

    /// Restores an awaited group if two of its windows are there.
    fn gather(&mut self, i: usize) {
        let a = &self.waiting[i];
        let wins: Vec<Win> = a.members().into_iter().map(Win).filter(|w| w.is_application_somewhere()).collect();
        if a.gid.is_none() && wins.len() > 1 {
            let (active, frame) = (a.active().map(Win), a.frame());
            let SavedGroup { key, name, space, look, maximized, .. } = a.saved().clone();
            let frame = bring_into(frame, Monitor::at_rect(frame).work);
            let gid = self.form(&wins, active, groups::InitialFrame::Placed(frame, maximized), look);
            if let Some(g) = gid.and_then(|id| self.index(id)) {
                self.groups[g].name = name;
                if key != 0 {
                    self.groups[g].key = key;
                }
                self.give_back(i, g, &wins);
                self.give_back_layout(i, g);
                self.back_to_space(g, space.as_ref());
            }
            self.waiting[i].gid = gid;
        }
    }

    /// Shows together the tabs of awaited group `i`, now group `g`, that were visible together: those that are back.
    /// Nothing changes if the user arranged the group another way since.
    fn give_back_layout(&mut self, i: usize, g: usize) {
        let Some(s) = self.waiting[i].split().and_then(|s| s.map(|h| Some(Win(h)))) else { return };
        let gr = &self.groups[g];
        let known = s.panes().all(|w| gr.tabs.position(w).is_some());
        if known && gr.split.as_ref().is_none_or(|now| now.panes().all(|w| s.holds(w))) {
            self.give_layout(g, s);
        }
    }

    /// Gives back what the user had given to the tabs of awaited group `i`, now group `g`. A name or a color says something
    /// about one window: it goes back only to a window recognized beyond doubt. A pin belongs to the place in the group.
    fn give_back(&mut self, i: usize, g: usize, wins: &[Win]) {
        let marked: Vec<(Win, Slot)> = self.waiting[i]
            .found()
            .filter(|(h, s)| wins.contains(&Win(*h)) && s.marks != Marks::default())
            .map(|(h, s)| (Win(h), s.clone()))
            .collect();
        if marked.iter().any(|(_, s)| !s.marks.name.is_empty() || s.marks.tint.is_some()) {
            let remembered: Vec<Slot> = self.waiting.iter().flat_map(|a| a.saved().slots.clone()).collect();
            let all = win::applications().into_iter().chain(win::applications_elsewhere());
            let open: Vec<Slot> = all.filter_map(slot).collect();
            for (w, s) in &marked {
                let sure = slot(*w).is_some_and(|now| session::beyond_doubt(s, &now, &remembered, &open));
                if sure && self.reg.get(*w).is_some_and(|m| m.marks().is_plain()) {
                    self.reg.mark(*w, &s.marks);
                }
            }
        }
        // A window that is not the same one, but of the same application, is as good for a size.
        for (w, s) in &marked {
            if let Some(size) = s.marks.size {
                self.reg.set_size(*w, size);
            }
        }
        for (w, _) in marked.iter().filter(|m| m.1.marks.pinned) {
            self.groups[g].tabs.pin(*w, true);
        }
        let last = self.waiting[i].saved().stacks.iter().map(|s| s.id).max();
        self.groups[g].tabs.reserve(last.unwrap_or(0));
        // Like a pin. Back alone, a window finds its stack where it is now.
        let members: Vec<(Win, Option<u32>)> = marked.iter().map(|(w, s)| (*w, s.marks.stack)).collect();
        for pack in stack::packs(&self.waiting[i].saved().stacks, &members) {
            let tabs = &mut self.groups[g].tabs;
            if tabs.stack(pack.0.id).is_some() {
                tabs.enlist(&pack.1, pack.0.id);
            } else {
                tabs.repack(&[pack]);
            }
        }
        self.render(g);
    }

    /// A window hidden by its application (notification area) will take its place back when it returns.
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

    /// Group `from` is now part of group `to`: windows awaited by either are awaited there.
    pub(super) fn await_together(&mut self, from: u32, to: u32) {
        let concerned = |a: &Awaited| a.gid == Some(from) || a.gid == Some(to);
        let mut missing: Vec<Slot> = self.waiting.iter().filter(|a| concerned(a)).flat_map(Awaited::missing).collect();
        // The stacks of the two groups may have had the same numbers.
        missing.iter_mut().for_each(|s| s.marks.stack = None);
        self.waiting.retain(|a| !concerned(a));
        let Some(gr) = self.index(to).map(|g| &self.groups[g]) else { return };
        if !missing.is_empty() {
            let mut saved = self.saved(gr);
            saved.slots.extend(missing);
            let present: Vec<isize> = gr.tabs.items().iter().map(|w| w.0).collect();
            self.waiting.push(Awaited::hold(saved, &present, Some(to)));
        }
    }

    /// Forms again the last group dissolved, or all those dissolved together, with those of its windows that are still open.
    pub(super) fn reform(&mut self) {
        let saved = mem::take(&mut self.dissolved);
        let open: Vec<Slot> = win::applications().into_iter().filter_map(slot).collect();
        for a in session::plan(saved, &open, &[], Regroup::SameWindows) {
            self.waiting.push(a);
            let i = self.waiting.len() - 1;
            self.gather(i);
            // Only a correction: windows closed since then are not awaited.
            self.waiting.remove(i);
        }
        self.save_session();
    }

    /// A window outside any group comes to the front: was it awaited?
    pub(super) fn welcome(&mut self, w: Win) {
        if self.waiting.is_empty() || self.is_restoring() || !w.is_application() {
            return;
        }
        let Some(s) = slot(w).filter(|s| !self.settings.excludes(&s.exe)) else { return };
        let rule = self.settings.regroup;
        // A group of another Space cannot take a window that opens here.
        let here = self.here();
        let apart: Vec<u32> = self.groups.iter().filter(|g| g.space != 0 && g.space != here).map(|g| g.id).collect();
        let near = |a: &Awaited| a.gid.is_none_or(|id| !apart.contains(&id));
        let mut near = self.waiting.iter_mut().enumerate().filter(|(_, a)| near(a));
        let found = near.find_map(|(i, a)| a.offer(&s, rule).map(|at| (i, at)));
        let Some((i, at)) = found else { return };
        self.diary.note(&format!("awaited window is back: window {} {}", w.0, stem(&s.exe)));
        if let Some(g) = self.waiting[i].gid.and_then(|id| self.index(id)) {
            let gid = self.groups[g].id;
            self.join_at(g, w, at);
            if let Some(g) = self.group_of(w).filter(|&g| self.groups[g].id == gid) {
                self.give_back(i, g, &[w]);
                self.give_back_layout(i, g);
            }
        } else {
            self.gather(i);
        }
        self.waiting.retain(|a| !a.missing().is_empty() || a.gid.is_none());
        self.save_session();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_replaced_whole_and_an_unreadable_one_is_kept() {
        let dir = std::env::temp_dir().join(format!("tabspace-replace-{}", std::process::id()));
        let path = dir.join("settings.txt");
        replace(&path, "theme = light\n").expect("the folder is made too");
        replace(&path, "theme = dark\n").expect("write");
        assert_eq!(fs::read_to_string(&path).expect("read"), "theme = dark\n");
        assert_eq!(fs::read_dir(&dir).expect("list").count(), 1, "nothing is left beside it");

        fs::write(&path, [0xff, 0xfe, 0]).expect("write");
        assert_eq!(read(&path, "settings", &Diary::new(dir.clone())), None);
        assert!(!path.exists(), "the next write would erase it");
        assert_eq!(fs::read(path.with_extension("unreadable")).expect("read"), [0xff, 0xfe, 0]);
        fs::remove_dir_all(&dir).expect("the folder of the test goes");
    }
}
