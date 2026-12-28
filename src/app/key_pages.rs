//! Manager: the pages about keyboard shortcuts.
//!
//! Every command is listed with its shortcut, as the settings say and as Windows took it. New keys are shown with what they
//! would change before anything is kept: a shortcut never leaves a command without a word.

use super::*;
use crate::model::command::{ALL, Care, Category, Command, Takes};
use crate::model::input::{Held, Kind, Trigger};
use crate::model::search::{self, Entry};
use crate::model::shortcut::Pressed;
use crate::platform::keyboard;
use manager::{Extra, Look, Sheet};
use overview::shown_name;
use pages::{Act, Page};
use palette::{Offer, symbol};
use run::Context;
use std::cell::Cell;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

const KEYBOARD: &str = "\u{e765}";
/// Shortcut taken from Windows for a moment, to know whether another program has it.
const TRY: i32 = 2;

thread_local! {
    /// The manager waits for new keys: the window must not give them to Windows.
    static LISTENING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn listening() -> bool {
    LISTENING.with(Cell::get)
}

/// Shortcuts to list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Only {
    #[default]
    All,
    With,
    Without,
    Wrong,
}

/// What new keys would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Verdict {
    Free,
    /// The present ones.
    Same,
    /// Something else of TabSpace has them.
    Used(Vec<Use>),
    /// Windows keeps them, for this.
    Windows(&'static str),
    /// Another program has them now.
    Taken,
}

/// Shortcut being changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Draft {
    pub what: Use,
    /// The next keys pressed are the new shortcut.
    listening: bool,
    new: Option<(Shortcut, Verdict)>,
    /// Why the keys just pressed cannot be a shortcut.
    wrong: Option<&'static str>,
}

impl Draft {
    pub(super) const fn of(what: Use) -> Self {
        Self { what, listening: false, new: None, wrong: None }
    }
}

/// Change to a shortcut, or to their list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    Only(Only),
    /// Shortcuts work, or not at all.
    On(bool),
    Listen,
    /// Tries these keys, as if they had been pressed.
    Try(Shortcut),
    Keep,
    Remove(Use),
    Reset,
}

/// A command as its line says it.
pub(super) fn title_of(c: &Command) -> &'static str {
    c.title.trim_end_matches('\u{2026}')
}

/// Page of a shortcut.
pub(super) fn edit(what: Use) -> Act {
    Act::Show(Page::Key(Box::new(Draft::of(what))))
}

impl App {
    /// Name of a target, as it is now if it can be found. A test never shows the Spaces of the user.
    fn arg_title(&self, id: Id, arg: &Arg) -> String {
        let group = |r: &crate::model::command::GroupRef| match self.find_group(r) {
            Ok(g) => self.label(g),
            Err(_) if r.name.is_empty() => "a group that is not open".into(),
            Err(_) => r.name.clone(),
        };
        let app = |key: &str| shown_name(key.strip_suffix(".exe").unwrap_or(key));
        match arg {
            Arg::Place(n) => format!("tab {n}"),
            Arg::Space { id, name } => match self.find_space(*id, name) {
                Ok(id) => self.space_label(id),
                Err(_) if name.is_empty() => "a Space that is gone".into(),
                Err(_) => name.clone(),
            },
            Arg::ScreenSpace(id) => self.local_title(*id).unwrap_or_else(|| "a Space that is gone".into()),
            Arg::Group(r) => group(r),
            Arg::Tab { group: r, app: key, name } => {
                format!("{} in {}", if name.is_empty() { app(key) } else { name.clone() }, group(r))
            }
            Arg::Workspace(stem) => {
                let all = profiles::shelf().0;
                all.into_iter().find(|s| s.stem == *stem).map_or_else(|| stem.clone(), |s| s.profile.name)
            }
            Arg::Application(key) => app(key),
            Arg::Word(w) => match id.get().takes {
                Takes::Word(all) => all.iter().find(|x| x.0 == w).map_or_else(|| w.clone(), |x| x.1.to_owned()),
                _ => w.clone(),
            },
        }
    }

