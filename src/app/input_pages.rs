//! Manager: the pages about the corners, the edges and the gestures.

#![forbid(unsafe_code)]

use super::*;
use crate::model::command::{ALL, Takes};
use crate::model::gesture::{self, Care as Straight, Shape, Way};
use crate::model::input::{Binding, Corner, Held, Kind, Quiet, Roll, Trigger};
use crate::model::settings::Screens;
use crate::model::text;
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
    Gestures(bool),
    Screens(Screens),
    Distance(i32),
    Straight(Straight),
    /// Time left to a gesture, in milliseconds.
    Time(u32),
    /// What starts from there, or nothing.
    Bind(Trigger, Option<Call>),
    /// This application is left alone by this kind of input, or not any more.
    Quiet(String, Kind, bool),
    Resume,
}

const DELAYS: [(&str, u32); 4] = [
    ("inputs.delay.short", 250),
    ("inputs.delay.normal", 400),
    ("inputs.delay.long", 700),
    ("inputs.delay.very-long", 1200),
];
const DISTANCES: [(&str, i32); 3] =
    [("inputs.distance.short", 50), ("inputs.distance.normal", 80), ("inputs.distance.long", 160)];
const STRAIGHT: [(&str, Straight); 3] = [
    ("inputs.straight.loose", Straight::Loose),
    ("inputs.straight.normal", Straight::Normal),
    ("inputs.straight.strict", Straight::Strict),
];
const TIMES: [(&str, u32); 3] = [("inputs.time.short", 2000), ("inputs.time.normal", 4000), ("inputs.time.long", 8000)];
/// Keys to hold that a hand does without looking.
const KEYS: [(&str, Held); 5] = [
    ("inputs.hold.nothing", Held { ctrl: false, alt: false, shift: false, win: false }),
    ("Ctrl", Held { ctrl: true, alt: false, shift: false, win: false }),
    ("Alt", Held { ctrl: false, alt: true, shift: false, win: false }),
    ("Shift", Held { ctrl: false, alt: false, shift: true, win: false }),
    ("Ctrl+Alt", Held { ctrl: true, alt: true, shift: false, win: false }),
];

const KINDS: [(Kind, &str, &str); 4] = [
    (Kind::Shortcuts, "quiet.shortcuts.name", "quiet.shortcuts.about"),
    (Kind::Corners, "quiet.corners.name", "quiet.corners.about"),
    (Kind::Edges, "quiet.edges.name", "quiet.edges.about"),
    (Kind::Gestures, "quiet.gestures.name", "quiet.gestures.about"),
];

/// Corner, edge or gesture, as its line says it.
fn trigger_title(t: Trigger) -> String {
    match t {
        Trigger::Keys(k) => bidi::technical(&k.to_string()).into_owned(),
        Trigger::Corner(Corner::TopLeft) => tr!("inputs.corner.top-left").into(),
        Trigger::Corner(Corner::TopRight) => tr!("inputs.corner.top-right").into(),
        Trigger::Corner(Corner::BottomLeft) => tr!("inputs.corner.bottom-left").into(),
        Trigger::Corner(Corner::BottomRight) => tr!("inputs.corner.bottom-right").into(),
        Trigger::Wheel(side, roll) => {
            let up = roll == Roll::Up;
            match side {
                Side::Top if up => tr!("inputs.wheel.top-up"),
                Side::Top => tr!("inputs.wheel.top-down"),
                Side::Bottom if up => tr!("inputs.wheel.bottom-up"),
                Side::Bottom => tr!("inputs.wheel.bottom-down"),
                Side::Left if up => tr!("inputs.wheel.left-up"),
                Side::Left => tr!("inputs.wheel.left-down"),
                Side::Right if up => tr!("inputs.wheel.right-up"),
                Side::Right => tr!("inputs.wheel.right-down"),
            }
            .into()
        }
        Trigger::Gesture(shape) => gesture_title(shape),
    }
}

/// The arrows, and the same in words for those who do not see them.
fn gesture_title(shape: Shape) -> String {
    let words: Vec<&str> = shape
        .ways()
        .map(|w| match w {
            Way::Left => tr!("inputs.gesture.left"),
            Way::Right => tr!("inputs.gesture.right"),
            Way::Up => tr!("inputs.gesture.up"),
            Way::Down => tr!("inputs.gesture.down"),
        })
        .collect();
    if let [one] = words[..] {
        return one.into();
    }
    format!("{}  {}", bidi::technical(&shape.arrows()), text::list(&words))
}

