//! Workspace manager: the pages about automatic rules.

use super::*;
use crate::model::app_id::AppId;
use crate::model::rules::{self, Action as Wish, Rule};
use crate::platform::identity;
use manager::{Extra, Look, Sheet};
use overview::shown_name;
use pages::{Act, Page};

/// Rule being written.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Draft {
    /// Its place in the list, unless it is new.
    pub index: Option<usize>,
    pub rule: Rule,
    /// Kind of window of the chosen application, even when the rule accepts all of them.
    pub class: String,
}

/// Change to the rule being written, or to the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    App(AppId),
    OnlyClass(bool),
    Wish(Wish),
    Space(String),
    Create(bool),
    Keep,
    Remove,
    On(usize, bool),
    /// Before the previous one.
    Up(usize),
    Pause(bool),
}

impl App {
    pub(super) fn rules_page(&self, s: &mut Sheet<'_>) {
        s.title = "Automatic rules".into();
        s.detail = "They apply once, to windows that have just opened.".into();
        let all = &self.auto.rules;
        if all.is_empty() {
            s.gap(8);
            s.note("There is no rule: TabSpace never groups a window by itself.");
            s.note(
                "A rule can put the new windows of an application in a named group, open them on a Space, or keep an \
                 application out of all the others. Full screen windows and dialog boxes are always left alone.",
            );
        } else {
            let text = "Pause all the rules until TabSpace restarts";
            s.toggle(self.auto.paused, text, "", Act::Rule(Change::Pause(!self.auto.paused)));
            s.gap(4);
        }
        for (i, r) in all.iter().enumerate() {
            let name = if r.name.is_empty() { shown_name(&r.id.label()) } else { r.name.clone() };
            let mut after = vec![Extra::toggle(r.on, "On", Act::Rule(Change::On(i, !r.on)))];
            if i > 0 {
                after.push(Extra::symbol(false, "\u{e70e}", "Apply before the previous one", Act::Rule(Change::Up(i))));
            }
            let class = if r.id.class.is_empty() { String::new() } else { r.id.class.clone() };
            let draft = Draft { index: Some(i), rule: r.clone(), class };
            s.row("\u{e945}", &name, &r.sentence(), Some(Act::Show(Page::Rule(Box::new(draft)))), after);
            if let Some(o) = rules::conflict(all, i) {
                let at = all.iter().position(|x| std::ptr::eq(x, o)).unwrap_or(0);
                let which = if at < i { "above" } else { "below" };
                // A rule that leaves an application alone wins, wherever it is.
                let wins = r.action == Wish::Ignore || o.action != Wish::Ignore && i < at;
                if wins {
                    s.report(true, &format!("Wins over the rule {which}, about the same windows."));
                } else {
                    s.report(false, &format!("The rule {which} wins for the same windows."));
                }
            }
            if r.on && !r.space.is_empty() && !r.create && !self.has_space(&r.space) {
                s.report(
                    false,
                    &format!("There is no Space \u{201c}{}\u{201d} now: the windows stay where they open.", r.space),
                );
            }
        }
        if all.len() > 1 {
            s.note("The first rule that fits wins. A rule that leaves an application alone always wins.");
        }
        s.foot(Look::Main, "New rule\u{2026}", Act::Show(Page::Apps(Box::default())));
        s.foot(Look::Button, "Back", Act::Back);
    }

    fn has_space(&self, name: &str) -> bool {
        let l = self.layout.as_ref();
        l.is_some_and(|l| l.desktops().iter().any(|d| l.label(d.id).is_some_and(|n| n.eq_ignore_ascii_case(name))))
    }

    /// Applications that are open, to choose the one a rule is about.
    pub(super) fn apps_page(&self, d: &Draft, s: &mut Sheet<'_>) {
        s.title = "Which application?".into();
        s.detail = "Open it first if it is not in the list.".into();
        let mut seen: Vec<AppId> = Vec::new();
        for w in win::applications().into_iter().chain(self.groups.iter().flat_map(|g| g.tabs.items().to_vec())) {
            let Some(id) = identity::app_of(w).filter(|id| id.is_usable() && isolation::may_touch(w)) else { continue };
            let same = |o: &AppId| o.program.eq_ignore_ascii_case(&id.program) && o.model == id.model;
            if !seen.iter().any(same) {
                seen.push(id);
            }
        }
        seen.sort_by_cached_key(|id| id.label().to_lowercase());
        for id in seen {
            let symbol = if id.program == d.rule.id.program { "\u{e73e}" } else { "\u{e737}" };
            s.row(symbol, &shown_name(&id.label()), &id.program.clone(), Some(Act::Rule(Change::App(id))), Vec::new());
        }
        s.foot(Look::Button, "Back", Act::Back);
    }

