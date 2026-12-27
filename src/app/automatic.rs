//! Automatic rules: what happens to a window that has just opened.
//!
//! Without an active rule, nothing here runs. A window is looked at once in its life, a moment after it first comes to the
//! front, and never while the user is moving something. That is what makes a loop impossible: whatever the user does with
//! it afterwards is the last word. The windows that were already open when a rule is switched on are not touched, except
//! to welcome a new one beside them.

use super::*;
use crate::model::rules::{self, Action as Wish, Facts, Rule};
use crate::platform::identity;
use errand::Goal as Then;
use space::Destination;
use std::collections::HashSet;

/// Time left to a window to become what it will be.
const CALM_MS: u32 = 350;
/// Wait while the user is busy with the windows.
const LATER_MS: u32 = 600;

/// A window, and the thread that made it: Windows gives the numbers of windows again.
type Known = (Win, u32);

fn known(w: Win) -> Known {
    (w, w.owner_ids().1)
}

#[derive(Debug, Default)]
pub(super) struct Automatic {
    pub rules: Vec<Rule>,
    /// Until the end of this run.
    pub paused: bool,
    /// Made by a later version: read by nobody here, and never written over.
    foreign: bool,
    /// Windows already looked at.
    seen: HashSet<Known>,
    /// Windows to look at once calm returns.
    due: Vec<Win>,
    /// Windows that the user took out of a group: no rule makes them join another.
    apart: HashSet<Known>,
    /// Why a window is where it is, in words for the user.
    why: HashMap<Win, String>,
    /// Group to be named once its window arrives on another Space.
    to_name: HashMap<Win, String>,
}

fn path() -> PathBuf {
    state_dir().join("rules.txt")
}

impl Automatic {
    pub fn load() -> Self {
        let text = fs::read_to_string(path()).unwrap_or_default();
        let foreign = !text.trim().is_empty() && !rules::is_known(&text);
        Self { rules: rules::parse(&text), foreign, ..Self::default() }
    }
    fn active(&self) -> bool {
        !self.paused && self.rules.iter().any(|r| r.on)
    }
    pub fn why(&self, w: Win) -> Option<&String> {
        self.why.get(&w)
    }
    pub fn forget(&mut self, w: Win) {
        self.why.remove(&w);
        self.to_name.remove(&w);
    }
    /// A window that was in a group is not new, even if it was never seen alone.
    pub fn settle(&mut self, w: Win) {
        if self.active() && w.exists() {
            self.seen.insert(known(w));
        }
    }
    pub fn set_apart(&mut self, w: Win) {
        self.forget(w);
        if self.active() {
            self.apart.insert(known(w));
        }
    }
}

impl App {
    /// The windows there are now are not new: no rule will move them.
    pub(super) fn known_to_rules(&mut self) {
        if self.auto.active() {
            let all = win::applications().into_iter().chain(win::applications_elsewhere());
            self.auto.seen.extend(all.map(known));
            self.auto.due.clear();
        }
    }

    /// Changes the rules, and keeps them.
    pub(super) fn change_rules(&mut self, change: impl FnOnce(&mut Vec<Rule>)) {
        if self.auto.foreign {
            return self.notify("The rules were written by a later version of TabSpace. They were left as they are.");
        }
        let was = self.auto.active();
        change(&mut self.auto.rules);
        self.auto.rules.truncate(rules::MAX);
        if let Err(e) = persist::replace(&path(), &rules::to_text(&self.auto.rules)) {
            self.diary.note(&format!("rules cannot be saved: {e}"));
            self.notify("The rules could not be saved.");
        }
        if !was {
            self.known_to_rules();
        }
        self.refresh_manager();
    }

    pub(super) fn pause_rules(&mut self, paused: bool) {
        self.auto.paused = paused;
        // Those that opened meanwhile stay where they are.
        self.known_to_rules();
        self.refresh_manager();
    }

