//! Automatic grouping rules: what to do with a window that has just opened.
//!
//! There is none until the user makes one. A decision depends only on the rules and on what is known of the window. The
//! order is simple: a rule that says to leave a window alone always wins, then the first rule of the list that fits.

use crate::model::app_id::AppId;
use crate::model::condition::{self, Condition, Kind, Subject};
use crate::model::session::clean_name;
use std::fmt::Write as _;

const HEADER: &str = "tabspace-rules 1";
/// Header once a rule has conditions or a stack. A version that does not know them would apply the rule to every window of the
/// application: it leaves such a file as it is instead.
const LATER: &str = "tabspace-rules 2";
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
    /// What it applies to. An empty identifier or class accepts any, and so does an empty program if there are conditions.
    pub id: AppId,
    pub conditions: Vec<Condition>,
    /// One condition is enough. Otherwise all of them must hold.
    pub any: bool,
    pub action: Action,
    /// Name of the Space where the window goes. Empty: where it opened.
    pub space: String,
    /// Allows TabSpace to create that Space.
    pub create: bool,
    /// Name of the stack of that group where the tab goes. Empty: in none.
    pub stack: String,
}

/// What is known of a window that opens.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Facts {
    pub id: AppId,
    pub fullscreen: bool,
    /// Dialog box, or window that cannot be resized: it would not stay.
    pub passing: bool,
    /// Never written anywhere.
    pub title: String,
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
        let about = if self.is_about_all() { !self.conditions.is_empty() } else { self.id.is_usable() };
        about
            && self.conditions.iter().all(Condition::is_usable)
            && match &self.action {
                Action::Group(name) => !name.is_empty(),
                Action::Ignore => true,
                Action::Alone => !self.space.is_empty(),
            }
    }

    /// True if it says nothing of the application: its conditions alone choose the windows.
    pub fn is_about_all(&self) -> bool {
        self.id == AppId::default()
    }

    /// True if its answer can change with the title.
    pub fn reads_titles(&self) -> bool {
        self.conditions.iter().any(|c| c.subject == Subject::Title)
    }

    /// A window that cannot be resized is taken only by a rule made for that.
    fn wants_fixed(&self) -> bool {
        let fixed = condition::word(&Kind::ALL, Kind::Fixed);
        self.conditions.iter().any(|c| c.subject == Subject::Kind && !c.not && c.text == fixed)
    }

    /// Whether it is about this window.
    pub fn fits(&self, w: &Facts) -> bool {
        let mut each = self.conditions.iter().map(|c| c.holds(w));
        self.is_usable()
            && !w.fullscreen
            && (!w.passing || self.wants_fixed())
            && self.accepts(&w.id)
            && (self.conditions.is_empty() || if self.any { each.any(|c| c) } else { each.all(|c| c) })
    }

    fn accepts(&self, id: &AppId) -> bool {
        if self.is_about_all() {
            return true;
        }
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
        let space = &self.space;
        let app = if self.is_about_all() { tr!("rules.all-applications").to_owned() } else { self.id.label() };
        let mut said = match &self.action {
            Action::Group(g) if space.is_empty() => tr!("rules.sentence.group", application = app, group = g),
            Action::Group(g) => tr!("rules.sentence.group-on", application = app, group = g, space = space),
            Action::Ignore if self.is_about_all() => tr!("rules.sentence.ignore-all").to_owned(),
            Action::Ignore => tr!("rules.sentence.ignore", application = app),
            Action::Alone if space.is_empty() => tr!("rules.sentence.alone", application = app),
            Action::Alone => tr!("rules.sentence.alone-on", application = app, space = space),
        };
        if !self.stack.is_empty() && matches!(self.action, Action::Group(_)) {
            said = tr!("rules.sentence.stack", sentence = said, stack = self.stack);
        }
        let all: Vec<String> = self.conditions.iter().map(Condition::sentence).collect();
        if let Some((first, rest)) = all.split_first() {
            let join = |one: String, next: &String| {
                if self.any {
                    tr!("rules.or", one = one, next = next)
                } else {
                    tr!("rules.and", one = one, next = next)
                }
            };
            said = tr!("rules.sentence.if", sentence = said, conditions = rest.iter().fold(first.clone(), join));
        }
        said
    }

    pub(super) fn to_lines(&self) -> String {
        let mut s = format!("name = {}\non = {}\n", clean_name(&self.name), yes(self.on));
        // An empty program would be read as a damaged rule by the versions before.
        if !self.is_about_all() {
            s += &self.id.to_lines();
        }
        for c in &self.conditions {
            let _ = writeln!(s, "when = {c}");
        }
        if self.any && self.conditions.len() > 1 {
            s += "match = any\n";
        }
        match &self.action {
            Action::Group(g) => drop(writeln!(s, "action = group\ngroup = {}", clean_name(g))),
            Action::Ignore => s += "action = ignore\n",
            Action::Alone => s += "action = alone\n",
        }
        if !self.space.is_empty() {
            let _ = writeln!(s, "space = {}\ncreate-space = {}", clean_name(&self.space), yes(self.create));
        }
        if !self.stack.is_empty() {
            let _ = writeln!(s, "stack = {}", clean_name(&self.stack));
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
            "stack" => self.stack = clean_name(value),
            "match" => self.any = value == "any",
            // Beyond the limit, the rule is not usable: it would apply to more windows than it says.
            "when" if self.conditions.len() < condition::MOST => self.conditions.push(Condition::read(value)),
            "when" => self.conditions[0].text.clear(),
            _ => self.id.read(key, value),
        }
    }
}

