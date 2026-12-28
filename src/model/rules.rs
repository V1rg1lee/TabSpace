//! Automatic grouping rules: what to do with a window that has just opened.
//!
//! There is none until the user makes one. A decision depends only on the rules and on what is known of the window, never
//! on its title. The order is simple: a rule that says to leave a window alone always wins, then the first rule of the list
//! that fits.

use crate::model::app_id::AppId;
use crate::model::session::clean_name;
use std::fmt::Write as _;

const HEADER: &str = "tabspace-rules 1";
/// Beyond this, nobody could tell which one applies.
pub const MAX: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Action {
    /// Joins the group of this name, or forms it with the next window that fits.
    Group(String),
    /// Stays alone: no rule touches it.
    #[default]
    Ignore,
    /// Goes to its Space, in no group.
    Alone,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Rule {
    pub name: String,
    pub on: bool,
    /// What it applies to. An empty identifier or class accepts any.
    pub id: AppId,
    pub action: Action,
    /// Name of the Space where the window goes. Empty: where it opened.
    pub space: String,
    /// Allows TabSpace to create that Space.
    pub create: bool,
}

/// What is known of a window that opens.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Facts {
    pub id: AppId,
    pub fullscreen: bool,
    /// Dialog box, or window that cannot be resized: it would not stay.
    pub passing: bool,
}

/// What a rule wants, and which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict<'a> {
    pub rule: &'a Rule,
    pub index: usize,
}

const fn yes(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

impl Rule {
    pub fn is_usable(&self) -> bool {
        self.id.is_usable()
            && match &self.action {
                Action::Group(name) => !name.is_empty(),
                Action::Ignore => true,
                Action::Alone => !self.space.is_empty(),
            }
    }

    fn accepts(&self, id: &AppId) -> bool {
        let class = self.id.class.is_empty() || self.id.class == id.class;
        // Without an identifier, the rule is about the program, whatever Windows calls it.
        let same = if self.id.model.is_empty() {
            self.id.program.eq_ignore_ascii_case(&id.program)
        } else {
            self.id.fit(id).is_some() && !id.model.is_empty()
        };
        class && same
    }

    /// Says what the rule does, for the list and for the user who wonders.
    pub fn sentence(&self) -> String {
        let (app, space) = (self.id.label(), &self.space);
        match &self.action {
            Action::Group(g) if space.is_empty() => tr!("rules.sentence.group", application = app, group = g),
            Action::Group(g) => tr!("rules.sentence.group-on", application = app, group = g, space = space),
            Action::Ignore => tr!("rules.sentence.ignore", application = app),
            Action::Alone if space.is_empty() => tr!("rules.sentence.alone", application = app),
            Action::Alone => tr!("rules.sentence.alone-on", application = app, space = space),
        }
    }

    pub(super) fn to_lines(&self) -> String {
        let mut s = format!("name = {}\non = {}\n", clean_name(&self.name), yes(self.on));
        s += &self.id.to_lines();
        match &self.action {
            Action::Group(g) => drop(writeln!(s, "action = group\ngroup = {}", clean_name(g))),
            Action::Ignore => s += "action = ignore\n",
            Action::Alone => s += "action = alone\n",
        }
        if !self.space.is_empty() {
            let _ = writeln!(s, "space = {}\ncreate-space = {}", clean_name(&self.space), yes(self.create));
        }
        s
    }

    pub(super) fn read(&mut self, key: &str, value: &str) {
        match key {
            "name" => self.name = clean_name(value),
            "on" => self.on = value == "yes",
            "action" => {
                self.action = match value {
                    "group" => Action::Group(String::new()),
                    "alone" => Action::Alone,
                    _ => Action::Ignore,
                }
            }
            "group" if matches!(self.action, Action::Group(_)) => self.action = Action::Group(clean_name(value)),
            "space" => self.space = clean_name(value),
            "create-space" => self.create = value == "yes",
            _ => self.id.read(key, value),
        }
    }
}

/// The rule that applies to a window, if any.
pub fn decide<'a>(rules: &'a [Rule], w: &Facts) -> Option<Verdict<'a>> {
    if w.fullscreen || w.passing {
        return None;
    }
    let fits = |r: &&Rule| r.on && r.is_usable() && r.accepts(&w.id);
    let left_alone = rules.iter().filter(fits).any(|r| r.action == Action::Ignore);
    if left_alone {
        return None;
    }
    rules.iter().enumerate().find(|(_, r)| fits(r)).map(|(index, rule)| Verdict { rule, index })
}

/// Another active rule about the same application, which this one hides or which hides this one.
pub fn conflict(rules: &[Rule], index: usize) -> Option<&Rule> {
    let me = rules.get(index).filter(|r| r.on)?;
    let clash = |o: &&Rule| {
        o.on && (o.accepts(&me.id) || me.accepts(&o.id)) && (&o.action, &o.space) != (&me.action, &me.space)
    };
    let others = rules.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, r)| r);
    others.clone().find(|o| clash(o) && o.action == Action::Ignore).or_else(|| others.clone().find(clash))
}