    pub(super) fn rule_page(&self, d: &Draft, s: &mut Sheet<'_>) {
        let r = &d.rule;
        let app = shown_name(&r.id.label());
        s.title = if d.index.is_some() { "Edit a rule".into() } else { "New rule".into() };
        s.detail = if r.is_usable() { r.sentence() } else { "Say what it does.".into() };
        s.head("When a window opens in");
        s.row(
            "\u{e737}",
            &app,
            "Enter or click to choose another application",
            Some(Act::Show(Page::Apps(Box::new(d.clone())))),
            Vec::new(),
        );
        if !d.class.is_empty() {
            let only = !r.id.class.is_empty();
            let text = "Only for this kind of window";
            s.toggle(only, text, &format!("Class {}", d.class), Act::Rule(Change::OnlyClass(!only)));
        }
        s.head("Then");
        let group = if let Wish::Group(g) = &r.action { g.clone() } else { app };
        let grouped = matches!(r.action, Wish::Group(_));
        let wish = |w: Wish| Act::Rule(Change::Wish(w));
        s.toggle(grouped, "Put it in a group", "", wish(Wish::Group(group.clone())));
        s.toggle(r.action == Wish::Alone, "Leave it alone, on a Space", "", wish(Wish::Alone));
        s.toggle(
            r.action == Wish::Ignore,
            "Never touch this application",
            "Wins over the other rules.",
            wish(Wish::Ignore),
        );
        if grouped {
            s.head("Name of the group");
            s.row(
                "\u{e70f}",
                &group,
                "Enter or click to change it. The group is made with the second window.",
                Some(Act::GroupName),
                Vec::new(),
            );
        }
        if r.action != Wish::Ignore {
            s.head("On the Space");
            if grouped {
                s.toggle(r.space.is_empty(), "Where it opens", "", Act::Rule(Change::Space(String::new())));
            }
            let mut names: Vec<(String, String)> = Vec::new();
            for x in self.layout.iter().flat_map(Layout::desktops) {
                let label = self.layout.as_ref().and_then(|l| l.label(x.id)).unwrap_or_default();
                names.push((self.space_label(x.id), label));
            }
            if !r.space.is_empty() && !self.has_space(&r.space) {
                names.push((format!("{} (missing)", r.space), r.space.clone()));
            }
            for (shown, name) in names {
                let on = r.space.eq_ignore_ascii_case(&name);
                s.toggle(on, &shown, "", Act::Rule(Change::Space(name)));
            }
            if !r.space.is_empty() {
                let text = "Create this Space if it is missing";
                s.toggle(r.create, text, "", Act::Rule(Change::Create(!r.create)));
            }
        }
        if r.is_usable() {
            s.foot(Look::Main, "Save the rule", Act::Rule(Change::Keep));
        }
        s.foot(Look::Button, "Back", Act::Back);
        if d.index.is_some() {
            s.foot(Look::Button, "Delete", Act::Rule(Change::Remove));
        }
    }

    pub(super) fn change_rule(&mut self, change: Change) {
        let draft = match self.manager.as_ref().map(|m| &m.page) {
            Some(Page::Rule(d) | Page::Apps(d)) => (**d).clone(),
            _ => Draft::default(),
        };
        let Draft { index, mut rule, mut class } = draft;
        match change {
            Change::Pause(on) => return self.pause_rules(on),
            Change::On(i, on) => {
                return self.change_rules(|all| all.iter_mut().skip(i).take(1).for_each(|r| r.on = on));
            }
            Change::Up(i) => return self.change_rules(|all| all.swap(i, i.saturating_sub(1))),
            Change::Keep => {
                // Written by the user in front of us: it is meant to work.
                let new = index.is_none();
                self.change_rules(|all| match index.and_then(|i| all.get_mut(i)) {
                    Some(r) => *r = rule,
                    None => all.push(Rule { on: new, ..rule }),
                });
                return self.turn_to(Page::Rules);
            }
            Change::Remove => {
                if let Some(i) = index {
                    self.change_rules(|all| drop(all.remove(i)));
                }
                return self.turn_to(Page::Rules);
            }
            Change::App(id) => {
                let fresh = rule.id.program.is_empty();
                class.clone_from(&id.class);
                rule.id = AppId { class: String::new(), ..id };
                if fresh {
                    rule.action = Wish::Group(shown_name(&rule.id.label()));
                }
                return self.turn_to(Page::Rule(Box::new(Draft { index, rule, class })));
            }
            Change::OnlyClass(on) => rule.id.class = if on { class.clone() } else { String::new() },
            Change::Wish(w) => {
                if w == Wish::Alone && rule.space.is_empty() {
                    rule.space = self.layout.as_ref().and_then(|l| l.label(l.current())).unwrap_or_default();
                }
                rule.action = w;
            }
            Change::Space(name) => rule.space = name,
            Change::Create(on) => rule.create = on,
        }
        if let Some(m) = self.manager.as_mut() {
            m.page = Page::Rule(Box::new(Draft { index, rule, class }));
        }
        self.refresh_manager();
    }
}