    pub(super) fn use_title(&self, what: &Use) -> String {
        match what {
            Use::Command(Call { id, arg: None }) => title_of(id.get()).to_owned(),
            Use::Command(Call { id, arg: Some(a) }) => format!("{}: {}", title_of(id.get()), self.arg_title(*id, a)),
            Use::TabNumber(_) => "Go to tabs 1 to 9".into(),
            Use::Gestures => "Hold for a mouse gesture".into(),
        }
    }

    /// Why a shortcut does nothing, now or for good. `true` if only the user can make it work again.
    fn use_trouble(&self, what: &Use) -> Option<(bool, String)> {
        if let Some(b) = self.bound.iter().find(|b| b.what == *what && !b.ours) {
            let others = self.settings.used_by(b.keys).into_iter().find(|u| u != what);
            let why = others.map_or_else(
                || "Another program has these keys".to_owned(),
                |u| format!("\u{201c}{}\u{201d} has the same keys", self.use_title(&u)),
            );
            return Some((true, why));
        }
        let Use::Command(Call { arg: Some(arg), .. }) = what else { return None };
        match arg {
            Arg::Workspace(stem) if !profiles::exists(stem) => Some((true, "This workspace was deleted".into())),
            Arg::Space { id, name } => self.find_space(*id, name).err().map(|why| (true, why)),
            Arg::ScreenSpace(id) if self.local.is_some() && self.local_title(*id).is_none() => {
                Some((true, "This Space was removed".into()))
            }
            // It may be open again tomorrow.
            Arg::Group(r) => self.find_group(r).err().map(|why| (false, why)),
            _ => None,
        }
    }

    /// Everything that has a shortcut or could have one, in the order of the list.
    fn every_use(&self) -> Vec<(Category, Use)> {
        let mut out = Vec::new();
        for c in ALL {
            out.push((c.category, Use::Command(c.id.into())));
            let mut seen: Vec<&Call> = Vec::new();
            for b in self.settings.bindings().iter().filter(|b| b.trigger.keys().is_some()) {
                if b.call.id == c.id && b.call.arg.is_some() && !seen.contains(&&b.call) {
                    seen.push(&b.call);
                    out.push((c.category, Use::Command(b.call.clone())));
                }
            }
            if c.id == Id::GoToTab {
                out.push((c.category, Use::TabNumber(1)));
            }
        }
        out.push((Category::Settings, Use::Gestures));
        out
    }

    /// Its shortcut, or nothing.
    pub(super) fn keys_text(&self, what: &Use) -> String {
        match (what, self.settings.keys_for(what)) {
            (_, None) => String::new(),
            (Use::TabNumber(_), Some(k)) => format!("{}+1\u{2026}9", k.to_string().trim_end_matches("+1")),
            (_, Some(k)) => k.to_string(),
        }
    }