/// The rule that applies to a window, if any.
pub fn decide<'a>(rules: &'a [Rule], w: &Facts) -> Option<Verdict<'a>> {
    let fits = |r: &&Rule| r.on && r.fits(w);
    let left_alone = rules.iter().filter(fits).any(|r| r.action == Action::Ignore);
    if left_alone {
        return None;
    }
    rules.iter().enumerate().find(|(_, r)| fits(r)).map(|(index, rule)| Verdict { rule, index })
}

/// True if every window that `b` is about is one that `a` is about, as far as can be told without trying.
fn covers(a: &Rule, b: &Rule) -> bool {
    (a.is_about_all() || !b.is_about_all() && a.accepts(&b.id))
        && (a.conditions.is_empty() || a.conditions == b.conditions && a.any == b.any)
}

/// Another active rule about the same windows, which this one hides or which hides this one. A rule with conditions before a
/// wider one is no conflict: that is how an exception is written.
pub fn conflict(rules: &[Rule], index: usize) -> Option<&Rule> {
    let me = rules.get(index).filter(|r| r.on)?;
    let clash = |&(i, o): &(usize, &Rule)| {
        let hides = |(a, x): (usize, &Rule), (b, y): (usize, &Rule)| {
            covers(x, y) && if x.action == Action::Ignore { true } else { y.action != Action::Ignore && a < b }
        };
        let plain = o.conditions.is_empty() && me.conditions.is_empty() && (covers(o, me) || covers(me, o));
        let same = (&o.action, &o.space, &o.stack) == (&me.action, &me.space, &me.stack);
        o.on && !same && (plain || hides((i, o), (index, me)) || hides((index, me), (i, o)))
    };
    let others = rules.iter().enumerate().filter(|(i, _)| *i != index);
    let first = others.clone().find(|o| clash(o) && o.1.action == Action::Ignore);
    first.or_else(|| others.clone().find(clash)).map(|o| o.1)
}

pub fn to_text(rules: &[Rule]) -> String {
    let all: Vec<String> = rules.iter().map(|r| format!("\n[rule]\n{}", r.to_lines())).collect();
    let later = rules.iter().any(|r| !r.conditions.is_empty() || !r.stack.is_empty());
    format!("{}\n{}", if later { LATER } else { HEADER }, all.concat())
}

/// True if [`parse`] understands this text. Another one may come from a later version: it must not be written over.
pub fn is_known(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').lines().next().is_some_and(|l| [HEADER, LATER].contains(&l.trim()))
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

    fn when(r: Rule, lines: &[&str]) -> Rule {
        Rule { conditions: lines.iter().map(|l| Condition::read(l)).collect(), ..r }
    }

    #[test]
    fn conditions_narrow_a_rule_or_stand_alone() {
        let titled = |program: &str, title: &str| Facts { title: title.into(), ..facts(program) };
        let both = when(rule("a.exe", group("One")), &["title contains invoice", "title contains 2026"]);
        let one = Rule { any: true, ..both.clone() };
        let fits = |r: &Rule, title: &str| r.fits(&titled("a.exe", title));
        assert!(fits(&both, "Invoice 2026") && !fits(&both, "Invoice") && fits(&one, "Invoice") && !fits(&one, "Else"));
        assert!(!one.fits(&titled("b.exe", "Invoice 2026")), "another application");
        // Two programs, without naming an application.
        let free = Rule { any: true, id: AppId::default(), ..when(both, &["program is a.exe", "program is b.exe"]) };
        assert!(free.is_usable() && free.fits(&facts("B.EXE")) && !free.fits(&facts("c.exe")));
        assert!(!Rule { conditions: Vec::new(), ..free.clone() }.is_usable(), "it would take every window");
        // The exception first, then the rest.
        let rules = [when(rule("a.exe", group("Money")), &["title contains invoice"]), rule("a.exe", group("All"))];
        assert_eq!(decide(&rules, &titled("a.exe", "My invoice")).map(|v| v.index), Some(0));
        assert_eq!(decide(&rules, &titled("a.exe", "Else")).map(|v| v.index), Some(1));
        assert!(conflict(&rules, 0).is_none() && conflict(&rules, 1).is_none());
        let hidden = [rules[1].clone(), rules[0].clone()];
        assert!(conflict(&hidden, 0).is_some() && conflict(&hidden, 1).is_some(), "the second one never applies");
    }

    #[test]
    fn fixed_windows_are_taken_only_on_demand() {
        let fixed = Facts { passing: true, ..facts("a.exe") };
        let r = when(rule("a.exe", group("One")), &["kind fixed"]);
        assert!(r.fits(&fixed) && !r.fits(&facts("a.exe")));
        assert!(!r.fits(&Facts { fullscreen: true, ..fixed.clone() }));
        assert!(!when(rule("a.exe", group("One")), &["not kind web"]).fits(&fixed));
    }

    #[test]
    fn conditions_are_kept_and_never_lost_by_half() {
        let mut r = when(rule("a.exe", group("One")), &["title contains = 5", "not kind web"]);
        r.any = true;
        r.stack = "Invoices".into();
        let free = Rule { id: AppId::default(), ..when(rule("", Action::Ignore), &["class is Main"]) };
        let text = to_text(&[r.clone(), free.clone()]);
        assert!(text.starts_with("tabspace-rules 2\n") && is_known(&text));
        assert_eq!(parse(&text), [r.clone(), free]);
        assert!(to_text(&[rule("a.exe", group("One"))]).starts_with("tabspace-rules 1\n"), "as before without them");
        for damaged in
            [text.replace("title contains", "title resembles"), text.replace("when = not kind web", "when =")]
        {
            assert!(parse(&damaged).iter().all(|x| x.id.program.is_empty()), "wider than it was: {damaged}");
        }
        let many = text.replace("when = not kind web", &"when = title is x\n".repeat(condition::MOST));
        assert_eq!(parse(&many).len(), 1, "too many conditions");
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
