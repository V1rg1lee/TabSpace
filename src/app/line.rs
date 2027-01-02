//! Answers `tabspace-cli`: lists that change nothing, and commands, checked again as if they came from anyone.

#![forbid(unsafe_code)]

use super::*;
use crate::model::command::{Care, Takes};
use crate::model::line::{self, Cell, Code, List, Request, What};
use crate::model::text;
use crate::platform::ask;
use overview::shown_name;
use run::{Context, Outcome};

impl App {
    /// A program of the same user asked something. The answer goes before a menu opens: it would wait for the user.
    pub(super) fn asked(&mut self, text: &str, from: Win) -> Option<Menu> {
        if !ask::may_ask(from) {
            self.diary.note("a question from another user, or from no program of TabSpace, was refused");
            return None;
        }
        let words: Vec<String> = text.split(line::SPLIT).map(str::to_owned).collect();
        let (code, text, menu) = match line::parse(&words) {
            Ok(request) => {
                text::record(request.json);
                let answer = self.answered(&request);
                text::record(false);
                answer
            }
            Err(why) => (Code::Usage, why, None),
        };
        // What was done is on the disk before it is said to be done.
        scribe::SCRIBE.settle();
        ask::answer(from, code, &text);
        menu
    }

    fn answered(&mut self, r: &Request) -> (Code, String, Option<Menu>) {
        let (id, target, only) = match &r.what {
            What::Commands(of) => return (Code::Done, line::commands(*of, r.json), None),
            What::Help(id) => return (Code::Done, line::help(*id, r.json), None),
            What::Version | What::Usage | What::Languages | What::CheckLanguage(_) | What::NewLanguage(..) => {
                return (Code::Done, line::usage(), None);
            }
            What::List(list) => {
                self.sweep();
                self.layout = Layout::read();
                return (Code::Done, self.listed(*list, r), None);
            }
            What::Check(id, target) => (*id, target, true),
            What::Run(id, target) => (*id, target, false),
        };
        let said = |code, what: &str, text: &str, menu| {
            let text = if r.json { text::english_of(text) } else { text.to_owned() };
            (code, line::result(r.json, what, &text), menu)
        };
        if id.get().care == Care::Deliberate && !r.yes && !only {
            return said(Code::Unconfirmed, "unconfirmed", tr!("cli.unconfirmed"), None);
        }
        self.sweep();
        self.layout = Layout::read();
        let call = self.context_for(r).and_then(|ctx| {
            self.can(id, &ctx)?;
            let arg = target.as_ref().map(|t| self.named_target(id, t, &ctx)).transpose()?;
            Ok((Call { id, arg }, ctx))
        });
        if only {
            return match call {
                Ok(_) => said(Code::Done, "available", tr!("cli.available"), None),
                Err(why) => said(Code::Refused, "refused", &why, None),
            };
        }
        match call.and_then(|(call, ctx)| self.run(&call, &ctx, Source::Line)) {
            Ok(Outcome::Done) if matches!(id, Id::ActivateGroup | Id::ActivateTab) && self.front_group().is_none() => {
                // Windows lets a program do it only on behalf of the one in use.
                said(Code::Done, "done", tr!("cli.done-behind"), None)
            }
            Ok(Outcome::Done) => said(Code::Done, "done", tr!("cli.done"), None),
            Ok(Outcome::Started) => said(Code::Done, "started", tr!("cli.started"), None),
            Ok(Outcome::Ask(menu)) => said(Code::Done, "asking", tr!("cli.asking"), Some(menu)),
            Err(why) => said(Code::Refused, "refused", &why, None),
        }
    }

    /// The group in use, or the one that `--group` names. Never another one.
    fn context_for(&self, r: &Request) -> Result<Context, String> {
        let Some(name) = &r.group else { return Ok(self.context()) };
        let g = line::pick(name, &self.group_names())?;
        Ok(self.context_of(self.groups[g].tabs.active()))
    }

    fn group_names(&self) -> Vec<(String, String)> {
        (0..self.groups.len()).map(|g| (self.label(g), format!("{:x}", self.groups[g].key))).collect()
    }

