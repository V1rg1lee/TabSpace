//! Ordres reçus d'un autre lancement du programme, et relevé d'état pour les tests.

use super::*;

impl App {
    /// Ordres reçus d'un autre lancement du programme : `tabspace group 0x1234 0x5678`…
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
            // `set barre compacte` : même syntaxe que le fichier de réglages.
            ("set", _) => {
                if let [key, value] = rest[..] {
                    let line = format!("{key} = {value}");
                    self.set(|s| *s = Settings::parse(&(s.to_text() + &line)));
                }
            }
            ("space", Some(w)) => {
                if let Some(g) = self.group_of(w) {
                    self.send_to_new_space(g);
                }
            }
            ("next", _) => self.step(Step::Next),
            ("prev", _) => self.step(Step::Previous),
            ("picker", _) => self.open_picker(None),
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
            "stats events={} renders={} hooks={} spaces_ok={} attendus={}",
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
                "group {} bar={} shown={} max={} min={} full={} frame={},{},{},{} active={}",
                g.id,
                g.bar.0,
                g.bar_shown,
                g.maximized.is_some(),
                g.minimized,
                g.fullscreen,
                f.l,
                f.t,
                f.r,
                f.b,
                g.tabs.active().0
            );
            for w in g.tabs.items() {
                let v = w.visible_rect().unwrap_or_default();
                let _ = writeln!(s, "tab {} {},{},{},{} rigid={}", w.0, v.l, v.t, v.r, v.b, self.reg.rigid(*w));
            }
        }
        s
    }
}
