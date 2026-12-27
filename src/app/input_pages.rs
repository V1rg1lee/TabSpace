//! Manager: the pages about the corners, the edges and the gestures.

use super::*;
use crate::model::command::{ALL, Takes};
use crate::model::input::{Binding, Corner, Held, Kind, Quiet, Roll, Trigger, Way};
use crate::model::settings::Screens;
use crate::platform::identity;
use manager::{Extra, Look, Sheet};
use overview::shown_name;
use pages::{Act, Page};
use palette::symbol;

const MOUSE: &str = "\u{e962}";

/// Change to what the mouse can start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    Corners(bool),
    /// Time to rest in a corner, in milliseconds.
    Delay(u32),
    CornerKeys(Held),
    Edges(bool),
    EdgeKeys(Held),
    Screens(Screens),
    Distance(i32),
    /// What starts from there, or nothing.
    Bind(Trigger, Option<Call>),
    /// This application is left alone by this kind of input, or not any more.
    Quiet(String, Kind, bool),
    Resume,
}

const DELAYS: [(&str, u32); 4] = [("Short", 250), ("Normal", 400), ("Long", 700), ("Very long", 1200)];
const DISTANCES: [(&str, i32); 3] = [("Short", 50), ("Normal", 80), ("Long", 160)];
/// Keys to hold that a hand does without looking.
const KEYS: [(&str, Held); 5] = [
    ("Nothing", Held { ctrl: false, alt: false, shift: false, win: false }),
    ("Ctrl", Held { ctrl: true, alt: false, shift: false, win: false }),
    ("Alt", Held { ctrl: false, alt: true, shift: false, win: false }),
    ("Shift", Held { ctrl: false, alt: false, shift: true, win: false }),
    ("Ctrl+Alt", Held { ctrl: true, alt: true, shift: false, win: false }),
];

const KINDS: [(Kind, &str, &str); 4] = [
    (Kind::Shortcuts, "Shortcuts", "While it is in front, it receives all the keys itself."),
    (Kind::Corners, "Corners", "They do nothing while it is in front or under the pointer."),
    (Kind::Edges, "Edges", "It keeps the wheel for itself."),
    (Kind::Gestures, "Gestures", "It receives the keys of the gestures itself."),
];

/// Corner, edge or gesture, as its line says it.
fn trigger_title(t: Trigger) -> String {
    match t {
        Trigger::Keys(k) => k.to_string(),
        Trigger::Corner(Corner::TopLeft) => "Top left corner".into(),
        Trigger::Corner(Corner::TopRight) => "Top right corner".into(),
        Trigger::Corner(Corner::BottomLeft) => "Bottom left corner".into(),
        Trigger::Corner(Corner::BottomRight) => "Bottom right corner".into(),
        Trigger::Wheel(side, roll) => {
            let side = match side {
                Side::Top => "Top",
                Side::Bottom => "Bottom",
                Side::Left => "Left",
                Side::Right => "Right",
            };
            format!("{side} edge, wheel {}", if roll == Roll::Up { "up" } else { "down" })
        }
        Trigger::Gesture(w) => match w {
            Way::Left => "Move left",
            Way::Right => "Move right",
            Way::Up => "Move up",
            Way::Down => "Move down",
        }
        .into(),
    }
}

/// Buttons of which one is chosen. A value written by hand is shown too.
fn choices<T: Copy + PartialEq>(all: &[(&str, T)], now: T, own: String, act: impl Fn(T) -> Change) -> Vec<Extra> {
    let mut out: Vec<Extra> =
        all.iter().map(|(text, v)| Extra::toggle(*v == now, *text, Act::Input(act(*v)))).collect();
    if !all.iter().any(|a| a.1 == now) {
        out.push(Extra::toggle(true, own, Act::Input(act(now))));
    }
    out
}

impl App {
    fn trigger_row(&self, t: Trigger, s: &mut Sheet<'_>) {
        let call = self.settings.started_by(t).cloned();
        let text = call.map_or_else(|| "Nothing".to_owned(), |c| self.use_title(&Use::Command(c)));
        s.row(MOUSE, &trigger_title(t), &text, Some(Act::Show(Page::Start(t))), Vec::new());
    }