    pub(super) fn keys_page(&self, query: &str, only: Only, s: &mut Sheet<'_>) {
        let all = self.every_use();
        let trouble: Vec<Option<(bool, String)>> = all.iter().map(|(_, u)| self.use_trouble(u)).collect();
        let keys: Vec<String> = all.iter().map(|(_, u)| self.keys_text(u)).collect();
        let wrong = |i: usize| !keys[i].is_empty() && trouble[i].as_ref().is_some_and(|t| t.0);
        let n = keys.iter().filter(|k| !k.is_empty()).count();
        let bad = (0..all.len()).filter(|&i| wrong(i)).count();
        s.title = "Keyboard shortcuts".into();
        s.detail = match bad {
            _ if !self.settings.hotkeys => "They are all turned off.".into(),
            0 => format!("{n} in use, everywhere in Windows."),
            _ => format!("{n} given, {bad} that cannot work."),
        };
        s.field(query, "Type to find a command or keys");
        let on = self.settings.hotkeys;
        s.toggle(on, "Shortcuts work", "", Act::Key(Change::On(!on)));
        let wrong_ones = format!("Problems ({bad})");
        let choice = |o: Only, text: &str| Extra::toggle(only == o, text.to_owned(), Act::Key(Change::Only(o)));
        s.buttons(vec![
            choice(Only::All, "All"),
            choice(Only::With, "With keys"),
            choice(Only::Without, "Without"),
            choice(Only::Wrong, &wrong_ones),
        ]);
        if self.is_spared(Kind::Shortcuts) {
            s.report(false, "None of them works now: the application in front is left alone.");
        }
        let fits = |&i: &usize| match only {
            Only::All => true,
            Only::With => !keys[i].is_empty(),
            Only::Without => keys[i].is_empty(),
            Only::Wrong => wrong(i),
        };
        let titles: Vec<String> = all.iter().map(|(_, u)| self.use_title(u)).collect();
        let searching = !query.trim().is_empty();
        let shown: Vec<usize> = if searching {
            let words = |i: usize| {
                let (c, u) = &all[i];
                let more = if let Use::Command(call) = u { call.id.get().words } else { "" };
                format!("{more} {} {} {}", c.title(), keys[i], keys[i].replace('+', " "))
            };
            let entries: Vec<Entry> = titles.iter().enumerate().map(|(i, t)| Entry::new(t, &words(i))).collect();
            search::find(query, &entries).into_iter().filter(fits).collect()
        } else {
            (0..all.len()).filter(fits).collect()
        };
        if shown.is_empty() {
            s.gap(6);
            s.note(if searching { "Nothing matches." } else { "There is none." });
        }
        let mut part = None;
        for i in shown {
            let (category, what) = &all[i];
            if !searching && part != Some(*category) {
                part = Some(*category);
                s.head(category.title());
            }
            let about = match what {
                Use::Command(c) if c.arg.is_none() => c.id.get().about,
                _ => "",
            };
            let detail = trouble[i].as_ref().map_or(about, |t| t.1.as_str());
            s.row(symbol(*category), &titles[i], detail, Some(edit(what.clone())), Vec::new())
                .keys
                .clone_from(&keys[i]);
        }
        s.foot(Look::Button, "Restore the defaults\u{2026}", Act::Show(Page::KeysReset));
        s.foot(Look::Button, "Corners, edges, gestures\u{2026}", Act::Show(Page::Inputs));
    }

    pub(super) fn keys_reset_page(&self, s: &mut Sheet<'_>) {
        s.title = "Restore the default shortcuts?".into();
        s.detail = "What you changed for the commands is lost.".into();
        let mut then = self.settings.clone();
        then.default_shortcuts();
        s.gap(6);
        let mut same = true;
        for c in ALL {
            let what = Use::Command(c.id.into());
            let (old, new) = (self.settings.keys_for(&what), then.keys_for(&what));
            if old != new {
                same = false;
                let text = |k: Option<Shortcut>| k.map_or_else(|| "none".to_owned(), |k| k.to_string());
                s.row(symbol(c.category), title_of(c), &format!("{} \u{2192} {}", text(old), text(new)), None, vec![]);
            }
        }
        s.note(if same {
            "Every command already has its default."
        } else {
            "Shortcuts to one Space, group, tab or workspace stay as they are."
        });
        if !same {
            s.foot(Look::Main, "Restore the defaults", Act::Key(Change::Reset));
        }
        s.foot(Look::Button, "Back", Act::Back);
    }