    /// A window outside any group is in front. If it is new and a rule is active, it is looked at soon.
    pub(super) fn consider(&mut self, w: Win) {
        if self.auto.active() && !self.auto.seen.contains(&known(w)) && !self.auto.due.contains(&w) {
            self.auto.due.push(w);
            self.arm_shared(Shared::Rules, CALM_MS);
        }
    }

    /// Looks at the new windows, unless the user is busy.
    pub(super) fn apply_rules(&mut self) {
        self.auto.due.retain(|w| w.exists());
        self.auto.seen.retain(|k| k.0.exists());
        self.auto.apart.retain(|k| k.0.exists());
        if self.auto.due.is_empty() || !self.auto.active() {
            return self.auto.due.clear();
        }
        let busy = self.drag.is_some()
            || self.overview.is_some()
            || self.is_restoring()
            // The window that just opened may be for a group.
            || !self.launches.is_empty()
            || self.groups.iter().any(|g| g.interactive || g.travel.is_some())
            || win::mouse_held()
            || win::foreground().in_move_loop();
        if busy {
            return self.arm_shared(Shared::Rules, LATER_MS);
        }
        for w in mem::take(&mut self.auto.due) {
            self.auto.seen.insert(known(w));
            self.apply_rule(w);
        }
    }

    fn facts(w: Win) -> Option<Facts> {
        let id = identity::app_of(w)?;
        Some(Facts { id, fullscreen: w.fullscreen(), passing: !w.resizable() && !w.zoomed() })
    }

    /// The rule for this window, if it may be moved at all.
    fn rule_for(&self, w: Win) -> Option<Rule> {
        if self.group_of(w).is_some() || !w.is_application() || !self.welcomes(w) || w.hung() {
            return None;
        }
        rules::decide(&self.auto.rules, &Self::facts(w)?).map(|v| v.rule.clone())
    }

    fn apply_rule(&mut self, w: Win) {
        let Some(rule) = self.rule_for(w) else { return };
        self.layout = Layout::read();
        let here = self.here();
        let to = if rule.space.is_empty() { Some(Destination::Known(here)) } else { self.space_of_rule(&rule) };
        let Some(to) = to else {
            // Said in the log, and in the list of rules: a message at each new window would be a nuisance.
            return self.diary.note("a rule names a Space that does not exist: window left where it is");
        };
        if to != Destination::Known(here) && !self.spaces_ok {
            return self.diary.note("a rule needs another Space, and desktops do not respond: window left where it is");
        }
        self.diary.note(&format!("rule applied to window {} {}", w.0, app_name(w)));
        match &rule.action {
            Wish::Ignore => {}
            Wish::Alone => {
                self.explain(w, &rule);
                if to != Destination::Known(here) {
                    self.bring(w, here, to, Then::Alone);
                }
            }
            Wish::Group(name) => self.join_by_rule(w, name, to, &rule),
        }
    }

    fn explain(&mut self, w: Win, rule: &Rule) {
        let name = if rule.name.is_empty() { rule.sentence() } else { rule.name.clone() };
        self.auto.why.insert(w, format!("Placed by the rule \u{201c}{name}\u{201d}"));
    }

    /// Space named by a rule, or the one to create if the rule allows it.
    fn space_of_rule(&self, rule: &Rule) -> Option<Destination> {
        let l = self.layout.as_ref()?;
        let named = |d: &&crate::spaces::Desktop| l.label(d.id).is_some_and(|n| n.eq_ignore_ascii_case(&rule.space));
        let found = l.desktops().iter().find(named).map(|d| Destination::Known(d.id));
        found.or_else(|| rule.create.then(|| Destination::New(rule.space.clone())))
    }