/// Buttons of which one is chosen. A value written by hand is shown too.
fn choices<T: Copy + PartialEq>(
    all: &[(&'static str, T)],
    now: T,
    own: String,
    act: impl Fn(T) -> Change,
) -> Vec<Extra> {
    // The names of the keys of the keyboard are no texts.
    let said = |t: &'static str| if t.starts_with("inputs.") { text::text(t) } else { t };
    let mut out: Vec<Extra> = all.iter().map(|(t, v)| Extra::toggle(*v == now, said(t), Act::Input(act(*v)))).collect();
    if !all.iter().any(|a| a.1 == now) {
        out.push(Extra::toggle(true, own, Act::Input(act(now))));
    }
    out
}

impl App {
    fn trigger_row(&self, t: Trigger, s: &mut Sheet<'_>) {
        let call = self.settings.started_by(t).cloned();
        let text = call.map_or_else(|| tr!("inputs.starts-nothing").to_owned(), |c| self.use_title(&Use::Command(c)));
        s.row(MOUSE, &trigger_title(t), &text, Some(Act::Show(Page::Start(t))), Vec::new());
    }

    pub(super) fn inputs_page(&self, s: &mut Sheet<'_>) {
        let i = &self.settings.inputs;
        s.title = tr!("inputs.title").into();
        s.detail = tr!("inputs.detail").into();
        if self.pointing.paused {
            s.report(false, tr!("inputs.paused"));
            s.buttons(vec![Extra::button(tr!("inputs.resume"), Act::Input(Change::Resume))]);
        }
        s.head(tr!("inputs.corners.head"));
        let text = tr!("inputs.corners.toggle");
        s.toggle(i.corners, text, tr!("inputs.corners.detail"), Act::Input(Change::Corners(!i.corners)));
        if i.corners {
            Corner::ALL.iter().for_each(|c| self.trigger_row(Trigger::Corner(c.1), s));
            s.note(tr!("inputs.corners.delay"));
            s.buttons(choices(
                &DELAYS,
                i.corner_delay,
                ui_tr!("inputs.milliseconds", count = i.corner_delay),
                Change::Delay,
            ));
            s.note(tr!("inputs.keys-to-hold"));
            s.buttons(choices(&KEYS, i.corner_keys, i.corner_keys.to_string(), Change::CornerKeys));
        }
        s.head(tr!("inputs.edges.head"));
        let text = tr!("inputs.edges.toggle");
        s.toggle(i.edges, text, tr!("inputs.edges.detail"), Act::Input(Change::Edges(!i.edges)));
        if i.edges {
            for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
                Roll::ALL.iter().for_each(|r| self.trigger_row(Trigger::Wheel(side, r.1), s));
            }
            s.note(tr!("inputs.keys-to-hold"));
            s.buttons(choices(&KEYS, i.edge_keys, i.edge_keys.to_string(), Change::EdgeKeys));
        }
        if i.corners || i.edges {
            s.head(tr!("inputs.screens.head"));
            let all = [(tr!("inputs.screens.all"), Screens::All), (tr!("inputs.screens.main"), Screens::Main)];
            s.buttons(choices(&all, i.screens, String::new(), Change::Screens));
            s.note(tr!("inputs.screens.note"));
        }
        s.head(tr!("inputs.gestures.head"));
        let on = i.gesture_keys.is_some();
        let text = tr!("inputs.gestures.toggle");
        s.toggle(on, text, tr!("inputs.gestures.what"), Act::Input(Change::Gestures(!on)));
        let keys = self.keys_text(&Use::Gestures);
        let detail = tr!("inputs.gestures.detail");
        let text = if keys.is_empty() { tr!("inputs.gestures.choose-keys") } else { tr!("inputs.gestures.keys") };
        s.row("\u{e765}", text, detail, Some(key_pages::edit(Use::Gestures)), Vec::new()).keys = keys;
        if on {
            Way::ALL.iter().for_each(|w| self.trigger_row(Trigger::Gesture(w.1.into()), s));
            let several = |t: &Trigger| matches!(t, Trigger::Gesture(shape) if shape.len() > 1);
            let drawn = self.settings.bindings().iter().map(|b| b.trigger).filter(several);
            drawn.for_each(|t| self.trigger_row(t, s));
            let draw = Act::Show(Page::Draw(None));
            s.row("\u{e710}", tr!("inputs.draw"), tr!("inputs.draw.detail"), Some(draw), Vec::new());
            s.note(tr!("inputs.gestures.length"));
            let own = ui_tr!("inputs.pixels", count = i.gesture_distance);
            s.buttons(choices(&DISTANCES, i.gesture_distance, own, Change::Distance));
            s.note(tr!("inputs.gestures.straight"));
            s.buttons(choices(&STRAIGHT, i.gesture_care, String::new(), Change::Straight));
            s.note(tr!("inputs.gestures.time"));
            let own = ui_tr!("inputs.milliseconds", count = i.gesture_time);
            s.buttons(choices(&TIMES, i.gesture_time, own, Change::Time));
            s.note(tr!("inputs.gestures.doubt"));
        }
        s.head(tr!("quiet.head"));
        let n = self.settings.quiet().len();
        let detail = if n == 0 { tr!("quiet.none").into() } else { ui_trn!("quiet.count", n) };
        s.row("\u{e737}", tr!("quiet.open"), &detail, Some(Act::Show(Page::Alone)), Vec::new());
        s.foot(Look::Button, tr!("inputs.open-shortcuts"), Act::Show(Page::Keys));
    }

    /// A gesture of several movements, made by adding one after the other.
    pub(super) fn draw_page(&self, shape: Option<Shape>, s: &mut Sheet<'_>) {
        s.title = tr!("inputs.draw.title").into();
        s.detail = shape.map_or_else(|| tr!("inputs.draw.empty").into(), gesture_title);
        s.gap(6);
        let add = |w: Way| match shape {
            None => Some(w.into()),
            Some(shape) => shape.then(w),
        };
        for (_, w) in Way::ALL {
            if let Some(next) = add(w) {
                let one = Shape::from(w);
                let text = format!("{}  {}", bidi::technical(&one.arrows()), gesture_title(one));
                s.row("\u{e710}", &text, "", Some(Act::Show(Page::Draw(Some(next)))), Vec::new());
            }
        }
        if let Some(shape) = shape {
            s.row("\u{e7a7}", tr!("inputs.draw.undo"), "", Some(Act::Show(Page::Draw(shape.shorter()))), Vec::new());
            if shape.len() == gesture::MOST {
                s.note(tr!("inputs.draw.full"));
            }
            s.foot(Look::Main, tr!("inputs.draw.choose"), Act::Show(Page::Start(Trigger::Gesture(shape))));
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    /// Those that have a window, and those already chosen.
    pub(super) fn alone_page(&self, s: &mut Sheet<'_>) {
        s.title = tr!("quiet.title").into();
        s.detail = tr!("quiet.detail").into();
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
            let by: Vec<&str> =
                KINDS.iter().filter(|k| q.is_some_and(|q| q.has(k.0))).map(|k| text::text(k.1)).collect();
            let detail = if by.is_empty() {
                tr!("quiet.receives-everything").into()
            } else {
                tr!("quiet.without", list = text::list(&by))
            };
            let symbol = if by.is_empty() { "\u{e737}" } else { "\u{e73e}" };
            s.row(symbol, &name, &detail, Some(Act::Show(Page::Quiet(key))), Vec::new());
        }
        s.note(tr!("common.open-first"));
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    pub(super) fn quiet_page(&self, app: &str, s: &mut Sheet<'_>) {
        s.title = shown_name(app.strip_suffix(".exe").unwrap_or(app));
        s.detail = tr!("quiet.leave-alone-by").into();
        s.gap(6);
        for (kind, text, detail) in KINDS.map(|k| (k.0, text::text(k.1), text::text(k.2))) {
            let on = self.settings.is_quiet(app, kind);
            s.toggle(on, text, detail, Act::Input(Change::Quiet(app.to_owned(), kind, !on)));
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    /// What a corner, an edge or a gesture starts.
    pub(super) fn start_page(&self, t: Trigger, s: &mut Sheet<'_>) {
        let now = self.settings.started_by(t);
        s.title = trigger_title(t);
        s.detail = now
            .map_or_else(|| tr!("inputs.starts-nothing-detail").into(), |c| self.use_title(&Use::Command(c.clone())));
        s.gap(6);
        s.row("\u{e711}", tr!("inputs.starts-nothing"), "", Some(Act::Input(Change::Bind(t, None))), Vec::new());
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
            let row = s.row(symbol(c.category), key_pages::title_of(c), c.about(), Some(act), Vec::new());
            if now.is_some_and(|n| n.id == c.id) {
                row.keys = tr!("inputs.now").into();
            }
        }
        s.foot(Look::Button, tr!("common.back"), Act::Back);
    }

    pub(super) fn change_inputs(&mut self, change: Change) {
        match change {
            Change::Corners(on) => self.set(|s| s.inputs.corners = on),
            Change::Delay(ms) => self.set(|s| s.inputs.corner_delay = ms),
            Change::CornerKeys(k) => self.set(|s| s.inputs.corner_keys = k),
            Change::Edges(on) => self.set(|s| s.inputs.edges = on),
            Change::EdgeKeys(k) => self.set(|s| s.inputs.edge_keys = k),
            Change::Gestures(on) => self.set(|s| s.switch_gestures(on)),
            Change::Screens(x) => self.set(|s| s.inputs.screens = x),
            Change::Distance(d) => self.set(|s| s.inputs.gesture_distance = d),
            Change::Straight(c) => self.set(|s| s.inputs.gesture_care = c),
            Change::Time(ms) => self.set(|s| s.inputs.gesture_time = ms),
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