pub fn to_text(rules: &[Rule]) -> String {
    let all: Vec<String> = rules.iter().map(|r| format!("\n[rule]\n{}", r.to_lines())).collect();
    format!("{HEADER}\n{}", all.concat())
}

/// True if [`parse`] understands this text. Another one may come from a later version: it must not be written over.
pub fn is_known(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').lines().next().map(str::trim) == Some(HEADER)
}

/// Reads the rules back. A damaged rule loses only itself.
pub fn parse(text: &str) -> Vec<Rule> {
    if !is_known(text) {
        return Vec::new();
    }
    let lines = text.lines().skip(1);
    let mut out: Vec<Rule> = Vec::new();
    for line in lines.map(str::trim) {
        if line == "[rule]" {
            out.push(Rule::default());
        } else if let (Some(r), Some((key, value))) = (out.last_mut(), line.split_once('=')) {
            r.read(key.trim(), value.trim());
        }
    }
    out.retain(Rule::is_usable);
    out.truncate(MAX);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(program: &str, model: &str) -> AppId {
        AppId { program: program.into(), model: model.into(), class: "Main".into() }
    }
    fn rule(program: &str, action: Action) -> Rule {
        let id = AppId { program: program.into(), ..AppId::default() };
        Rule { name: "R".into(), on: true, id, action, ..Rule::default() }
    }
    fn facts(program: &str) -> Facts {
        Facts { id: id(program, ""), ..Facts::default() }
    }
    fn group(name: &str) -> Action {
        Action::Group(name.into())
    }

    #[test]
    fn nothing_happens_without_an_active_rule() {
        assert_eq!(decide(&[], &facts("a.exe")), None);
        let mut r = rule("a.exe", group("Web"));
        assert!(decide(std::slice::from_ref(&r), &facts("A.EXE")).is_some());
        r.on = false;
        assert_eq!(decide(&[r], &facts("a.exe")), None);
    }

    #[test]
    fn the_first_rule_wins_unless_one_says_to_leave_the_window_alone() {
        let rules = [rule("a.exe", group("One")), rule("a.exe", group("Two")), rule("b.exe", group("Two"))];
        assert_eq!(decide(&rules, &facts("a.exe")).map(|v| v.index), Some(0));
        assert_eq!(decide(&rules, &facts("b.exe")).map(|v| v.index), Some(2));
        let mut with = rules.to_vec();
        with.push(rule("a.exe", Action::Ignore));
        assert_eq!(decide(&with, &facts("a.exe")), None, "the last one, and yet it wins");
        assert!(decide(&with, &facts("b.exe")).is_some());
    }

    #[test]
    fn full_screen_and_passing_windows_are_never_taken() {
        let rules = [rule("a.exe", group("One"))];
        assert_eq!(decide(&rules, &Facts { fullscreen: true, ..facts("a.exe") }), None);
        assert_eq!(decide(&rules, &Facts { passing: true, ..facts("a.exe") }), None);
    }

    #[test]
    fn a_rule_can_be_about_one_application_of_a_program_or_one_kind_of_window() {
        let mut r = rule("msedge.exe", group("Web"));
        r.id.model = "MSEdge".into();
        let of = |model: &str| Facts { id: id("msedge.exe", model), ..Facts::default() };
        assert!(decide(std::slice::from_ref(&r), &of("MSEdge")).is_some());
        assert_eq!(decide(std::slice::from_ref(&r), &of("MSEdge.App.Calendar")), None);
        assert_eq!(decide(std::slice::from_ref(&r), &of("")), None, "a doubt changes nothing");
        r.id.class = "Other".into();
        assert_eq!(decide(&[r], &of("MSEdge")), None);
    }

    #[test]
    fn conflicts_are_told() {
        let rules = [rule("a.exe", group("One")), rule("a.exe", group("Two")), rule("b.exe", Action::Ignore)];
        assert!(conflict(&rules, 0).is_some() && conflict(&rules, 1).is_some());
        assert_eq!(conflict(&rules, 2), None);
        assert_eq!(conflict(&[rule("a.exe", group("One")), rule("A.exe", group("One"))], 0), None, "they agree");
    }

    #[test]
    fn text_round_trip_and_damage() {
        let mut a = rule("a.exe", group("Code = life"));
        a.space = "Work".into();
        a.create = true;
        let all = vec![a, rule("b.exe", Action::Ignore), Rule { space: "Chat".into(), ..rule("c.exe", Action::Alone) }];
        let text = to_text(&all);
        assert_eq!(parse(&text), all);
        for cut in (0..text.len()).filter(|&i| text.is_char_boundary(i)) {
            assert!(parse(&text[..cut]).len() <= 3);
        }
        assert!(parse("something else\n[rule]\nprogram = a.exe\n").is_empty());
        let nameless = "tabspace-rules 1\n[rule]\non = yes\nprogram = a.exe\naction = group\n";
        assert!(parse(nameless).is_empty(), "a group without a name");
    }
}