    fn join_by_rule(&mut self, w: Win, name: &str, to: Destination, rule: &Rule) {
        let here = self.here();
        let there = |space: u128| matches!(to, Destination::Known(d) if d == space || space == 0 && d == here);
        let same = |g: &&Group| g.name.eq_ignore_ascii_case(name) && g.travel.is_none() && there(g.space);
        if let Some(gid) = self.groups.iter().find(same).map(|g| g.id) {
            self.explain(w, rule);
            if to == Destination::Known(here) {
                if let Some(g) = self.index(gid) {
                    self.join(g, w);
                }
            } else {
                self.bring(w, here, to, Then::Group(gid));
            }
            return;
        }
        // The group does not exist yet: it takes two windows, and the first one waits for the second where the rule sends
        // it.
        if to != Destination::Known(here) {
            self.explain(w, rule);
            let Destination::Known(space) = to else { return self.bring(w, here, to, Then::Alone) };
            let name = name.to_owned();
            let wins = win::applications_elsewhere();
            return self.ask(move || {
                let at = Helper::locate(&wins).unwrap_or_default();
                let near = wins.into_iter().zip(at).filter(|x| x.1 == space).map(|x| x.0).collect();
                space::Reply::Neighbours { win: w, space, near, name }
            });
        }
        let near = win::applications();
        if let Some(host) = self.partner(w, name, &near) {
            self.explain(w, rule);
            self.explain(host, rule);
            self.pair(host, &[w], w);
            if let Some(g) = self.group_of(w) {
                self.set_name(g, name);
            }
        }
    }

    /// Window that would form this group with `w`: alone, visible to the user, and wanted by a rule in the same group.
    fn partner(&self, w: Win, name: &str, near: &[Win]) -> Option<Win> {
        let wanted = |&&p: &&Win| {
            p != w
                && !p.minimized()
                && !self.auto.apart.contains(&known(p))
                && self.group_of(p).is_none()
                && self.welcomes(p)
                && Self::facts(p)
                    .and_then(|f| rules::decide(&self.auto.rules, &f).map(|v| v.rule.action.clone()))
                    .is_some_and(|a| matches!(a, Wish::Group(n) if n.eq_ignore_ascii_case(name)))
        };
        near.iter().find(wanted).copied()
    }

    /// The windows of the Space where a rule sends `w` are known: it goes there, beside a partner if there is one.
    pub(super) fn neighbours(&mut self, w: Win, space: u128, near: &[Win], name: String) {
        if !w.exists() || self.group_of(w).is_some() {
            return;
        }
        let then = self.partner(w, &name, near).map_or(Then::Alone, |host| {
            self.auto.to_name.insert(w, name);
            Then::With(host)
        });
        self.bring(w, self.here(), Destination::Known(space), then);
    }

    /// A window has arrived where a rule sent it.
    pub(super) fn named_by_rule(&mut self, w: Win) {
        if let Some(name) = self.auto.to_name.remove(&w)
            && let Some(g) = self.group_of(w)
        {
            self.set_name(g, &name);
        }
    }

    /// Adds the rules that a workspace carries. They stay off: the user switches them on.
    pub(super) fn add_rules(&mut self, new: Vec<Rule>) {
        self.change_rules(|all| {
            for r in new {
                let same = |x: &Rule| (&x.id, &x.action, &x.space) == (&r.id, &r.action, &r.space);
                if !all.iter().any(same) {
                    all.push(Rule { on: false, ..r });
                }
            }
        });
    }

    /// Rules about the groups of a workspace, to be saved with it.
    pub(super) fn rules_about(&self, rooms: &[crate::model::profile::Room]) -> Vec<Rule> {
        let names: Vec<&str> = rooms.iter().flat_map(|r| &r.sets).map(|s| s.name.as_str()).collect();
        let about = |r: &&Rule| matches!(&r.action, Wish::Group(n) if names.iter().any(|x| x.eq_ignore_ascii_case(n)));
        self.auto.rules.iter().filter(about).cloned().collect()
    }

    pub(super) fn dump_rules(&self, s: &mut String) {
        if !self.auto.rules.is_empty() {
            let _ =
                writeln!(s, "rules {} paused={} due={}", self.auto.rules.len(), self.auto.paused, self.auto.due.len());
        }
        for (w, why) in &self.auto.why {
            let _ = writeln!(s, "why {} {why}", w.0);
        }
    }
}