    pub(super) fn inputs_page(&self, s: &mut Sheet<'_>) {
        let i = &self.settings.inputs;
        s.title = "Corners, edges and gestures".into();
        s.detail = "What the mouse can start. All of it is off until you turn it on.".into();
        if self.pointing.paused {
            s.report(false, "Everything here is paused.");
            s.buttons(vec![Extra::button("Resume", Act::Input(Change::Resume))]);
        }
        s.head("Corners of the screen");
        let text = "The pointer rests in a corner";
        s.toggle(i.corners, text, "Never while something is dragged, nor over a game or a film.", {
            Act::Input(Change::Corners(!i.corners))
        });
        if i.corners {
            Corner::ALL.iter().for_each(|c| self.trigger_row(Trigger::Corner(c.1), s));
            s.note("Time to rest there:");
            s.buttons(choices(&DELAYS, i.corner_delay, format!("{} ms", i.corner_delay), Change::Delay));
            s.note("Keys to hold:");
            s.buttons(choices(&KEYS, i.corner_keys, i.corner_keys.to_string(), Change::CornerKeys));
        }
        s.head("Edges of the screen");
        let text = "The wheel turns with the pointer against an edge";
        s.toggle(i.edges, text, "The window under the pointer does not scroll then.", {
            Act::Input(Change::Edges(!i.edges))
        });
        if i.edges {
            for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
                Roll::ALL.iter().for_each(|r| self.trigger_row(Trigger::Wheel(side, r.1), s));
            }
            s.note("Keys to hold:");
            s.buttons(choices(&KEYS, i.edge_keys, i.edge_keys.to_string(), Change::EdgeKeys));
        }
        if i.corners || i.edges {
            s.head("Screens");
            let all = [("All of them", Screens::All), ("Only the main one", Screens::Main)];
            s.buttons(choices(&all, i.screens, String::new(), Change::Screens));
            s.note("Where two screens touch, the pointer goes through: this is neither an edge nor a corner.");
        }
        s.head("Gestures");
        let keys = self.keys_text(&Use::Gestures);
        let detail = "Hold them, move the mouse, release them. Esc cancels.";
        let text = if keys.is_empty() { "Choose the keys to hold\u{2026}" } else { "Keys to hold" };
        s.row("\u{e765}", text, detail, Some(key_pages::edit(Use::Gestures)), Vec::new()).keys = keys;
        if i.gesture_keys.is_some() {
            Way::ALL.iter().for_each(|w| self.trigger_row(Trigger::Gesture(w.1), s));
            s.note("Length of the movement:");
            let own = format!("{} pixels", i.gesture_distance);
            s.buttons(choices(&DISTANCES, i.gesture_distance, own, Change::Distance));
        }
        s.head("Applications");
        let n = self.settings.quiet().len();
        let detail = if n == 0 { "None is left alone.".into() } else { format!("{n} left alone by some of this") };
        s.row("\u{e737}", "Applications left alone", &detail, Some(Act::Show(Page::Alone)), Vec::new());
        s.foot(Look::Button, "Keyboard shortcuts\u{2026}", Act::Show(Page::Keys));
    }

    /// Those that have a window, and those already chosen.
    pub(super) fn alone_page(&self, s: &mut Sheet<'_>) {
        s.title = "Applications left alone".into();
        s.detail = "By the shortcuts, corners, edges and gestures. Their windows can still be grouped.".into();
        let label = |key: &str| shown_name(key.strip_suffix(".exe").unwrap_or(key));
        let mut all: Vec<(String, String)> =
            self.settings.quiet().iter().map(|q| (label(&q.app), q.app.clone())).collect();
        for w in win::applications().into_iter().filter(|w| isolation::may_touch(*w)) {
            let Some(id) = identity::app_of(w) else { continue };
            let Some(key) = id.key().filter(|k| !all.iter().any(|a| a.1 == *k)) else { continue };
            all.push((shown_name(&id.label()), key));
        }
        all.sort_by_cached_key(|a| a.0.to_lowercase());
        s.gap(6);
        for (name, key) in all {
            let q = self.settings.quiet().iter().find(|q| q.app == key);
            let by: Vec<&str> = KINDS.iter().filter(|k| q.is_some_and(|q| q.has(k.0))).map(|k| k.1).collect();
            let detail =
                if by.is_empty() { "Receives everything".into() } else { format!("Without: {}", by.join(", ")) };
            let symbol = if by.is_empty() { "\u{e737}" } else { "\u{e73e}" };
            s.row(symbol, &name, &detail, Some(Act::Show(Page::Quiet(key))), Vec::new());
        }
        s.note("Open an application first if it is not in the list.");
        s.foot(Look::Button, "Back", Act::Back);
    }

    pub(super) fn quiet_page(&self, app: &str, s: &mut Sheet<'_>) {
        s.title = shown_name(app.strip_suffix(".exe").unwrap_or(app));
        s.detail = "Leave this application alone by:".into();
        s.gap(6);
        for (kind, text, detail) in KINDS {
            let on = self.settings.is_quiet(app, kind);
            s.toggle(on, text, detail, Act::Input(Change::Quiet(app.to_owned(), kind, !on)));
        }
        s.foot(Look::Button, "Back", Act::Back);
    }

    /// What a corner, an edge or a gesture starts.
    pub(super) fn start_page(&self, t: Trigger, s: &mut Sheet<'_>) {
        let now = self.settings.started_by(t);
        s.title = trigger_title(t);
        s.detail = now.map_or_else(|| "Starts nothing.".into(), |c| self.use_title(&Use::Command(c.clone())));
        s.gap(6);
        s.row("\u{e711}", "Nothing", "", Some(Act::Input(Change::Bind(t, None))), Vec::new());
        let mut part = None;
        // What closes something never starts by accident.
        for c in ALL.iter().filter(|c| c.takes != Takes::Application && Binding::new(t, c.id.into()).is_some()) {
            if part.replace(c.category) != Some(c.category) {
                s.head(c.category.title());
            }
            let act = if c.takes == Takes::Nothing {
                Act::Input(Change::Bind(t, Some(c.id.into())))
            } else {
                Act::Show(Page::Targets(c.id, Some(t)))
            };
            let row = s.row(symbol(c.category), key_pages::title_of(c), c.about, Some(act), Vec::new());
            if now.is_some_and(|n| n.id == c.id) {
                row.keys = "Now".into();
            }
        }
        s.foot(Look::Button, "Back", Act::Back);
    }

    pub(super) fn change_inputs(&mut self, change: Change) {
        match change {
            Change::Corners(on) => self.set(|s| s.inputs.corners = on),
            Change::Delay(ms) => self.set(|s| s.inputs.corner_delay = ms),
            Change::CornerKeys(k) => self.set(|s| s.inputs.corner_keys = k),
            Change::Edges(on) => self.set(|s| s.inputs.edges = on),
            Change::EdgeKeys(k) => self.set(|s| s.inputs.edge_keys = k),
            Change::Screens(x) => self.set(|s| s.inputs.screens = x),
            Change::Distance(d) => self.set(|s| s.inputs.gesture_distance = d),
            Change::Bind(t, call) => {
                self.set(|s| match call.and_then(|c| Binding::new(t, c)) {
                    Some(b) => s.bind(b),
                    None => s.unbind(t),
                });
                self.turn_to(Page::Inputs);
                return self.focus_on(&Act::Show(Page::Start(t)));
            }
            Change::Quiet(app, kind, on) => self.set(|s| {
                let mut q = s.quiet().iter().find(|q| q.app == app).cloned().unwrap_or_else(|| Quiet::new(&app, &[]));
                q.set(kind, on);
                s.set_quiet(q);
            }),
            Change::Resume => return self.pause_inputs(false),
        }
        self.refresh_manager();
    }
}