    pub(super) fn key_page(&self, d: &Draft, s: &mut Sheet<'_>) {
        s.title = self.use_title(&d.what);
        let command = if let Use::Command(c) = &d.what { Some(c) } else { None };
        s.detail = match &d.what {
            Use::Command(c) => c.id.get().about.into(),
            Use::TabNumber(_) => "Keys held with a digit: each one goes to the tab of this number.".into(),
            Use::Gestures => "Held while the mouse moves, these keys make a gesture.".into(),
        };
        let now = self.settings.keys_for(&d.what);
        s.head("Shortcut");
        if d.listening {
            let ask =
                if matches!(d.what, Use::TabNumber(_)) { "Press the keys with a digit" } else { "Press the new keys" };
            s.row(KEYBOARD, ask, "Esc keeps the present ones.", Some(Act::Key(Change::Listen)), Vec::new());
            s.note("If nothing happens here, Windows or another program has these keys.");
        } else {
            let text = self.keys_text(&d.what);
            let text = if text.is_empty() { "None".to_owned() } else { text };
            s.row(KEYBOARD, &text, "Enter or click to press new keys", Some(Act::Key(Change::Listen)), Vec::new());
            let trouble = now.and_then(|_| self.use_trouble(&d.what));
            if let Some((_, why)) = trouble.filter(|_| d.new.is_none()) {
                s.report(false, &format!("{}.", why.trim_end_matches('.')));
            }
        }
        if let Some(why) = d.wrong {
            s.report(false, why);
        }
        if let Some((k, v)) = &d.new {
            self.verdict_lines(*k, v, s);
        }
        let mut more = Vec::new();
        if now.is_some() {
            more.push(Extra::button("Remove", Act::Key(Change::Remove(d.what.clone()))));
        }
        let usual = command.filter(|c| c.arg.is_none()).and_then(|c| Shortcut::parse(c.id.get().shortcut));
        if let Some(k) = usual.filter(|k| Some(*k) != now) {
            more.push(Extra::button(format!("Default: {k}"), Act::Key(Change::Try(k))));
        }
        if !more.is_empty() {
            s.gap(4);
            s.buttons(more);
        }
        if let Some(c) = command {
            self.target_lines(c, s);
        }
        s.gap(4);
        s.note(
            "A shortcut works in every application, and is taken away from all of them. TabSpace cannot see the \
             shortcuts that applications use for themselves.",
        );
        s.foot(Look::Button, "Back", Act::Back);
    }

    /// What the new keys would do, and the button that keeps them.
    fn verdict_lines(&self, k: Shortcut, v: &Verdict, s: &mut Sheet<'_>) {
        s.head(&format!("New keys: {k}"));
        match v {
            Verdict::Free => s.report(true, "Nothing else has them."),
            Verdict::Same => s.report(true, "These are the present ones."),
            Verdict::Used(all) => {
                for u in all {
                    let name = self.use_title(u);
                    s.report(false, &format!("\u{201c}{name}\u{201d} has them now, and would be left without any."));
                }
            }
            Verdict::Windows(why) => s.report(false, &format!("Windows keeps these keys: {why}. Choose others.")),
            Verdict::Taken => {
                s.report(false, "Another program has these keys now. They work here only once it gives them back.");
            }
        }
        if let Some(c) = keyboard::altgr_char(k.key).filter(|_| k.ctrl && k.alt && !k.shift && !k.win) {
            s.report(
                false,
                &format!("On this keyboard, AltGr and this key type \u{201c}{c}\u{201d}: it could not be typed."),
            );
        }
        if k.is_common() {
            s.report(false, "Many applications use such keys for themselves: they would not receive them any more.");
        } else if k.win && !matches!(v, Verdict::Windows(_)) {
            s.note("Windows adds shortcuts with the Windows key from time to time: this one may stop working.");
        }
        let word = match v {
            Verdict::Free => "Use these keys",
            Verdict::Used(_) => "Give them to this one",
            Verdict::Taken => "Use them anyway",
            Verdict::Same | Verdict::Windows(_) => return,
        };
        // What takes something away is not the button that Enter presses.
        let look = if *v == Verdict::Free { Look::Main } else { Look::Button };
        s.foot(look, word, Act::Key(Change::Keep));
    }

    /// Shortcuts of the same command to one target, and the way to add one.
    fn target_lines(&self, call: &Call, s: &mut Sheet<'_>) {
        let c = call.id.get();
        if call.arg.is_some() {
            if call.id == Id::RestoreWorkspace {
                s.note(
                    "Only moves windows that are open. To start applications, use \u{201c}Open a workspace\u{201d}.",
                );
            }
            return;
        }
        if matches!(c.takes, Takes::Nothing | Takes::Application) {
            if c.care == Care::Deliberate {
                s.note("This command closes something: choose keys that are hard to press by mistake.");
            }
            return;
        }
        let what = c.takes.title();
        s.head(&format!("For one {what} only"));
        s.note(&format!("The shortcut above asks which {what}. Another one can go straight to it."));
        for b in self.settings.bindings().iter().filter(|b| b.call.id == call.id && b.call.arg.is_some()) {
            let Some(keys) = b.trigger.keys() else { continue };
            let u = Use::Command(b.call.clone());
            let why = self.use_trouble(&u).map(|t| t.1).unwrap_or_default();
            let title = b.call.arg.as_ref().map_or_else(String::new, |a| self.arg_title(call.id, a));
            s.row(symbol(c.category), &title, &why, Some(edit(u)), Vec::new()).keys = keys.to_string();
        }
        s.buttons(vec![Extra::button(format!("Choose a {what}\u{2026}"), Act::Show(Page::Targets(call.id, None)))]);
    }