    /// What a word of the command line names.
    fn named_target(&self, id: Id, text: &str, ctx: &Context) -> Result<Arg, String> {
        let takes = id.get().takes;
        let from = match takes {
            Takes::Nothing | Takes::Place | Takes::Word(_) => {
                return Arg::parse(takes, text).ok_or_else(|| tr!("cli.not-a-choice").into());
            }
            Takes::Space => {
                let all: Vec<_> = self.layout.iter().flat_map(Layout::desktops).collect();
                let names: Vec<_> = all.iter().map(|d| (self.space_label(d.id), format!("{:x}", d.id))).collect();
                let d = all[line::pick(text, &names)?];
                return Ok(Arg::Space { id: d.id, name: d.name.clone() });
            }
            // Every group has its number of the list. The command says itself which ones do not fit.
            Takes::Group | Takes::OtherGroup => Id::ActivateGroup,
            Takes::Tab | Takes::Workspace | Takes::Application => id,
            // All of them, so that the numbers of the list do not depend on what is on screen.
            Takes::ScreenSpace => Id::WindowToScreenSpace,
        };
        let mut offers = self.offers(from, ctx);
        let names: Vec<_> = offers
            .iter()
            .map(|o| {
                let id = match &o.arg {
                    Arg::Group(g) => format!("{:x}", g.key),
                    arg => arg.to_string(),
                };
                (o.title.clone(), id)
            })
            .collect();
        Ok(offers.swap_remove(line::pick(text, &names)?).arg)
    }

    fn listed(&self, list: List, r: &Request) -> String {
        let text = |t: &str| Cell::Text(t.to_owned());
        let hex = |id: String| Cell::Text(id);
        let front = self.front_group();
        let (heads, rows): (Vec<&str>, Vec<Vec<Cell>>) = match list {
            List::Tabs => {
                let mut heads = vec!["number", "group", "application", "name", "active", "pinned"];
                heads.extend(r.titles.then_some("title"));
                let all = (0..self.groups.len()).flat_map(|g| self.groups[g].tabs.items().iter().map(move |w| (g, *w)));
                let row = |(n, (g, w)): (usize, (usize, Win))| {
                    let (gr, m) = (&self.groups[g], self.reg.get(w));
                    let of = |f: fn(&registry::Member) -> &str| m.map_or("", f);
                    let mut cells = vec![
                        Cell::Number(n + 1),
                        Cell::Text(self.label(g)),
                        Cell::Text(shown_name(stem(of(|m| &m.exe)))),
                        text(of(|m| &m.name)),
                        Cell::Flag(gr.tabs.active() == w),
                        Cell::Flag(gr.tabs.is_pinned(w)),
                    ];
                    cells.extend(r.titles.then(|| text(of(|m| &m.title))));
                    cells
                };
                (heads, all.enumerate().map(row).collect())
            }
            List::Groups => {
                let row = |g: usize| {
                    let gr = &self.groups[g];
                    vec![
                        Cell::Number(g + 1),
                        hex(format!("{:x}", gr.key)),
                        Cell::Text(self.label(g)),
                        Cell::Number(gr.tabs.len()),
                        Cell::Text(self.space_label(gr.space)),
                        Cell::Flag(front == Some(g)),
                    ]
                };
                (vec!["number", "id", "name", "tabs", "space", "in use"], (0..self.groups.len()).map(row).collect())
            }
            List::Spaces => {
                let row = |(n, d): (usize, &crate::spaces::Desktop)| {
                    vec![
                        Cell::Number(n + 1),
                        hex(format!("{:x}", d.id)),
                        Cell::Text(self.space_label(d.id)),
                        Cell::Number(self.groups.iter().filter(|g| g.space == d.id).count()),
                        Cell::Flag(d.id == self.here()),
                    ]
                };
                let all = self.layout.iter().flat_map(Layout::desktops);
                (vec!["number", "id", "name", "groups", "current"], all.enumerate().map(row).collect())
            }
            List::Workspaces => {
                let row = |(n, s): (usize, profiles::Stored)| {
                    let p = s.profile;
                    vec![
                        Cell::Number(n + 1),
                        hex(s.stem),
                        text(&p.name),
                        Cell::Number(p.groups()),
                        Cell::Number(p.apps()),
                    ]
                };
                let all = profiles::shelf().0.into_iter().enumerate().map(row).collect();
                (vec!["number", "id", "name", "groups", "applications"], all)
            }
        };
        if rows.is_empty() && !r.json {
            return tr!("common.there-is-none").into();
        }
        line::table(&heads, &rows, r.json)
    }
}
