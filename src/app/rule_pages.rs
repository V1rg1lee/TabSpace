//! Workspace manager: the pages about automatic rules.

#![forbid(unsafe_code)]

use super::*;
use crate::model::app_id::AppId;
use crate::model::condition::{self, Condition, Kind, Subject, Test};
use crate::model::rules::{self, Action as Wish, Rule};
use crate::model::text;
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
    /// Condition being written, and its place among the others. A new one has the place after the last.
    pub condition: Option<(usize, Condition)>,
}

/// Windows named in the preview of a rule, at most.
const SHOWN: usize = 6;

/// Change to the rule being written, or to the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    App(AppId),
    /// About every application: the conditions choose.
    AnyApp,
    OnlyClass(bool),
    /// Writes this condition, or a new one.
    Edit(usize),
    Subject(Subject),
    Test(Test),
    Not(bool),
    Text(String),
    KeepCondition,
    RemoveCondition(usize),
    /// One condition is enough.
    Any(bool),
    Stack(String),
    Wish(Wish),
    Space(String),
    Create(bool),
    Keep,
    Remove,
    On(usize, bool),
    /// Before the previous one.
    Up(usize),
    Pause(bool),
    /// On the windows that are open.
    ApplyNow,
}

/// What a rule is about, as a short name.
fn about(r: &Rule) -> String {
    if r.is_about_all() { tr!("rules.any-application").into() } else { shown_name(&r.id.label()) }
}

impl App {
    pub(super) fn rules_page(&self, s: &mut Sheet<'_>) {
        s.title = tr!("rules.title").into();
        s.detail = tr!("rules.detail").into();
        let all = &self.auto.rules;
        if all.is_empty() {
            s.gap(8);
            s.note(tr!("rules.none"));
            s.note(tr!("rules.none.note"));
        } else {
            let text = tr!("rules.pause");
            s.toggle(self.auto.paused, text, "", Act::Rule(Change::Pause(!self.auto.paused)));
            s.gap(4);
        }
        for (i, r) in all.iter().enumerate() {
            let name = if r.name.is_empty() { about(r) } else { r.name.clone() };
            let mut after = vec![Extra::toggle(r.on, tr!("rules.on"), Act::Rule(Change::On(i, !r.on)))];
            if i > 0 {
                after.push(Extra::symbol(false, "\u{e70e}", tr!("rules.before"), Act::Rule(Change::Up(i))));
            }
            let class = if r.id.class.is_empty() { String::new() } else { r.id.class.clone() };
            let draft = Draft { index: Some(i), rule: r.clone(), class, condition: None };
            s.row("\u{e945}", &name, &r.sentence(), Some(Act::Show(Page::Rule(Box::new(draft)))), after);
            if let Some(o) = rules::conflict(all, i) {
                let at = all.iter().position(|x| std::ptr::eq(x, o)).unwrap_or(0);
                // A rule that leaves an application alone wins, wherever it is.
                let wins = r.action == Wish::Ignore || o.action != Wish::Ignore && i < at;
                if wins {
                    s.report(true, if at < i { tr!("rules.wins-above") } else { tr!("rules.wins-below") });
                } else {
                    s.report(false, if at < i { tr!("rules.loses-above") } else { tr!("rules.loses-below") });
                }
            }
            if r.on && !r.space.is_empty() && !r.create && !self.has_space(&r.space) {
                s.report(false, &ui_tr!("rules.no-space", space = r.space));
            }
        }
        if all.len() > 1 {
            s.note(tr!("rules.first-wins"));
        }
        s.foot(Look::Main, tr!("rules.new-dots"), Act::Show(Page::Apps(Box::default())));
        if !all.is_empty() {
            s.foot(Look::Button, tr!("rules.try"), Act::Show(Page::Tried));
        }
        s.foot(Look::Button, tr!("common.close"), Act::Close);
    }