    /// Everything a shortcut can lead to for this command, wherever the user is.
    pub(super) fn targets(&self, id: Id) -> Vec<Offer> {
        match id.get().takes {
            Takes::Place => (1..=9).map(|n| Offer::new(format!("Tab {n}"), Arg::Place(n))).collect(),
            Takes::Space => {
                let all = self.layout.iter().flat_map(Layout::desktops);
                all.map(|d| Offer::new(self.space_label(d.id), Arg::Space { id: d.id, name: d.name.clone() })).collect()
            }
            Takes::Group | Takes::OtherGroup => self.offers(Id::ActivateGroup, &Context::default()),
            _ => self.offers(id, &Context::default()),
        }
    }

    pub(super) fn targets_page(&self, id: Id, from: Option<Trigger>, s: &mut Sheet<'_>) {
        let c = id.get();
        s.title = format!("Which {}?", c.takes.title());
        s.detail = title_of(c).into();
        let all = self.targets(id);
        if all.is_empty() {
            s.gap(6);
            s.note("There is nothing to choose from now.");
        }
        if let Some(t) = from {
            let act = Act::Input(input_pages::Change::Bind(t, Some(id.into())));
            s.row("\u{e897}", "Ask each time", "Opens the palette to choose", Some(act), Vec::new());
        }
        for o in all {
            let call = Call::with(id, o.arg);
            if let Some(t) = from {
                let act = Act::Input(input_pages::Change::Bind(t, Some(call)));
                s.row(symbol(c.category), &o.title, &o.detail, Some(act), Vec::new());
                continue;
            }
            let what = Use::Command(call);
            let keys = self.keys_text(&what);
            s.row(symbol(c.category), &o.title, &o.detail, Some(edit(what)), Vec::new()).keys = keys;
        }
        if matches!(c.takes, Takes::Group | Takes::OtherGroup | Takes::Tab) {
            s.gap(4);
            s.note("The group is found again after a restart, even with another name, as long as it is restored.");
        }
        s.foot(Look::Button, "Back", Act::Back);
    }

    // --- Changes ------------------------------------------------------------------------------

    pub(super) fn change_keys(&mut self, change: Change) {
        match change {
            Change::Only(o) => {
                if let Some(m) = self.manager.as_mut() {
                    m.only = o;
                }
                self.refresh_manager();
            }
            Change::On(on) => {
                self.set(|s| s.hotkeys = on);
                self.refresh_manager();
            }
            Change::Listen => {
                let on = !listening();
                self.redraft(|d| *d = Draft { listening: on, ..Draft::of(d.what.clone()) });
                self.listen(on);
            }
            Change::Try(k) => {
                self.release_keys();
                self.judged(k);
                self.bind_keys();
                self.refresh_manager();
                self.focus_main();
            }
            Change::Keep => {
                let Some(Draft { what, new: Some((k, v)), .. }) = self.key_draft().cloned() else { return };
                self.set(|s| {
                    if let Verdict::Used(others) = &v {
                        others.iter().for_each(|o| s.give(o, None));
                    }
                    s.give(&what, Some(k));
                });
                self.show_keys(&what);
            }
            Change::Remove(what) => {
                self.set(|s| s.give(&what, None));
                self.show_keys(&what);
            }
            Change::Reset => {
                self.set(Settings::default_shortcuts);
                self.turn_to(Page::Keys);
            }
        }
    }

