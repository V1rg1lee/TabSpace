//! Does the commands of [`crate::model::command`], for whoever asks: a shortcut, a menu, the palette, the command line, a
//! corner, an edge or a gesture.
//!
//! Always in the same order: what the command acts on, whether it can run now, its target, and only then the operation,
//! which is the same one whatever the way it was asked. What it acts on is written down when the user asks, and checked
//! again just before anything changes: a window that closed meanwhile never gives its place to another one.

#![forbid(unsafe_code)]

use super::*;
use crate::model::command::{Arg, Call, GroupRef, Id, Needs, Takes};
use crate::model::restore::Options;
use crate::model::split::{Axis, Edge};
use crate::model::switcher::Go;
use crate::model::text;
use crate::platform::identity;
use crate::platform::window::Identity;
use choosing::{By, Which};
use pages::Page;
use profiles::Need;
use space::{Destination, Reply};
use switcher::Hold;
use windows_sys::Win32::UI::WindowsAndMessaging::{SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE};

/// Who asks for a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Keys,
    Menu,
    Palette,
    Line,
    Corner,
    Edge,
    Gesture,
}

impl Source {
    /// Whoever asks says nothing more: what is missing is asked in the palette.
    const fn is_silent(self) -> bool {
        matches!(self, Self::Keys | Self::Corner | Self::Edge | Self::Gesture)
    }
}

/// What a command acts on: the window that was in use when the user asked, or the tab whose menu was opened.
#[derive(Debug, Clone, Default)]
pub(super) struct Context {
    gid: Option<u32>,
    tab: Option<Identity>,
    /// Tabs chosen together with it, itself included.
    chosen: Vec<Identity>,
}

/// The same, checked: these windows are there, and in this group.
#[derive(Debug)]
struct Target {
    g: usize,
    w: Win,
    wins: Vec<Win>,
}

/// How a command went. A refusal is a sentence for the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome {
    Done,
    /// Goes on by itself.
    Started,
    /// One more question.
    Ask(Menu),
}

pub(super) type Ran = Result<Outcome, String>;

fn no<T>(why: &str) -> Result<T, String> {
    Err(why.to_owned())
}

/// Colors, sides and sizes have the same words as in the files.
fn word(arg: Option<&Arg>) -> Result<&str, String> {
    match arg {
        Some(Arg::Word(w)) => Ok(w),
        _ => no(tr!("choose.something-first")),
    }
}

/// Side that the user chose.
fn edge(arg: Option<&Arg>) -> Result<Edge, String> {
    Edge::parse(word(arg)?).ok_or_else(|| tr!("choose.something-first").into())
}

impl Context {
    pub(super) const fn group(&self) -> Option<u32> {
        self.gid
    }
}

impl App {
    /// What the keyboard is about: the group in front, if there is one.
    pub(super) fn context(&self) -> Context {
        self.front_group().map_or_else(Context::default, |_| self.context_of(root_owner(win::foreground())))
    }

    /// What the menu of this tab is about.
    pub(super) fn context_of(&self, w: Win) -> Context {
        Context {
            gid: self.group_of(w).map(|g| self.groups[g].id),
            tab: Identity::of(w),
            chosen: self.chosen(w).into_iter().filter_map(Identity::of).collect(),
        }
    }

    /// A stack just made by hand asks for its name.
    pub(super) fn name_new_stack(&mut self, id: Id, ctx: &Context, ran: &Ran) {
        if id == Id::StackTabs
            && ran.is_ok()
            && self.overview.is_none()
            && let Ok(t) = self.target(ctx)
            && let Some(id) = self.groups[t.g].tabs.stack_of(t.w).map(|s| s.id)
        {
            self.rename_stack(t.g, id);
        }
    }

    fn target(&self, ctx: &Context) -> Result<Target, String> {
        let Some(gid) = ctx.gid else { return no(tr!("groups.not-in-one")) };
        let Some(g) = self.index(gid) else { return no(tr!("groups.gone")) };
        let there = |i: &Identity| i.verified() && self.group_of(i.win) == Some(g);
        let Some(tab) = ctx.tab.filter(there) else { return no(tr!("tabs.gone")) };
        // In Mission Control, tabs of several groups may be chosen together.
        let too = |i: &&Identity| there(i) || self.overview.is_some() && i.verified();
        let wins = ctx.chosen.iter().filter(too).map(|i| i.win).collect();
        Ok(Target { g, w: tab.win, wins })
    }

