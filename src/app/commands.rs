//! Orders received from another run of the program, and state dump for the tests.

use super::*;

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
                if let [key, value] = rest[..] {
                    let line = format!("{key} = {value}");
                    self.set(|s| *s = Settings::parse(&(s.to_text() + &line)));
                }
            }
            // `space 0x1234` or `space 0x1234 new My name`: new desktop; `space 0x1234 id 784c92f7…`: that one.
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
            ("new-space", _) => self.new_space(rest.join(" ")),
            ("spaces", _) => self.open_navigator(),
            ("mission-control", _) => self.open_overview(),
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
            ("reform", _) => self.reform(),
            ("next", _) => self.step(Step::Next),
            ("prev", _) => self.step(Step::Previous),
            ("picker", _) => self.open_picker(None, &[]),
            ("dump", _) => drop(fs::write(line.trim_start_matches("dump ").trim(), self.dump())),
            ("quit", _) => self.quit(),
            _ => {}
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
        for g in &self.groups {
            let f = g.frame;
            let _ = writeln!(
                s,
                "group {} bar={} shown={} max={} min={} full={} space={:x} moving={} frame={},{},{},{} active={} first={} name_w={} name={}",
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
                g.name_width(self.settings.bar).unwrap_or(0),
                g.name
            );
            for w in g.tabs.items() {
                let v = w.visible_rect().unwrap_or_default();
                let _ = writeln!(s, "tab {} {},{},{},{} rigid={}", w.0, v.l, v.t, v.r, v.b, self.reg.rigid(*w));
            }
        }
        if let Some(o) = &self.overview {
            o.dump(&mut s);
        }
        s
    }
}
