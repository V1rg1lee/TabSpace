//! Automatic rules: what happens to a window that has just opened.
//!
//! Without an active rule, nothing here runs. A window is looked at once in its life, a moment after it first comes to the
//! front, and never while the user is moving something or a
//! full screen application is in front. Only a window that no rule took is looked at a few times more, for its title. That is what makes a loop impossible: whatever the user does with
//! it afterwards is the last word. The windows that were already open when a rule is switched on are not touched, except
//! to welcome a new one beside them.

#![forbid(unsafe_code)]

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
/// A title often comes after its window: times after the first look when a window that no rule took is looked at again, if a
/// rule reads titles. Then never more.
const AGAIN: [Duration; 3] = [Duration::from_millis(800), Duration::from_millis(2500), Duration::from_secs(6)];

/// Window whose title may still come.
#[derive(Debug)]
struct Late {
    win: Win,
    since: Instant,
    looks: usize,
    /// Where it was: the user has not moved it since.
    at: Option<Rect>,
}

/// An open window, and what the rules say of it.
pub(super) struct Tried {
    pub win: Win,
    pub facts: Option<Facts>,
    /// A rule would move it, if asked now.
    pub moves: bool,
    pub why: String,
}

impl Tried {
    pub fn title(&self) -> String {
        let title = self.facts.as_ref().map_or("", |f| f.title.as_str());
        if title.is_empty() { app_name(self.win) } else { title.chars().take(80).collect() }
    }
    pub fn id(&self) -> crate::model::app_id::AppId {
        self.facts.as_ref().map(|f| f.id.clone()).unwrap_or_default()
    }
}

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
    late: Vec<Late>,
    /// Windows that the user took out of a group: no rule makes them join another.
    apart: HashSet<Known>,
    /// Why a window is where it is, in words for the user.
    why: HashMap<Win, String>,
    /// Name of the group, unless it has one, and stack there, once its window arrives on another Space.
    to_name: HashMap<Win, (String, String)>,
}

fn path() -> PathBuf {
    state_dir().join("rules.txt")
}

impl Automatic {
    pub fn load(diary: &Diary) -> Self {
        let text = persist::read(&path(), "rules", diary).unwrap_or_default();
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
            return self.notify(tr!("rules.later-version"));
        }
        let was = self.auto.active();
        change(&mut self.auto.rules);
        self.auto.rules.truncate(rules::MAX);
        if let Err(e) = persist::replace(&path(), &rules::to_text(&self.auto.rules)) {
            self.diary.note(&format!("rules cannot be saved: {e}"));
            self.notify(tr!("rules.not-saved"));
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
        if !self.auto.active() {
            return;
        }
        let new = !self.auto.seen.contains(&known(w)) && !self.auto.due.contains(&w);
        if new {
            self.auto.due.push(w);
        }
        // Some may wait since a full screen application hid them.
        if new || !self.auto.due.is_empty() {
            self.arm_shared(Shared::Rules, CALM_MS);
        }
    }