    /// The list again, on the line of what was just changed.
    fn show_keys(&mut self, what: &Use) {
        self.turn_to(if *what == Use::Gestures { Page::Inputs } else { Page::Keys });
        self.focus_on(&edit(what.clone()));
    }

    fn key_draft(&self) -> Option<&Draft> {
        match self.manager.as_ref().map(|m| &m.page) {
            Some(Page::Key(d)) => Some(d),
            _ => None,
        }
    }

    fn redraft(&mut self, change: impl FnOnce(&mut Draft)) {
        if let Some(Page::Key(d)) = self.manager.as_mut().map(|m| &mut m.page) {
            change(d);
        }
        self.refresh_manager();
    }

    /// Waits for new keys, or not any more. Meanwhile TabSpace has no shortcut: those in use can be pressed too.
    pub(super) fn listen(&mut self, on: bool) {
        if LISTENING.with(|l| l.replace(on)) == on {
            return;
        }
        if on {
            self.release_keys();
        } else {
            self.bind_keys();
        }
    }

    /// The window lost the keyboard, or its page, while it was waiting for keys.
    pub(super) fn stop_listening(&mut self, left: bool) {
        if listening() {
            self.listen(false);
            self.redraft(|d| {
                d.listening = false;
                d.wrong = left.then_some("Something else took the keyboard: these keys may belong to Windows.");
            });
        }
    }

    /// A key was pressed while the page waits for keys.
    pub(super) fn hear(&mut self, vk: u16) {
        let held = keyboard::held();
        if vk == VK_ESCAPE && held == Held::default() {
            return self.stop_listening(false);
        }
        match Shortcut::pressed(held, vk) {
            Pressed::Part => {}
            Pressed::Wrong(why) => self.redraft(|d| d.wrong = Some(why)),
            Pressed::Keys(k) => {
                self.judged(k);
                self.listen(false);
                self.refresh_manager();
                self.focus_main();
            }
        }
    }

    /// Says what these keys would do. The shortcuts of TabSpace must be free at this time, or all would seem taken.
    fn judged(&mut self, k: Shortcut) {
        let Some(what) = self.key_draft().map(|d| d.what.clone()) else { return };
        let digits = matches!(what, Use::TabNumber(_));
        if digits && !(u16::from(b'1')..=u16::from(b'9')).contains(&k.key) {
            return self.redraft(|d| d.wrong = Some("Press the keys together with a digit from 1 to 9."));
        }
        let all: Vec<Shortcut> =
            if digits { (0..9).map(|n| Shortcut { key: u16::from(b'1') + n, ..k }).collect() } else { vec![k] };
        let mut used: Vec<Use> = Vec::new();
        for u in all.iter().flat_map(|k| self.settings.used_by(*k)) {
            let u = if matches!(u, Use::TabNumber(_)) { Use::TabNumber(1) } else { u };
            if u != what && !used.contains(&u) {
                used.push(u);
            }
        }
        let verdict = if let Some(why) = all.iter().find_map(|k| k.kept_by_windows()) {
            Verdict::Windows(why)
        } else if !used.is_empty() {
            Verdict::Used(used)
        } else if self.settings.keys_for(&what) == Some(all[0]) {
            Verdict::Same
        } else if all.iter().all(|k| self.is_free(*k)) {
            Verdict::Free
        } else {
            Verdict::Taken
        };
        self.redraft(|d| *d = Draft { new: Some((all[0], verdict)), ..Draft::of(what) });
    }

    /// Whether Windows would give this shortcut now.
    fn is_free(&self, k: Shortcut) -> bool {
        let free = self.take_keys(TRY, k, false);
        if free {
            // SAFETY: call without pointer on our window; taken just above.
            unsafe { UnregisterHotKey(self.control.hwnd(), TRY) };
        }
        free
    }

    /// A letter typed in the list of the shortcuts.
    pub(super) fn seek_keys(&mut self, change: impl FnOnce(&mut String)) {
        let Some(m) = self.manager.as_mut() else { return };
        change(&mut m.sought);
        self.turn_to(Page::Keys);
        self.focus_first_row();
    }
}