    fn has_space(&self, name: &str) -> bool {
        let l = self.layout.as_ref();
        l.is_some_and(|l| l.desktops().iter().any(|d| l.label(d.id).is_some_and(|n| n.eq_ignore_ascii_case(name))))
    }

    /// Applications that are open, to choose the one a rule is about.
    pub(super) fn apps_page(&self, d: &Draft, s: &mut Sheet<'_>) {
        s.title = tr!("rules.which-application").into();
        s.detail = tr!("rules.open-first").into();
        let mut seen: Vec<AppId> = Vec::new();
        for w in win::applications().into_iter().chain(self.groups.iter().flat_map(|g| g.tabs.items().to_vec())) {
            let Some(id) = identity::app_of(w).filter(|id| id.is_usable() && isolation::may_touch(w)) else { continue };
            let same = |o: &AppId| o.program.eq_ignore_ascii_case(&id.program) && o.model == id.model;
            if !seen.iter().any(same) {
                seen.push(id);
            }
        }
        seen.sort_by_cached_key(|id| id.label().to_lowercase());
        s.row(
            if d.rule.is_about_all() && d.rule != Rule::default() { "\u{e73e}" } else { "\u{e71d}" },
            tr!("rules.any-application"),
            tr!("rules.any-application.detail"),
            Some(Act::Rule(Change::AnyApp)),
            Vec::new(),
        );
        for id in seen {
            let symbol = if id.program == d.rule.id.program { "\u{e73e}" } else { "\u{e737}" };
            s.row(symbol, &shown_name(&id.label()), &id.program.clone(), Some(Act::Rule(Change::App(id))), Vec::new());
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    pub(super) fn rule_page(&self, d: &Draft, s: &mut Sheet<'_>) {
        let r = &d.rule;
        let app = about(r);
        s.title = if d.index.is_some() { tr!("rules.edit").into() } else { tr!("rules.new").into() };
        s.detail = if r.is_usable() { r.sentence() } else { tr!("rules.say").into() };
        s.head(tr!("rules.when"));
        s.row(
            "\u{e737}",
            &app,
            tr!("rules.choose-application"),
            Some(Act::Show(Page::Apps(Box::new(d.clone())))),
            Vec::new(),
        );
        if !d.class.is_empty() {
            let only = !r.id.class.is_empty();
            let text = tr!("rules.only-class");
            s.toggle(only, text, &ui_tr!("rules.class", name = d.class), Act::Rule(Change::OnlyClass(!only)));
        }
        for (i, c) in r.conditions.iter().enumerate() {
            let after = vec![Extra::symbol(
                false,
                "\u{e711}",
                tr!("rules.condition.remove"),
                Act::Rule(Change::RemoveCondition(i)),
            )];
            s.row("\u{e71c}", &bidi::name(&c.sentence()), "", Some(Act::Rule(Change::Edit(i))), after);
        }
        if r.conditions.len() > 1 {
            s.toggle(!r.any, tr!("rules.match.all"), "", Act::Rule(Change::Any(false)));
            s.toggle(r.any, tr!("rules.match.any"), "", Act::Rule(Change::Any(true)));
        }
        if r.conditions.len() < condition::MOST {
            let add = Act::Rule(Change::Edit(r.conditions.len()));
            s.row("\u{e710}", tr!("rules.condition.add"), tr!("rules.condition.add.detail"), Some(add), Vec::new());
        }
        s.head(tr!("rules.then"));
        let group = match &r.action {
            Wish::Group(g) => g.clone(),
            _ if r.is_about_all() => tr!("rules.new-group").to_owned(),
            _ => app,
        };
        let grouped = matches!(r.action, Wish::Group(_));
        let wish = |w: Wish| Act::Rule(Change::Wish(w));
        s.toggle(grouped, tr!("rules.action.group"), "", wish(Wish::Group(group.clone())));
        s.toggle(r.action == Wish::Alone, tr!("rules.action.alone"), "", wish(Wish::Alone));
        s.toggle(
            r.action == Wish::Ignore,
            tr!("rules.action.ignore"),
            tr!("rules.action.ignore.detail"),
            wish(Wish::Ignore),
        );
        if grouped {
            s.head(tr!("rules.group-name"));
            s.row("\u{e70f}", &group, tr!("rules.group-name.detail"), Some(Act::GroupName), Vec::new());
            let on = !r.stack.is_empty();
            let stack = if on { String::new() } else { about(r).chars().take(40).collect() };
            s.toggle(on, tr!("rules.in-stack"), tr!("rules.in-stack.detail"), Act::Rule(Change::Stack(stack)));
            if on {
                s.row("\u{e70f}", &r.stack, tr!("rules.stack-name.detail"), Some(Act::StackName), Vec::new());
            }
        }
        if r.action != Wish::Ignore {
            s.head(tr!("rules.on-space"));
            if grouped {
                s.toggle(r.space.is_empty(), tr!("rules.where-it-opens"), "", Act::Rule(Change::Space(String::new())));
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
                let text = tr!("rules.create-space");
                s.toggle(r.create, text, "", Act::Rule(Change::Create(!r.create)));
            }
        }
        if r.is_usable() {
            s.head(tr!("rules.fits-now"));
            self.fitting(r, s);
            s.foot(Look::Main, tr!("rules.save"), Act::Rule(Change::Keep));
        } else if r.is_about_all() {
            s.report(false, tr!("rules.needs-condition"));
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
        if d.index.is_some() {
            s.foot(Look::Button, tr!("rules.delete"), Act::Rule(Change::Remove));
        }
    }

    /// Open windows that this rule is about, whatever the others say. Their titles are shown, never written down.
    fn fitting(&self, r: &Rule, s: &mut Sheet<'_>) {
        let all: Vec<String> = self
            .tried()
            .into_iter()
            .filter(|t| t.facts.as_ref().is_some_and(|f| r.fits(f)))
            .map(|t| format!("{} \u{2014} {}", about(&Rule { id: t.id(), ..Rule::default() }), t.title()))
            .collect();
        if all.is_empty() {
            return s.note(tr!("rules.fits-none"));
        }
        for line in all.iter().take(SHOWN) {
            s.report(true, &bidi::name(line));
        }
        if all.len() > SHOWN {
            s.note(&ui_trn!("rules.fits-more", all.len() - SHOWN));
        }
    }

    /// What the rules say of every open window, and why.
    pub(super) fn tried_page(&self, s: &mut Sheet<'_>) {
        s.title = tr!("rules.try.title").into();
        s.detail = tr!("rules.try.detail").into();
        let all = self.tried();
        if all.is_empty() {
            s.note(tr!("mission-control.nothing-open"));
        }
        for t in &all {
            let symbol = if t.moves { "\u{e73e}" } else { "\u{e737}" };
            s.row(symbol, &bidi::name(&t.title()), &bidi::name(&t.why), None, Vec::new());
        }
        if all.iter().any(|t| t.moves) {
            s.foot(Look::Main, tr!("rules.apply-now"), Act::Rule(Change::ApplyNow));
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    pub(super) fn when_page(d: &Draft, s: &mut Sheet<'_>) {
        let Some((i, c)) = &d.condition else { return };
        let new = *i >= d.rule.conditions.len();
        s.title = if new { tr!("rules.condition.new").into() } else { tr!("rules.condition.edit").into() };
        s.detail =
            if c.is_usable() { bidi::name(&c.sentence()).into_owned() } else { tr!("rules.condition.say").into() };
        s.head(tr!("rules.condition.about"));
        for (word, subject) in Subject::ALL {
            s.toggle(c.subject == subject, text::of("rules.subject", word), "", Act::Rule(Change::Subject(subject)));
        }
        if c.subject == Subject::Kind {
            s.head(tr!("rules.condition.kind"));
            for (word, _) in Kind::ALL {
                let about = if word == "fixed" { tr!("rules.kind.fixed.detail") } else { "" };
                s.toggle(c.text == word, text::of("rules.kind", word), about, Act::Rule(Change::Text(word.to_owned())));
            }
        } else {
            s.head(tr!("rules.condition.test"));
            for (word, test) in Test::ALL {
                s.toggle(c.test == test, text::of("rules.condition.test", word), "", Act::Rule(Change::Test(test)));
            }
            let (shown, hint) = match c.text.as_str() {
                "" => (tr!("rules.condition.text").to_owned(), tr!("rules.condition.text.detail")),
                text => (text.to_owned(), tr!("rules.condition.text.detail")),
            };
            s.row("\u{e70f}", &bidi::name(&shown), hint, Some(Act::ConditionText), Vec::new());
            if c.subject == Subject::Title {
                s.note(tr!("rules.condition.titles"));
            }
        }
        s.toggle(c.not, tr!("rules.condition.not"), "", Act::Rule(Change::Not(!c.not)));
        if c.is_usable() {
            s.foot(Look::Main, tr!("rules.condition.save"), Act::Rule(Change::KeepCondition));
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    pub(super) fn change_rule(&mut self, change: Change) {
        let draft = match self.manager.as_ref().map(|m| &m.page) {
            Some(Page::Rule(d) | Page::Apps(d) | Page::When(d)) => (**d).clone(),
            _ => Draft::default(),
        };
        let Draft { index, mut rule, mut class, mut condition } = draft;
        match change {
            Change::Pause(on) => return self.pause_rules(on),
            Change::ApplyNow => {
                self.close_manager();
                return self.apply_to_open();
            }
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
                let fresh = rule == Rule::default();
                class.clone_from(&id.class);
                rule.id = AppId { class: String::new(), ..id };
                if fresh {
                    rule.action = Wish::Group(shown_name(&rule.id.label()));
                }
                return self.turn_to(Page::Rule(Box::new(Draft { index, rule, class, condition: None })));
            }
            Change::AnyApp => {
                if rule == Rule::default() {
                    rule.action = Wish::Group(tr!("rules.new-group").into());
                }
                rule.id = AppId::default();
                return self.turn_to(Page::Rule(Box::new(Draft {
                    index,
                    rule,
                    class: String::new(),
                    condition: None,
                })));
            }
            Change::Edit(i) => {
                let c = rule.conditions.get(i).cloned().unwrap_or_default();
                return self.turn_to(Page::When(Box::new(Draft { index, rule, class, condition: Some((i, c)) })));
            }
            Change::KeepCondition => {
                if let Some((i, c)) = condition.filter(|c| c.1.is_usable()) {
                    match rule.conditions.get_mut(i) {
                        Some(old) => *old = c,
                        None => rule.conditions.push(c),
                    }
                }
                return self.turn_to(Page::Rule(Box::new(Draft { index, rule, class, condition: None })));
            }
            Change::RemoveCondition(i) => {
                if i < rule.conditions.len() {
                    rule.conditions.remove(i);
                }
            }
            Change::Subject(subject) => {
                if let Some((_, c)) = &mut condition {
                    // The word of a kind is no text for anything else.
                    if (c.subject == Subject::Kind) != (subject == Subject::Kind) {
                        c.text.clear();
                    }
                    c.subject = subject;
                }
            }
            Change::Test(test) => condition.iter_mut().for_each(|c| c.1.test = test),
            Change::Not(not) => condition.iter_mut().for_each(|c| c.1.not = not),
            Change::Text(text) => condition.iter_mut().for_each(|c| c.1.text.clone_from(&text)),
            Change::Any(any) => rule.any = any,
            Change::Stack(name) => rule.stack = name,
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
            let writing = matches!(m.page, Page::When(_));
            let draft = Box::new(Draft { index, rule, class, condition });
            m.page = if writing { Page::When(draft) } else { Page::Rule(draft) };
        }
        self.refresh_manager();
    }
}