    /// Looks at the new windows, unless the user is busy.
    pub(super) fn apply_rules(&mut self) {
        self.auto.due.retain(|w| w.exists());
        self.auto.seen.retain(|k| k.0.exists());
        self.auto.apart.retain(|k| k.0.exists());
        self.auto.late.retain(|l| l.win.exists());
        if !self.auto.active() {
            self.auto.late.clear();
            return self.auto.due.clear();
        }
        if self.auto.due.is_empty() && self.auto.late.is_empty() {
            return;
        }
        // A game or a film: nothing moves behind it. Looked at with the next window that comes to the front.
        let front = win::foreground();
        if front.fullscreen() && !self.auto.due.contains(&front) {
            return;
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
        // One at a time: the next one may be for the group that this one forms.
        if !self.auto.due.is_empty() {
            let w = self.auto.due.remove(0);
            self.auto.seen.insert(known(w));
            if !self.apply_rule(w) && self.auto.rules.iter().any(|r| r.on && r.reads_titles()) {
                self.auto.late.push(Late { win: w, since: Instant::now(), looks: 0, at: w.rect() });
            }
        }
        self.look_again();
        let next = self.auto.late.iter().map(|l| AGAIN[l.looks].saturating_sub(l.since.elapsed())).min();
        if !self.auto.due.is_empty() {
            self.arm_shared(Shared::Rules, CALM_MS);
        } else if let Some(wait) = next {
            self.arm_shared(Shared::Rules, wait.as_millis() as u32 + 20);
        }
    }

    /// Looks again at the windows whose title was not there yet. Not at those that the user has moved or grouped since.
    fn look_again(&mut self) {
        for mut l in mem::take(&mut self.auto.late) {
            let apart = self.auto.apart.contains(&known(l.win));
            if apart || l.win.rect() != l.at || self.group_of(l.win).is_some() {
                continue;
            }
            if l.since.elapsed() >= AGAIN[l.looks] {
                if self.apply_rule(l.win) {
                    continue;
                }
                l.looks += 1;
            }
            if l.looks < AGAIN.len() {
                self.auto.late.push(l);
            }
        }
    }

    /// Applies the rules to the windows that are open, because the user asked. Those in a group, and those that the user took
    /// out of one, stay as they are.
    pub(super) fn apply_to_open(&mut self) {
        for t in self.tried().into_iter().filter(|t| t.moves) {
            if !self.auto.due.contains(&t.win) {
                self.auto.due.push(t.win);
            }
        }
        if self.auto.due.is_empty() {
            return self.notify(tr!("rules.nothing-to-do"));
        }
        self.arm_shared(Shared::Rules, CALM_MS);
    }

    /// What the rules say of the windows of this desktop.
    pub(super) fn tried(&self) -> Vec<Tried> {
        let grouped =
            self.groups.iter().enumerate().flat_map(|(g, gr)| gr.tabs.items().iter().map(move |w| (*w, Some(g))));
        let loose = win::applications().into_iter().filter(|w| self.group_of(*w).is_none()).map(|w| (w, None));
        let all = grouped.chain(loose).filter(|x| isolation::may_touch(x.0));
        all.map(|(w, g)| {
            let facts = Self::facts(w);
            let found = facts.as_ref().and_then(|f| rules::decide(&self.auto.rules, f)).map(|v| v.rule.sentence());
            let apart = self.auto.apart.contains(&known(w));
            let (moves, why) = match (g, found) {
                (Some(g), _) => {
                    let why = self.auto.why(w).cloned().into_iter();
                    let stays = ui_tr!("rules.stays-in", group = self.label(g));
                    (false, why.chain([stays]).collect::<Vec<_>>().join(" \u{2014} "))
                }
                (None, Some(_)) if apart => (false, tr!("rules.stays-apart").into()),
                (None, Some(_)) if !self.welcomes(w) => (false, tr!("rules.cannot").into()),
                (None, Some(said)) => (true, said),
                (None, None) if self.is_ignored(facts.as_ref()) => (false, tr!("rules.is-ignored").into()),
                (None, None) if facts.as_ref().is_some_and(|f| f.passing) => (false, tr!("rules.fixed").into()),
                (None, None) => (false, tr!("rules.no-rule").into()),
            };
            Tried { win: w, facts, moves, why }
        })
        .collect()
    }

    fn is_ignored(&self, f: Option<&Facts>) -> bool {
        f.is_some_and(|f| self.auto.rules.iter().any(|r| r.on && r.action == Wish::Ignore && r.fits(f)))
    }

    fn facts(w: Win) -> Option<Facts> {
        let id = identity::app_of(w)?;
        Some(Facts { id, fullscreen: w.fullscreen(), passing: !w.resizable() && !w.zoomed(), title: w.title() })
    }

    /// The rule for this window, if it may be moved at all.
    fn rule_for(&self, w: Win) -> Option<Rule> {
        if self.group_of(w).is_some() || !w.is_application() || !self.welcomes(w) || w.hung() {
            return None;
        }
        rules::decide(&self.auto.rules, &Self::facts(w)?).map(|v| v.rule.clone())
    }

    /// False if no rule is about this window.
    fn apply_rule(&mut self, w: Win) -> bool {
        let Some(rule) = self.rule_for(w) else { return false };
        self.obey_rule(w, &rule);
        true
    }

    fn obey_rule(&mut self, w: Win, rule: &Rule) {
        self.layout = Layout::read();
        let here = self.here();
        let to = if rule.space.is_empty() { Some(Destination::Known(here)) } else { self.space_of_rule(rule) };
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
                self.explain(w, rule);
                if to != Destination::Known(here) {
                    self.bring(w, here, to, Then::Alone);
                }
            }
            Wish::Group(name) => self.join_by_rule(w, name, to, rule),
        }
    }

    fn explain(&mut self, w: Win, rule: &Rule) {
        let name = if rule.name.is_empty() { rule.sentence() } else { rule.name.clone() };
        self.auto.why.insert(w, tr!("rules.placed-by", name = name));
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
                self.stack_by_rule(w, &rule.stack);
            } else {
                self.auto.to_name.insert(w, (String::new(), rule.stack.clone()));
                self.bring(w, here, to, Then::Group(gid));
            }
            return;
        }
        // The group does not exist yet: it takes two windows, and the first one waits for the second where the rule sends
        // it.
        if to != Destination::Known(here) {
            self.explain(w, rule);
            let Destination::Known(space) = to else { return self.bring(w, here, to, Then::Alone) };
            self.auto.to_name.insert(w, (name.to_owned(), rule.stack.clone()));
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
            // In the order they came.
            self.stack_partner(host);
            self.stack_by_rule(w, &rule.stack);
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
        let host = self.partner(w, &name, near);
        if host.is_none() {
            self.auto.to_name.remove(&w);
        }
        let then = host.map_or(Then::Alone, Then::With);
        self.bring(w, self.here(), Destination::Known(space), then);
    }

    /// A window has arrived where a rule sent it.
    pub(super) fn named_by_rule(&mut self, w: Win) {
        if let Some((name, stack)) = self.auto.to_name.remove(&w)
            && let Some(g) = self.group_of(w)
        {
            if !name.is_empty() {
                self.set_name(g, &name);
                // The one that was waiting there.
                let host = self.groups[g].tabs.items().iter().copied().find(|o| *o != w);
                host.into_iter().for_each(|h| self.stack_partner(h));
            }
            self.stack_by_rule(w, &stack);
        }
    }

    /// The window that waited for the group goes in the stack of its own rule.
    fn stack_partner(&mut self, w: Win) {
        let stack = Self::facts(w).and_then(|f| rules::decide(&self.auto.rules, &f).map(|v| v.rule.stack.clone()));
        self.stack_by_rule(w, &stack.unwrap_or_default());
    }

    /// Puts a tab that a rule has just placed in the stack of this name, made if it is not there. A folded stack stays so.
    fn stack_by_rule(&mut self, w: Win, name: &str) {
        let Some(g) = self.group_of(w).filter(|_| !name.is_empty()) else { return };
        let tabs = &self.groups[g].tabs;
        match tabs.stacks().iter().find(|s| s.name.eq_ignore_ascii_case(name)).map(|s| s.id) {
            Some(id) => self.change_stacks(g, |tabs| _ = tabs.put_in(&[w], id)),
            None => {
                self.stack_up(g, &[w]);
                if let Some(id) = self.groups[g].tabs.stack_of(w).map(|s| s.id) {
                    self.name_stack(g, id, name);
                }
            }
        }
    }

    /// Adds the rules that a workspace carries. They stay off: the user switches them on.
    pub(super) fn add_rules(&mut self, new: Vec<Rule>) {
        self.change_rules(|all| {
            for r in new {
                let same = |x: &Rule| *x == Rule { on: x.on, ..r.clone() };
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
            let _ = writeln!(
                s,
                "rules {} paused={} due={} late={}",
                self.auto.rules.len(),
                self.auto.paused,
                self.auto.due.len(),
                self.auto.late.len()
            );
        }
        for (w, why) in &self.auto.why {
            let _ = writeln!(s, "why {} {why}", w.0);
        }
    }
}
