//! Orders received from another run of the program, and state dump for the tests.

#![forbid(unsafe_code)]

use super::*;
use crate::model::look::{HIDINGS, SIDES, SIZES, name_of};
use crate::model::restore::Options;
use choosing::By;
use pages::Page;
use profiles::{Need, Scope};

impl App {
    /// Orders received from another run of the program: `tabspace group 0x1234 0x5678`…
    pub(super) fn command(&mut self, line: &str) {
        let mut words = line.split_whitespace();
        let verb = words.next().unwrap_or("");
        let rest: Vec<&str> = words.collect();
        let wins: Vec<Win> = rest.iter().filter_map(|s| s.parse().ok()).map(Win).collect();
        let first = wins.first().copied();
        match (verb, first) {
            ("group", _) => self.create(&wins),
            ("add", Some(to)) => {
                for &w in &wins[1..] {
                    if let Some(g) = self.group_of(to) {
                        self.join(g, w);
                    }
                }
            }
            ("select", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    self.select(g, w);
                }
            }
            ("detach", Some(w)) => self.detach(w),
            ("dissolve", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    self.dissolve(g, Why::Dissolved);
                }
            }
            ("exclude", Some(w)) => self.exclude(w),
            // `set bar compact`: same syntax as the settings file.
            ("set", _) => {
                if let [key, value @ ..] = &rest[..] {
                    let line = format!("{key} = {}", value.join(" "));
                    self.set(|s| *s = Settings::parse(&(s.to_text() + &line)));
                }
            }
            // `space 0x1234` or `space 0x1234 new My name`: new desktop; `space 0x1234 id ID`: that one.
            ("space", Some(w)) => {
                let to = match rest.get(1..) {
                    Some(["id", id]) => u128::from_str_radix(id, 16).ok().map(space::Destination::Known),
                    Some(["new", name @ ..]) => Some(space::Destination::New(name.join(" "))),
                    _ => Some(space::Destination::New(String::new())),
                };
                if let Some((g, to)) = self.group_of(w).zip(to) {
                    self.send_to_space(g, to);
                }
            }
            ("go", _) => {
                if let Some(id) = rest.first().and_then(|id| u128::from_str_radix(id, 16).ok()) {
                    self.go_to_space(id);
                }
            }
            // `to-screen-space 0x1234 3`, `show-screen-space 3`: a Space of a screen, by its number.
            ("to-screen-space", Some(w)) => {
                if let Some(to) = rest.get(1).and_then(|n| n.parse().ok()) {
                    let m = self.member_of(w);
                    self.tell_local(|app| app.send_local(m, to));
                }
            }
            ("show-screen-space", _) => {
                if let Some(to) = rest.first().and_then(|n| n.parse().ok()) {
                    self.tell_local(|app| app.show_local(to));
                }
            }
            ("new-space", _) => self.new_space(rest.join(" ")),
            ("spaces", _) => self.obey(Id::Navigator.into()),
            ("mission-control", _) => self.obey(Id::MissionControl.into()),
            ("switcher", _) => self.obey(Id::Switcher.into()),
            // `move 0x1234 0x5678 1`: the first window goes to the group of the second one, at gap 1.
            ("move", Some(w)) => {
                if let Some(g) = wins.get(1).and_then(|&o| self.group_of(o)) {
                    self.transfer(w, self.groups[g].id, wins.get(2).map_or(usize::MAX, |i| i.0.max(0) as usize));
                }
            }
            ("merge", Some(w)) => {
                if let (Some(s), Some(d)) = (self.group_of(w), wins.get(1).and_then(|&o| self.group_of(o))) {
                    self.merge(self.groups[s].id, self.groups[d].id, usize::MAX);
                }
            }
            ("rename", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    self.set_name(g, &rest[1..].join(" "));
                }
            }
            // `name-tab 0x1234 My name`, or without a name.
            ("name-tab", Some(w)) => self.name_tab(w, &rest[1..].join(" ")),
            ("rename-tab", Some(w)) => self.rename_tab(w),
            ("pin" | "unpin", Some(_)) => self.pin(&wins, verb == "pin"),
            ("detach-all", Some(_)) => self.detach_all(&wins),
            ("split", Some(_)) => self.split(&wins),
            // `move-all 0x1234 0x5678 to 0x9abc`: the last one says which group.
            ("move-all", Some(_)) => {
                if let Some(g) = wins.last().and_then(|&o| self.group_of(o)) {
                    self.transfer_all(&wins[..wins.len() - 1], self.groups[g].id, usize::MAX);
                }
            }
            ("tabs-to", Some(_)) => {
                if let Some(id) = rest.last().and_then(|id| u128::from_str_radix(id, 16).ok()) {
                    self.send_tabs(&wins[..wins.len() - 1], space::Destination::Known(id));
                }
            }
            // Without the question asked to the user above three windows.
            ("close-all", Some(_)) => {
                self.to_close = wins;
                self.close_now();
            }
            // `look 0x1234 side left`, `tab-color 0x1234 red`, `sort 0x1234 name down`.
            // Only what the menu offers, never any program.
            ("open-in", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    let (here, others) = self.known_apps(g);
                    let wanted = |a: &crate::model::app_id::App| {
                        rest.get(1).is_some_and(|p| a.id.program.eq_ignore_ascii_case(p))
                    };
                    match here.into_iter().chain(others).find(wanted) {
                        Some(app) => self.open_in(self.groups[g].id, app),
                        None => self.diary.note("open-in: this application is not offered"),
                    }
                }
            }
            ("look", Some(w)) => {
                if let (Some(g), Some([key, value])) = (self.group_of(w), rest.get(1..3)) {
                    self.change_look(g, |l| _ = l.read(key, value));
                }
            }
            // `icon-file 0x1234 C:\icon.ico`: as if this file had been chosen in the dialog.
            ("icon-file", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    let taken = picture::take_in(Path::new(&rest[1..].join(" ")));
                    self.picture_chosen(self.groups[g].key, taken);
                }
            }
            ("tab-color", Some(w)) => {
                self.tint_tabs(&[w], rest.get(1).and_then(|t| Tint::parse(t)));
            }
            ("sort", Some(w)) => {
                let by = match rest.get(1).copied() {
                    Some("application") => By::Application,
                    Some("use") => By::Use,
                    _ => By::Name,
                };
                if let Some(g) = self.group_of(w) {
                    self.sort(g, by, rest.get(2) == Some(&"down"));
                }
            }
            ("recent", _) => self.obey(Id::LastTab.into()),
            ("tab", _) => {
                if let Some(n) = first.and_then(|n| u8::try_from(n.0).ok()).filter(|n| *n > 0) {
                    self.obey(Call::with(Id::GoToTab, Arg::Place(n)));
                }
            }
            // `pane show 0x1234 row`: this tab beside the active one.
            ("pane", _) => {
                if let Some(w) = rest.get(1).and_then(|w| w.parse().ok()).map(Win) {
                    self.pane_command(rest[0], w, &rest[2..]);
                }
            }
            ("show-bar", _) => self.obey(Id::ShowBar.into()),
            ("reform", _) => self.obey(Id::Reform.into()),
            ("next", _) => self.obey(Id::NextTab.into()),
            ("prev", _) => self.obey(Id::PreviousTab.into()),
            ("picker", _) => self.obey(Id::NewGroup.into()),
            ("dump", _) => {
                scribe::SCRIBE.settle();
                drop(fs::write(line.trim_start_matches("dump ").trim(), self.dump()));
            }
            ("workspace", _) => self.workspace_command(&rest),
            ("quit", _) => self.obey(Id::Quit.into()),
            ("start-with-windows", _) => self.start_with_windows(rest.first() == Some(&"on")),
            _ => {}
        }
    }

    /// An order that means the same as a command, on the group in front. None of them asks a question.
    fn obey(&mut self, call: Call) {
        let ran = self.run(&call, &self.context(), Source::Keys);
        self.after(ran);
    }

    /// `workspace save NAME`, `workspace restore launch create NAME`…: the options come before the name.
    fn workspace_command(&mut self, words: &[&str]) {
        let Some((&verb, rest)) = words.split_first() else { return };
        let (mut options, mut rest) = (Options::default(), rest);
        while let Some((word, after)) = rest.split_first().filter(|_| matches!(verb, "restore" | "preview")) {
            match *word {
                "launch" => options.launch = true,
                "create" => options.create = true,
                "regroup" => options.regroup = true,
                _ => break,
            }
            rest = after;
        }
        let name = rest.join(" ");
        let first_word = || rest.get(1..).unwrap_or_default().join(" ");
        match verb {
            "save" => self.survey(Need::Save(Scope::Spaces(vec![self.here()]), name)),
            // `save-spaces ID,ID NAME`, in hexadecimal.
            "save-spaces" => {
                let ids = rest.first().unwrap_or(&"").split(',').filter_map(|i| u128::from_str_radix(i, 16).ok());
                self.survey(Need::Save(Scope::Spaces(ids.collect()), first_word()));
            }
            // `save-group 0x1234 NAME`.
            "save-group" => {
                let w = rest.first().and_then(|w| w.parse().ok()).map(Win);
                if let Some(g) = w.and_then(|w| self.group_of(w)) {
                    self.survey(Need::Save(Scope::Group(self.groups[g].id), first_word()));
                }
            }
            "manage" => self.open_manager(Page::List),
            "rules" => self.open_manager(Page::Rules),
            "close" => self.close_manager(),
            "cancel" => self.cancel_restoration(),
            "undo" => self.undo_restoration(),
            "import" => self.import(Path::new(&name)),
            // `export C:\file.tabspace NAME`.
            "export" => {
                if let (Some(path), Some(stem)) = (rest.first(), self.named_profile(&first_word())) {
                    self.export(&stem, Path::new(path));
                }
            }
            _ => {
                let Some(stem) = self.named_profile(&name) else {
                    return self.notify(tr!("workspaces.no-such-name"));
                };
                match verb {
                    "restore" | "preview" => self.survey(Need::Restore { stem, options, now: verb == "restore" }),
                    "update" => self.survey(Need::Update(stem)),
                    "duplicate" => self.duplicate(&stem),
                    _ => {}
                }
            }
        }
    }

    pub(super) fn dump(&self) -> String {
        let mut s = String::new();
        let st = &self.stats;
        let _ = writeln!(
            s,
            "stats events={} renders={} hooks={} spaces_ok={} awaited={}",
            st.events,
            st.renders,
            self.reg.hook_sets(),
            self.spaces_ok,
            self.waiting.iter().map(|a| a.missing().len()).sum::<usize>()
        );
        let _ = writeln!(s, "{}", st.moves.summary());
        let ms: Vec<String> = st.switches.iter().map(|v| format!("{v:.2}")).collect();
        let _ = writeln!(s, "switches {}", ms.join(" "));
        for (i, g) in self.groups.iter().enumerate() {
            let f = g.frame;
            let _ = writeln!(
                s,
                "group {} bar={} shown={} max={} min={} full={} space={:x} moving={} frame={},{},{},{} active={} first={} name_w={} side={} size={} hide={} out={} pinned={} top={} group_close={} rtl={} column={} chosen={} name={}",
                g.id,
                g.bar.0,
                g.bar_shown,
                g.maximized.is_some(),
                g.minimized,
                g.fullscreen,
                g.space,
                g.travel.is_some(),
                f.l,
                f.t,
                f.r,
                f.b,
                g.tabs.active().0,
                g.first,
                g.name_width().unwrap_or(0),
                name_of(&SIDES, &g.stance.side),
                name_of(&SIZES, &g.stance.size),
                name_of(&HIDINGS, &g.stance.hiding),
                g.out,
                g.tabs.pinned(),
                g.look.on_top,
                g.group_close,
                crate::model::text::Direction::current() == crate::model::text::Direction::Rtl,
                g.stance.column,
                g.tabs.items().iter().filter(|w| self.selected.contains(**w)).count(),
                g.name
            );
            self.dump_split(i, &mut s);
            self.dump_stacks(i, &mut s);
            for w in g.tabs.items() {
                let v = w.visible_rect().unwrap_or_default();
                let m = self.reg.get(*w);
                let _ = writeln!(
                    s,
                    "tab {} {},{},{},{} rigid={} chosen={} color={} stack={} name={}",
                    w.0,
                    v.l,
                    v.t,
                    v.r,
                    v.b,
                    self.reg.rigid(*w),
                    self.selected.contains(*w),
                    self.tint_of(*w).map_or_else(|| "none".to_owned(), Tint::word),
                    g.tabs.stack_of(*w).map_or(0, |s| s.id),
                    m.map_or("", |m| m.name.as_str())
                );
            }
        }
        if let Some(picker) = &self.snap {
            picker.dump(&mut s);
        }
        self.dump_local(&mut s);
        self.dump_draft(&mut s);
        self.dump_taskbar(&mut s);
        if let Some(m) = &self.manager {
            m.dump(&mut s);
        }
        self.dump_restoration(&mut s);
        if let Some(p) = &self.palette {
            p.dump(&mut s);
        }
        if let Some(p) = &self.switcher {
            p.dump(&mut s);
        }
        if let Some(h) = &self.hint {
            let _ = writeln!(s, "hint {}", h.text);
        }
        if let Some(t) = &self.tip {
            t.dump(&mut s);
        }
        self.pointing.dump(&mut s);
        self.dump_rules(&mut s);
        self.launches.dump(&mut s);
        if let Some(o) = &self.overview {
            o.dump(&mut s);
        }
        s
    }
}