    /// Whether a command could run now, or why not, in words for the user. Changes nothing.
    pub(super) fn can(&self, id: Id, ctx: &Context) -> Result<(), String> {
        fn no_spaces() -> &'static str {
            tr!("spaces.windows-silent")
        }
        let c = id.get();
        let group = matches!(c.needs, Needs::Group | Needs::GroupAndSpaces | Needs::ChosenTabs);
        let t = if group { Some(self.target(ctx)?) } else { None };
        if matches!(c.needs, Needs::Spaces | Needs::GroupAndSpaces) && (!self.spaces_ok || self.layout.is_none()) {
            return no(no_spaces());
        }
        if c.needs == Needs::ChosenTabs && t.as_ref().is_some_and(|t| t.wins.len() < 2) {
            return no(tr!("tabs.choose-several"));
        }
        if c.name.starts_with("screen-spaces.")
            && let Some(why) = self.local_trouble(id)
        {
            return no(why);
        }
        let g = t.as_ref().map(|t| t.g);
        let alone = |g: usize| !(0..self.groups.len()).any(|o| o != g && self.same_space(o, g));
        let step = |by: isize| self.space_beside(by).is_none();
        let why = match id {
            Id::SplitTabs if t.as_ref().is_some_and(|t| self.whole(t.g, &t.wins)) => {
                tr!("tabs.all-chosen")
            }
            Id::CloseOthers if t.as_ref().is_some_and(|t| self.meant(Which::Others, t.w).is_empty()) => {
                tr!("tabs.no-other")
            }
            Id::TabsToGroup | Id::MergeGroup if g.is_some_and(alone) => tr!("groups.no-other-in-space"),
            Id::GroupToSpace | Id::GroupToNewSpace | Id::TabsToSpace | Id::TabsToNewSpace
                if g.is_some_and(|g| self.is_busy(g)) =>
            {
                tr!("groups.moving")
            }
            Id::StackTabs if t.as_ref().is_some_and(|t| t.wins.iter().all(|&w| self.groups[t.g].tabs.is_pinned(w))) => {
                tr!("stacks.pinned")
            }
            Id::SelectStack
            | Id::FoldStack
            | Id::RenameStack
            | Id::ColorStack
            | Id::LeaveStack
            | Id::StackRight
            | Id::StackLeft
            | Id::StackToGroup
            | Id::StackToNewGroup
            | Id::Unstack
            | Id::CloseStack
                if t.as_ref().is_some_and(|t| self.groups[t.g].tabs.stack_of(t.w).is_none()) =>
            {
                tr!("stacks.not-in-one")
            }
            Id::FoldStacks | Id::UnfoldStacks if g.is_some_and(|g| self.groups[g].tabs.stacks().is_empty()) => {
                tr!("stacks.none")
            }
            Id::RenameStack if self.overview.is_some() => tr!("stacks.rename-in-bar"),
            Id::StackToGroup if g.is_some_and(alone) => tr!("groups.no-other-in-space"),
            Id::StackToNewGroup if t.as_ref().is_some_and(|t| !self.can_split_stack(t.g, t.w)) => {
                tr!("stacks.cannot-split")
            }
            Id::ShowBar if g.is_some_and(|g| !self.groups[g].unfolds()) => tr!("groups.bar-not-hidden"),
            Id::Reform if self.dissolved.is_empty() => tr!("groups.none-dissolved"),
            Id::DissolveAll if self.groups.is_empty() && self.waiting.is_empty() => tr!("groups.none"),
            Id::ActivateGroup if self.groups.is_empty() => tr!("groups.none"),
            Id::NextSpace if step(1) => tr!("spaces.last"),
            Id::PreviousSpace if step(-1) => tr!("spaces.first"),
            Id::RestoreWorkspace | Id::PreviewWorkspace if self.is_restoring() => tr!("workspaces.being-restored"),
            Id::CancelRestoration if !self.is_restoring() => tr!("workspaces.none-being-restored"),
            Id::UndoRestoration if self.undo.is_empty() || self.is_restoring() => tr!("workspaces.nothing-to-undo"),
            Id::PauseRules if !self.auto.rules.iter().any(|r| r.on) => tr!("rules.none-active"),
            Id::LastGroup | Id::NextGroup | Id::PreviousGroup if self.last_group().is_none() => {
                tr!("groups.no-other")
            }
            Id::RemovePane
                if t.as_ref().is_some_and(|t| self.groups[t.g].split.as_ref().is_some_and(|s| !s.holds(t.w))) =>
            {
                tr!("panes.not-visible")
            }
            Id::RemovePane
            | Id::CloseSplit
            | Id::SwapPanes
            | Id::EqualPanes
            | Id::RotatePanes
            | Id::NextPane
            | Id::PreviousPane
            | Id::FocusPane
            | Id::MovePane
            | Id::ExpandPane
                if g.is_some_and(|g| self.groups[g].split.is_none()) =>
            {
                panes::one()
            }
            Id::SplitAcross | Id::SplitDown | Id::SplitPane | Id::AddPane
                if g.is_some_and(|g| self.groups[g].tabs.len() < 2) =>
            {
                tr!("panes.only-one-tab")
            }
            Id::AddPane | Id::SplitPane if g.is_some_and(|g| self.candidate(g).is_none()) => tr!("panes.all-visible"),
            Id::HoldInputs if !self.has_inputs() => tr!("inputs.none-in-use"),
            _ => return Ok(()),
        };
        no(why)
    }

    /// The Space before or after the present one.
    fn space_beside(&self, by: isize) -> Option<u128> {
        let l = self.layout.as_ref()?;
        let at = l.position(l.current())?.checked_add_signed(by)?;
        l.desktops().get(at).map(|d| d.id)
    }

    // --- Targets ------------------------------------------------------------------------------

    /// An open group, by its own number, else by its name if no other has it.
    pub(super) fn find_group(&self, r: &GroupRef) -> Result<usize, String> {
        if let Some(g) = self.groups.iter().position(|g| r.key != 0 && g.key == r.key) {
            return Ok(g);
        }
        let named = |g: &&usize| !r.name.is_empty() && crate::model::command::flat(&self.groups[**g].name) == r.name;
        let all: Vec<usize> = (0..self.groups.len()).collect();
        match all.iter().filter(named).collect::<Vec<_>>()[..] {
            [g] => Ok(*g),
            [] if r.name.is_empty() => no(tr!("groups.not-open")),
            [] => Err(tr!("groups.named-not-open", name = r.name)),
            _ => Err(tr!("groups.several-named", name = r.name)),
        }
    }

    pub(super) fn find_space(&self, id: u128, name: &str) -> Result<u128, String> {
        let all: Vec<(u128, &str)> =
            self.layout.iter().flat_map(Layout::desktops).map(|d| (d.id, d.name.as_str())).collect();
        session::Space { id, name: name.to_owned() }.find(&all).ok_or_else(|| {
            if name.is_empty() { tr!("spaces.gone").into() } else { tr!("spaces.named-gone", name = name) }
        })
    }

    /// Tab of an application in a group: the one with this name, else a pinned one, else the one used last.
    fn find_tab(&self, group: &GroupRef, app: &str, name: &str) -> Result<Win, String> {
        let g = self.find_group(group)?;
        let tabs = &self.groups[g].tabs;
        let same = |w: &Win| identity::app_of(*w).is_some_and(|id| id.key().as_deref() == Some(app));
        let called = |w: &Win| self.reg.get(*w).is_some_and(|m| crate::model::command::flat(&m.name) == name);
        let mut all: Vec<Win> = tabs.recent().iter().copied().filter(same).collect();
        if !name.is_empty() {
            all.retain(called);
        }
        let found = all.iter().find(|w| tabs.is_pinned(**w)).or(all.first()).copied();
        found.ok_or_else(|| tr!("tabs.not-open").into())
    }

    fn space_arg(&self, arg: Option<&Arg>) -> Result<u128, String> {
        match arg {
            Some(Arg::Space { id, name }) => self.find_space(*id, name),
            _ => no(tr!("choose.space-first")),
        }
    }

    fn group_arg(&self, arg: Option<&Arg>) -> Result<usize, String> {
        match arg {
            Some(Arg::Group(r)) => self.find_group(r),
            _ => no(tr!("choose.group-first")),
        }
    }

    /// Another group that can share a frame with group `g`.
    fn other_group(&self, arg: Option<&Arg>, g: usize) -> Result<u32, String> {
        match self.group_arg(arg)? {
            o if o == g => no(tr!("groups.same")),
            o if !self.same_space(o, g) => no(tr!("groups.other-space")),
            o => Ok(self.groups[o].id),
        }
    }

    fn workspace_arg(arg: Option<&Arg>) -> Result<String, String> {
        match arg {
            Some(Arg::Workspace(stem)) if profiles::exists(stem) => Ok(stem.clone()),
            Some(_) => no(tr!("workspaces.deleted")),
            None => no(tr!("choose.workspace-first")),
        }
    }

    // --- Running ------------------------------------------------------------------------------

    /// Runs a command that a shortcut started. Says why if it cannot.
    pub(super) fn run_by_keys(&mut self, call: &Call) -> Option<Menu> {
        // While the switcher is there, the keys of the tabs walk through it.
        if self.switcher.is_some() {
            match call.id {
                Id::NextTab => self.switcher_told(Tell::Go(Go::Next)),
                Id::PreviousTab => self.switcher_told(Tell::Go(Go::Previous)),
                Id::Switcher => _ = self.perform(call, &Context::default()),
                _ => self.switcher = None,
            }
            if matches!(call.id, Id::NextTab | Id::PreviousTab | Id::Switcher) {
                return None;
            }
        }
        let ctx = self.context();
        let ran = self.run(call, &ctx, Source::Keys);
        self.name_new_stack(call.id, &ctx, &ran);
        self.after(ran)
    }

    /// Shows a refusal, or gives the question to ask.
    pub(super) fn after(&mut self, ran: Ran) -> Option<Menu> {
        match ran {
            Ok(Outcome::Ask(menu)) => return Some(menu),
            Ok(_) => {}
            Err(why) if self.overview.is_some() => self.overview_says(why),
            Err(why) => self.say(&why),
        }
        None
    }

    /// Runs a command on what `ctx` says. The only way in: nothing is done without these checks.
    pub(super) fn run(&mut self, call: &Call, ctx: &Context, by: Source) -> Ran {
        self.sweep();
        let c = call.id.get();
        self.can(call.id, ctx)?;
        if c.takes != Takes::Nothing && call.arg.is_none() {
            // A shortcut without its target asks for it.
            if by.is_silent() {
                self.open_palette(Some(call.id), Some(ctx.clone()));
                return Ok(Outcome::Started);
            }
            return Err(text::of("choose.first", c.takes.kind()).into());
        }
        let ran = self.perform(call, ctx);
        self.note(&format!("command {} by {by:?}: {}", call.id, if ran.is_ok() { "done" } else { "refused" }));
        ran.map(|o| if o == Outcome::Done && c.later { Outcome::Started } else { o })
    }

    fn perform(&mut self, call: &Call, ctx: &Context) -> Ran {
        let arg = call.arg.as_ref();
        let target = self.target(ctx);
        match call.id {
            // --- Tabs
            Id::NextTab => self.step(target?.g, Step::Next),
            Id::PreviousTab => self.step(target?.g, Step::Previous),
            Id::LastTab => self.recent_tab(target?.g),
            Id::GoToTab => {
                let Some(Arg::Place(n)) = arg else { return no(tr!("choose.tab-number")) };
                let g = target?.g;
                let Some(&w) = self.groups[g].tabs.items().get(usize::from(*n) - 1) else {
                    return Err(tr!("tabs.no-number", number = n));
                };
                self.select(g, w);
            }
            Id::ActivateTab => {
                let Some(Arg::Tab { group, app, name }) = arg else { return no(tr!("choose.tab-first")) };
                let w = self.find_tab(group, app, name)?;
                return self.go_to_window(w);
            }
            Id::MoveTabRight | Id::MoveTabLeft => {
                let t = target?;
                let side = self.groups[t.g].stance.side;
                let (left, right) = side.visual_pair(text::Direction::current(), Step::Previous, Step::Next);
                self.shift(t.g, t.w, if call.id == Id::MoveTabRight { right } else { left });
            }
            Id::ListTabs => return Ok(Outcome::Ask(Menu::Tabs(self.groups[target?.g].id))),
            Id::TabMenu => {
                let t = target?;
                return Ok(Outcome::Ask(Menu::TabKeys(self.groups[t.g].id, t.w)));
            }
            Id::RenameTab if self.overview.is_some() => self.overview_rename(Some(target?.w)),
            Id::RenameTab => self.rename_tab(target?.w),
            Id::PinTab => {
                let t = target?;
                let all = t.wins.iter().all(|&w| self.groups[t.g].tabs.is_pinned(w));
                self.pin(&t.wins, !all);
            }
            Id::ColorTab => {
                let tint = named(&Tint::ALL, word(arg)?);
                self.tint_tabs(&target?.wins, tint);
            }
            Id::SortTabs => {
                let (by, down) = word(arg)?.split_once('-').map_or((word(arg)?, false), |w| (w.0, true));
                let by = match by {
                    "application" => By::Application,
                    "use" => By::Use,
                    _ => By::Name,
                };
                self.sort(target?.g, by, down);
            }
            Id::SplitTabs => self.split(&target?.wins),
            Id::TabsToGroup => {
                let t = target?;
                let to = self.other_group(arg, t.g)?;
                self.transfer_all(&t.wins, to, usize::MAX);
            }
            Id::TabsToSpace => {
                let (t, to) = (target?, self.space_arg(arg)?);
                self.send_tabs(&t.wins, Destination::Known(to));
            }
            Id::TabsToNewSpace => self.send_tabs(&target?.wins, Destination::New(String::new())),
            Id::DetachTab => self.detach_all(&target?.wins),
            Id::CloseTab => _ = self.close_window(target?.w, Asked::Menu),
            Id::CloseChosen => return Ok(self.close_all(target?.wins).map_or(Outcome::Started, Outcome::Ask)),
            Id::CloseOthers => {
                let others = self.meant(Which::Others, target?.w);
                return Ok(self.close_all(others).map_or(Outcome::Started, Outcome::Ask));
            }

            // --- Stacks
            Id::StackTabs => {
                let t = target?;
                self.stack_up(t.g, &t.wins);
            }
            Id::FoldStacks | Id::UnfoldStacks => self.fold_stacks(target?.g, call.id == Id::FoldStacks),
            Id::LeaveStack => {
                let t = target?;
                self.change_stacks(t.g, |tabs| _ = tabs.take_out(&t.wins));
            }
            Id::SelectStack
            | Id::FoldStack
            | Id::RenameStack
            | Id::ColorStack
            | Id::StackRight
            | Id::StackLeft
            | Id::StackToGroup
            | Id::StackToNewGroup
            | Id::Unstack
            | Id::CloseStack => {
                let t = target?;
                let tabs = &self.groups[t.g].tabs;
                let Some(id) = tabs.stack_of(t.w).map(|s| s.id) else { return no(tr!("stacks.not-in-one")) };
                let wins = tabs.members(id).to_vec();
                match call.id {
                    Id::SelectStack => self.select_stack(t.g, id),
                    Id::FoldStack => self.fold_stack(t.g, id),
                    Id::RenameStack => self.rename_stack(t.g, id),
                    Id::ColorStack => {
                        let tint = named(&Tint::ALL, word(arg)?);
                        self.tint_stack(t.g, id, tint);
                    }
                    Id::StackRight | Id::StackLeft => {
                        let side = self.groups[t.g].stance.side;
                        let (left, right) = side.visual_pair(text::Direction::current(), Step::Previous, Step::Next);
                        let step = if call.id == Id::StackRight { right } else { left };
                        self.change_stacks(t.g, |tabs| _ = tabs.nudge_stack(id, step));
                    }
                    Id::StackToGroup => {
                        let to = self.other_group(arg, t.g)?;
                        self.transfer_all(&wins, to, usize::MAX);
                    }
                    Id::StackToNewGroup => self.split(&wins),
                    Id::Unstack => self.change_stacks(t.g, |tabs| tabs.unstack(id)),
                    _ => return Ok(self.close_all(wins).map_or(Outcome::Started, Outcome::Ask)),
                }
            }

            // --- Groups
            Id::NewGroup => self.open_picker(None, &[]),
            Id::ActivateGroup => {
                let g = self.group_arg(arg)?;
                return self.go_to_window(self.groups[g].tabs.active());
            }
            Id::LastGroup => return self.go_to_group(self.last_group()),
            Id::TaskbarGroup => {
                let g = target?.g;
                let on = !self.has_one_button(g);
                let own = (on != self.settings.taskbar).then_some(on);
                self.change_look(g, |l| l.taskbar = own);
            }
            Id::NextGroup => return self.go_to_group(self.group_beside(false)),
            Id::PreviousGroup => return self.go_to_group(self.group_beside(true)),
            Id::AddWindows => self.open_picker(Some(self.groups[target?.g].id), &[]),
            Id::OpenInGroup => {
                let g = target?.g;
                let Some(Arg::Application(key)) = arg else { return no(tr!("choose.application-first")) };
                let (here, others) = self.known_apps(g);
                let known = here.into_iter().chain(others).find(|a| a.id.key().as_ref() == Some(key));
                let Some(app) = known else { return no(tr!("choose.application-not-offered")) };
                self.open_in(self.groups[g].id, app);
            }
            Id::RenameGroup if self.overview.is_some() => self.overview_rename(None),
            Id::RenameGroup => self.rename(target?.g),
            Id::MergeGroup => {
                let g = target?.g;
                let to = self.other_group(arg, g)?;
                self.merge(self.groups[g].id, to, usize::MAX);
            }
            Id::GroupToSpace => {
                let (g, to) = (target?.g, self.space_arg(arg)?);
                if self.groups[g].space == to {
                    return no(tr!("groups.already-there"));
                }
                self.send_to_space(g, Destination::Known(to));
            }
            Id::GroupToNewSpace => self.send_to_space(target?.g, Destination::New(String::new())),
            Id::OnTop => self.change_look(target?.g, |l| l.on_top = !l.on_top),
            Id::ColorGroup => {
                let tint = named(&Tint::ALL, word(arg)?);
                self.change_look(target?.g, |l| l.tint = tint);
            }
            Id::GroupIcon => {
                let word = word(arg)?.to_owned();
                self.set_picture(target?.g, &word);
            }
            Id::Dissolve => self.dissolve(target?.g, Why::Dissolved),
            Id::Reform => self.reform(),
            Id::DissolveAll => self.dissolve_all(),

            // --- Layout
            Id::SplitAcross | Id::SplitDown => {
                let axis = if call.id == Id::SplitAcross { Axis::Row } else { Axis::Column };
                let t = target?;
                if t.wins.len() > 1 {
                    self.show_together(t.g, axis, &t.wins)?;
                } else {
                    self.show_beside(t.g, axis, Some(t.w))?;
                }
            }
            Id::AddPane => {
                let Some(Arg::Place(n)) = arg else { return no(tr!("choose.tab-number")) };
                let g = target?.g;
                let Some(&w) = self.groups[g].tabs.items().get(usize::from(*n) - 1) else {
                    return Err(tr!("tabs.no-number", number = n));
                };
                if self.groups[g].shows(w) {
                    return no(tr!("panes.visible-already"));
                }
                self.add_pane(g, Some(w))?;
            }
            Id::SplitPane => {
                let (t, edge) = (target?, edge(arg)?);
                self.split_pane(t.g, edge, Some(t.w))?;
            }
            Id::MovePane => self.move_pane(target?.g, edge(arg)?)?,
            Id::FocusPane => self.focus_side(target?.g, edge(arg)?)?,
            Id::RemovePane => {
                let t = target?;
                self.remove_pane(t.g, t.w)?;
            }
            Id::CloseSplit => self.close_split(target?.g)?,
            Id::SwapPanes => self.swap_panes(target?.g)?,
            Id::EqualPanes => self.equalize(target?.g)?,
            Id::RotatePanes => self.rotate(target?.g)?,
            Id::NextPane => self.focus_pane(target?.g, true)?,
            Id::PreviousPane => self.focus_pane(target?.g, false)?,
            Id::ExpandPane => {
                let g = target?.g;
                let on = self.groups[g].split.as_ref().is_some_and(|s| !s.is_expanded());
                self.expand_pane(g, on)?;
            }

            // --- Spaces
            Id::NextSpace => self.space_beside(1).into_iter().for_each(|id| self.go_to_space(id)),
            Id::PreviousSpace => self.space_beside(-1).into_iter().for_each(|id| self.go_to_space(id)),
            Id::SwitchSpace => {
                let id = self.space_arg(arg)?;
                self.go_to_space(id);
            }
            Id::NewSpace => self.new_space(String::new()),
            Id::Navigator => self.open_navigator(),

            Id::EnableScreenSpaces
            | Id::DisableScreenSpaces
            | Id::NextScreenSpace
            | Id::PreviousScreenSpace
            | Id::SwitchScreenSpace
            | Id::NewScreenSpace
            | Id::RenameScreenSpace
            | Id::RemoveScreenSpace
            | Id::ScreenSpaceRight
            | Id::ScreenSpaceLeft
            | Id::GroupToScreenSpace
            | Id::WindowToScreenSpace
            | Id::Everywhere
            | Id::LinkScreens
            | Id::SpacesGoBack
            | Id::ToggleFull
            | Id::ShowAllWindows => return self.run_local(call.id, arg, ctx.gid),

            // --- Workspaces
            Id::Workspaces => self.open_manager(Page::List),
            Id::SaveWorkspace => self.open_manager(self.new_save()),
            Id::PreviewWorkspace => {
                let stem = Self::workspace_arg(arg)?;
                self.prepare(stem);
            }
            Id::RestoreWorkspace => {
                let stem = Self::workspace_arg(arg)?;
                // No option: windows that are open, Spaces that exist, and nothing taken from another group.
                self.survey(Need::Restore { stem, options: Options::default(), now: true });
            }
            Id::CancelRestoration => self.cancel_restoration(),
            Id::UndoRestoration => self.undo_restoration(),
            Id::Rules => self.open_manager(Page::Rules),
            Id::PauseRules => self.pause_rules(!self.auto.paused),

            // --- Everything else
            Id::MissionControl => self.open_overview(),
            // The group follows its window, as when its own buttons are pressed.
            Id::MinimizeGroup => self.groups[target?.g].tabs.active().show_async(SW_MINIMIZE),
            Id::MaximizeGroup => {
                let g = target?.g;
                let (active, max) = (self.groups[g].tabs.active(), self.groups[g].maximized);
                self.groups[g].remember_zoom_focus();
                match max {
                    Some(m) if !active.zoomed() => self.put(g, m.before),
                    Some(_) => active.show_async(SW_RESTORE),
                    None if self.groups[g].split.is_some() => {
                        let (m, before) = (self.groups[g].monitor(), self.groups[g].frame);
                        self.fill(g, m, before);
                    }
                    None => active.show_async(SW_MAXIMIZE),
                }
            }
            Id::ShowDesktop => self.ask(|| Reply::Desktop(Helper::show_desktop())),
            Id::VerticalTabs => {
                let usual = self.settings.side;
                let g = target?.g;
                let side = match (self.groups[g].stance.side.vertical(), usual.vertical()) {
                    (true, true) => Some(Side::Top),
                    (false, false) => Some(Side::Left),
                    _ => None,
                };
                self.change_look(g, |l| l.side = side);
            }
            Id::BarSide => {
                let word = word(arg)?;
                self.change_look(target?.g, |l| _ = l.read("side", word));
            }
            Id::BarSize => {
                let word = word(arg)?;
                self.change_look(target?.g, |l| _ = l.read("bar", word));
            }
            Id::HideBar => {
                let g = target?.g;
                let wanted = match self.groups[g].stance.hiding {
                    Hiding::Always => Hiding::Never,
                    Hiding::Never => Hiding::Always,
                };
                let hiding = (wanted != self.settings.hiding).then_some(wanted);
                self.change_look(g, |l| l.hiding = hiding);
            }
            Id::ShowBar => self.toggle_bar(target?.g),
            Id::ThemeOf => {
                let theme = named(&THEMES, word(arg)?).unwrap_or_default();
                self.set(|s| s.theme = theme);
            }
            Id::Quit => self.quit(),
            Id::Palette => self.open_palette(None, None),
            Id::Switcher => {
                // Asked by its keys, they may be held to go on. Asked otherwise, it waits.
                let keys = self.settings.shortcut(Id::Switcher).filter(|k| win::still_held(*k));
                self.open_switcher(keys.map_or(Hold::No, Hold::Keys), false);
            }
            Id::ForgetRecent => self.forget_recent(),
            Id::Tour => self.start_tour(),
            Id::ScreenSpaces => self.open_manager(Page::Screens),
            Id::Integration => self.open_manager(Page::Integration),
            Id::Preferences => self.open_manager(Page::GENERAL),
            Id::Language => self.open_manager(Page::Language),
            Id::ToggleTaskbar => {
                self.set(|s| s.taskbar = !s.taskbar);
                self.refresh_manager();
                self.say(if self.settings.taskbar {
                    tr!("integration.said.taskbar-on")
                } else {
                    tr!("integration.said.taskbar-off")
                });
            }
            Id::NoIntegration => {
                self.change_integration(integration::Change::Nothing);
                self.say(tr!("integration.said.all-back"));
            }
            Id::ToggleAltTab => {
                self.set(|s| s.alt_tab = !s.alt_tab);
                self.refresh_manager();
                self.say(match (self.settings.alt_tab, self.alt_tab.is_some()) {
                    (true, true) => tr!("integration.said.alt-tab-on"),
                    (true, false) => tr!("integration.alt-tab.refused"),
                    _ => tr!("integration.said.alt-tab-off"),
                });
            }
            Id::Shortcuts => self.open_manager(Page::Keys),
            Id::Inputs => self.open_manager(Page::Inputs),
            Id::HoldInputs => {
                self.pause_inputs(!self.pointing.paused);
                let said = if self.pointing.paused { tr!("inputs.said.paused") } else { tr!("inputs.said.resumed") };
                self.say(said);
            }
        }
        Ok(Outcome::Done)
    }

    /// Brings a window to the front, with its group, wherever it is.
    pub(super) fn go_to_window(&mut self, w: Win) -> Ran {
        let Some(id) = Identity::of(w) else { return no(tr!("windows.gone")) };
        let space = self.group_of(w).map_or(0, |g| self.groups[g].space);
        if space != 0 && space != self.here() && self.spaces_ok {
            // First the Space, then the window: Windows would go there too, but with whatever was last in front.
            self.bound_for = Some((space, id));
            self.ask(move || Reply::Switched(space, Helper::switch(space)));
            return Ok(Outcome::Started);
        }
        self.show_window(w);
        Ok(Outcome::Done)
    }

    /// Windows went to desktop `id`, or not. True if a command had asked for it to show a window.
    pub(super) fn bound(&mut self, id: u128) -> bool {
        let Some((_, to)) = self.bound_for.take_if(|b| b.0 == id) else { return false };
        self.layout = Layout::read();
        if to.verified() {
            // Without the helper, Windows goes by itself to the desktop of a window that becomes active.
            self.show_window(to.win);
        }
        true
    }

    fn show_window(&mut self, w: Win) {
        if self.is_away(w) {
            self.reveal(w);
        }
        if let Some(g) = self.group_of(w) {
            return self.select(g, w);
        }
        if w.minimized() {
            w.unminimize();
        }
        w.activate();
    }
}
