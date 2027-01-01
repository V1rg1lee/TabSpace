//! What the mouse can start: a corner of the screen where it rests, the wheel on an edge, a movement with a shortcut held.
//!
//! All of it is off until the user turns it on, and then costs a few looks per second at the place of the pointer. No hook
//! stays on the mouse: see [`crate::platform::edge`]. The rules are in [`crate::model::input`].

use super::*;
use crate::model::gesture::{Reader, Reading};
use crate::model::input::{Corner, Dwell, Kind, Notches, Quiet, Roll, Trigger, corner_at, edge_at};
use crate::model::settings::Screens;
use crate::platform::edge::{EdgeWheel, Wanted};
use crate::platform::{identity, keyboard};
use run::Context;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

/// The wheel turned on an edge. Its movement comes with it.
pub(super) const ROLLED: u32 = WM_APP + 9;
/// Escape, borrowed during a gesture together with the keys that are held.
pub(super) const ESCAPE: usize = 3;
/// Size of a corner, in pixels. The pointer stops there by itself.
const CORNER: i32 = 4;
/// The first pixels of an edge belong to the corner.
const CORNER_LENGTH: i32 = 40;
/// Time between two looks: in a corner, while the mouse moves, and once it rests.
const LOOK_CORNER_MS: u32 = 30;
const LOOK_MS: u32 = 80;
const LOOK_REST_MS: u32 = 240;
/// Time without a movement after which the mouse rests.
const REST: Duration = Duration::from_millis(1500);
/// Part of the wait after which the corner says what it is about to do.
const ANNOUNCE: f64 = 0.35;
/// A wheel that spins freely sends dozens of notches: one command at a time.
const ROLL_PAUSE: Duration = Duration::from_millis(160);
/// Parts of a notch older than this are forgotten.
const ROLL_MEMORY: Duration = Duration::from_millis(600);
const GESTURE_LOOK_MS: u32 = 15;

/// Movement in progress, with the shortcut held.
#[derive(Debug)]
struct Gesture {
    keys: Shortcut,
    reader: Reader,
    since: Instant,
    /// Held longer, the keys are held for something else.
    most: Duration,
    ctx: Context,
    /// What was last said on the screen.
    now: Reading,
}

#[derive(Debug, Default)]
pub(super) struct Pointing {
    /// The user wants none of it until the next start.
    pub paused: bool,
    /// Every screen, read again when they change.
    screens: Vec<Rect>,
    on: bool,
    dwell: Dwell,
    /// The words on the screen are about a corner.
    announced: bool,
    edge: Option<(Side, EdgeWheel)>,
    notches: Notches,
    rolled: Option<Instant>,
    notch: Option<Instant>,
    at: Option<(i32, i32)>,
    moved: Option<Instant>,
    gesture: Option<Gesture>,
    /// The application in front is left alone by some of this.
    spared: Option<Quiet>,
    /// Shown to the bench.
    looks: u64,
}

impl Pointing {
    pub fn dump(&self, out: &mut String) {
        let _ = writeln!(
            out,
            "pointing on={} paused={} looks={} hook={} gesture={}",
            self.on,
            self.paused,
            self.looks,
            self.edge.as_ref().is_some_and(|e| e.1.is_on()),
            self.gesture.is_some()
        );
    }
}

/// Where the pointer is on this edge, and beyond it.
fn strip(side: Side, s: Rect) -> Rect {
    const FAR: i32 = 4000;
    let (l, t, r, b) = (s.l + CORNER_LENGTH, s.t + CORNER_LENGTH, s.r - CORNER_LENGTH, s.b - CORNER_LENGTH);
    match side {
        Side::Left => Rect::new(s.l - FAR, t, s.l + 1, b),
        Side::Right => Rect::new(s.r - 1, t, s.r + FAR, b),
        Side::Top => Rect::new(l, s.t - FAR, r, s.t + 1),
        Side::Bottom => Rect::new(l, s.b - 1, r, s.b + FAR),
    }
}

impl App {
    /// What the application of this window must not receive, if the user said so.
    fn quiet_of(&self, w: Win) -> Option<&Quiet> {
        // Nothing to ask Windows for most people.
        if self.settings.quiet().is_empty() {
            return None;
        }
        let app = identity::app_of(root_owner(w))?.key()?;
        self.settings.quiet().iter().find(|q| q.app == app)
    }

    /// Whether the shortcuts, or the gestures, are taken from the application in front.
    pub(super) fn is_spared(&self, kind: Kind) -> bool {
        self.pointing.spared.as_ref().is_some_and(|q| q.has(kind))
    }

    /// Another application is in front, or the list changed. Windows gets the shortcuts back while an application must be
    /// left alone: this is the only way for the application to receive these keys itself.
    pub(super) fn mind_front(&mut self) {
        let kinds = [Kind::Shortcuts, Kind::Gestures];
        let before = kinds.map(|k| self.is_spared(k));
        self.pointing.spared = self.quiet_of(self.front).cloned();
        alt_tab::spare(self.is_spared(Kind::Shortcuts));
        if kinds.map(|k| self.is_spared(k)) != before {
            self.bind_keys();
        }
    }

    /// True if a corner, an edge or a gesture can start something, apart from a pause.
    pub(super) fn has_inputs(&self) -> bool {
        self.looks_at_pointer() || self.settings.inputs.gesture_keys.is_some()
    }

    fn looks_at_pointer(&self) -> bool {
        let s = &self.settings;
        s.bindings().iter().any(|b| match b.trigger {
            Trigger::Corner(_) => s.inputs.corners,
            Trigger::Wheel(..) => s.inputs.edges,
            _ => false,
        })
    }

    /// Starts to look at the pointer, or stops, after a change of the settings or of the screens.
    pub(super) fn watch_pointer(&mut self) {
        let on = !self.pointing.paused && self.looks_at_pointer();
        self.unannounce();
        let p = &mut self.pointing;
        (p.on, p.edge, p.dwell) = (on, None, Dwell::default());
        p.screens = if on { Monitor::all() } else { Vec::new() };
        if on {
            self.arm_shared(Shared::Pointer, LOOK_MS);
        }
    }

    /// Stops everything the mouse can start, or not any more.
    pub(super) fn pause_inputs(&mut self, on: bool) {
        self.pointing.paused = on;
        self.end_gesture(false);
        self.watch_pointer();
        self.bind_keys();
        self.refresh_manager();
    }

    /// Something else is going on: a corner or an edge would be an accident.
    fn is_occupied(&self, (x, y): (i32, i32), kind: Kind) -> bool {
        let front = win::foreground();
        // Nothing is in front while the computer is locked.
        front.0 == 0
            || win::mouse_held()
            || self.menu_open
            || key_pages::listening()
            || front.covers_screen()
            || self.quiet_of(front).is_some_and(|q| q.has(kind))
            || win::top_at(x, y, &[])
                .is_some_and(|w| w.covers_screen() || self.quiet_of(w).is_some_and(|q| q.has(kind)))
    }

    pub(super) fn look_at_pointer(&mut self) -> Option<Menu> {
        // SAFETY: timer set by `arm_shared` on this window.
        unsafe { KillTimer(self.control.hwnd(), Shared::Pointer as usize) };
        if !self.pointing.on {
            return None;
        }
        let now = self.born.elapsed().as_millis() as u64;
        let at = win::pointer();
        let p = &mut self.pointing;
        p.looks += 1;
        if at != p.at {
            (p.at, p.moved) = (at, Some(Instant::now()));
        }
        let main_only = self.settings.inputs.screens == Screens::Main;
        // The main screen is the one where the coordinates start.
        let screen = at.and_then(|(x, y)| p.screens.iter().copied().find(|s| s.contains(x, y)));
        let here = at.zip(screen).filter(|(_, s)| !main_only || (s.l, s.t) == (0, 0));

        let call = self.look_at_corner(now, here.map(|h| h.0));
        self.look_at_edge(here);

        let p = &self.pointing;
        let resting = p.moved.is_none_or(|t| t.elapsed() > REST);
        let busy = p.dwell.progress(now, 1).is_some();
        let next = match (busy, resting) {
            (true, _) => LOOK_CORNER_MS,
            (_, false) => LOOK_MS,
            _ => LOOK_REST_MS,
        };
        self.arm_shared(Shared::Pointer, next);
        self.run_by_pointer(&call?, &self.context(), Source::Corner)
    }

    /// What the corner under the pointer starts, once it has rested there.
    fn look_at_corner(&mut self, now: u64, at: Option<(i32, i32)>) -> Option<Call> {
        let i = &self.settings.inputs;
        let (delay, keys) = (u64::from(i.corner_delay), i.corner_keys);
        let p = &self.pointing;
        let place = at
            .filter(|_| i.corners)
            .and_then(|at| corner_at(at, &p.screens, p.dwell.reach(CORNER)))
            .filter(|c| self.settings.started_by(Trigger::Corner(c.1)).is_some());
        let free = place.is_none() || at.is_some_and(|at| !self.is_occupied(at, Kind::Corners));
        let ready = place.is_some() && keyboard::held_now() == keys;
        let fired = self.pointing.dwell.step(now, place, ready, free, delay);
        if let Some(c) = fired {
            self.unannounce();
            return self.settings.started_by(Trigger::Corner(c)).cloned();
        }
        let waiting =
            place.filter(|_| ready && self.pointing.dwell.progress(now, delay).is_some_and(|d| d >= ANNOUNCE));
        match waiting {
            Some((_, c)) if !self.pointing.announced => self.foretell(c),
            None => self.unannounce(),
            _ => {}
        }
        None
    }

    fn foretell(&mut self, c: Corner) {
        let Some(call) = self.settings.started_by(Trigger::Corner(c)).cloned() else { return };
        let text = self.use_title(&Use::Command(call));
        self.say_in(c, &text);
        self.pointing.announced = true;
    }
    fn unannounce(&mut self) {
        if mem::take(&mut self.pointing.announced) {
            self.hint = None;
        }
    }

    /// Takes the wheel while the pointer is on an edge that does something.
    fn look_at_edge(&mut self, here: Option<((i32, i32), Rect)>) {
        let started = |side, roll| self.settings.started_by(Trigger::Wheel(side, roll)).is_some();
        let i = &self.settings.inputs;
        let found = here.filter(|_| i.edges).and_then(|(at, s)| {
            let side = edge_at(at, &self.pointing.screens, CORNER_LENGTH)?;
            let (up, down) = (started(side, Roll::Up), started(side, Roll::Down));
            ((up || down) && !self.is_occupied(at, Kind::Edges)).then_some((side, s, up, down))
        });
        let Some((side, s, up, down)) = found else {
            self.pointing.edge = None;
            return;
        };
        if self.pointing.edge.as_ref().is_some_and(|e| e.0 == side && e.1.is_on()) {
            return;
        }
        let wanted = Wanted { strip: strip(side, s), keys: i.edge_keys, up, down, to: self.control, message: ROLLED };
        self.pointing.notches = Notches::default();
        self.pointing.edge = EdgeWheel::watch(wanted).map(|w| (side, w));
    }

    /// The wheel turned on the edge that is being watched.
    pub(super) fn on_rolled(&mut self, delta: i32) -> Option<Menu> {
        let p = &mut self.pointing;
        let side = p.edge.as_ref()?.0;
        let now = Instant::now();
        if p.notch.replace(now).is_some_and(|t| now - t > ROLL_MEMORY) {
            p.notches = Notches::default();
        }
        let roll = p.notches.add(delta)?;
        if p.rolled.is_some_and(|t| now - t < ROLL_PAUSE) {
            return None;
        }
        p.rolled = Some(now);
        let call = self.settings.started_by(Trigger::Wheel(side, roll)).cloned()?;
        self.run_by_pointer(&call, &self.context(), Source::Edge)
    }

    // --- Gestures -----------------------------------------------------------------------------

    /// The shortcut of the gestures was pressed: the movement counts from here.
    pub(super) fn begin_gesture(&mut self) {
        let (Some(keys), Some(from)) = (self.settings.inputs.gesture_keys, win::pointer()) else { return };
        if self.pointing.gesture.is_some() {
            return;
        }
        let dpi = Monitor::at_point(from.0, from.1).dpi;
        let least = scale(self.settings.inputs.gesture_distance, dpi);
        self.take_keys(ESCAPE as i32, Shortcut { key: VK_ESCAPE, ..keys }, false);
        let i = &self.settings.inputs;
        let (reader, most) = (Reader::new(from, least, i.gesture_care), Duration::from_millis(i.gesture_time.into()));
        let (since, ctx) = (Instant::now(), self.context());
        self.pointing.gesture = Some(Gesture { keys, reader, since, most, ctx, now: Reading::Nothing });
        self.arm_shared(Shared::Gesture, GESTURE_LOOK_MS);
    }

    /// Follows the movement until the keys are released.
    pub(super) fn look_at_gesture(&mut self) -> Option<Menu> {
        // SAFETY: timer set by `arm_shared` on this window.
        unsafe { KillTimer(self.control.hwnd(), Shared::Gesture as usize) };
        let g = self.pointing.gesture.as_mut()?;
        let at = win::pointer().filter(|_| !win::mouse_held() && g.since.elapsed() < g.most);
        let Some(at) = at else {
            self.end_gesture(false);
            return None;
        };
        let now = g.reader.at(at);
        let changed = mem::replace(&mut g.now, now) != now;
        if !keyboard::is_held(g.keys) {
            return self.end_gesture(true);
        }
        if changed {
            match now {
                Reading::Nothing => self.hint = None,
                Reading::Unclear => self.say(tr!("inputs.gesture-unclear")),
                Reading::Shape(shape) => {
                    let call = self.settings.started_by(Trigger::Gesture(shape)).cloned();
                    let does = call.map_or_else(
                        || tr!("inputs.direction-free").to_owned(),
                        |call| self.use_title(&Use::Command(call)),
                    );
                    self.say(&format!("{}  {does}", bidi::technical(&shape.arrows())));
                }
            }
        }
        self.arm_shared(Shared::Gesture, GESTURE_LOOK_MS);
        None
    }

    /// `keep`: does what the movement says.
    pub(super) fn end_gesture(&mut self, keep: bool) -> Option<Menu> {
        let g = self.pointing.gesture.take()?;
        // SAFETY: call without pointer on our window.
        unsafe { UnregisterHotKey(self.control.hwnd(), ESCAPE as i32) };
        self.hint = None;
        let Reading::Shape(shape) = g.now else { return None };
        let call = self.settings.started_by(Trigger::Gesture(shape)).filter(|_| keep).cloned()?;
        self.run_by_pointer(&call, &g.ctx, Source::Gesture)
    }

    fn run_by_pointer(&mut self, call: &Call, ctx: &Context, by: Source) -> Option<Menu> {
        win::claim_front();
        let ran = self.run(call, ctx, by);
        self.after(ran)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_of_an_edge_goes_beyond_it_and_not_inside() {
        let s = Rect::new(0, 0, 1920, 1080);
        for (side, on, inside) in [
            (Side::Left, (-30, 500), (1, 500)),
            (Side::Right, (1950, 500), (1918, 500)),
            (Side::Top, (900, -8), (900, 1)),
            (Side::Bottom, (900, 1090), (900, 1078)),
        ] {
            let r = strip(side, s);
            assert!(r.contains(on.0, on.1) && !r.contains(inside.0, inside.1), "{side:?}");
        }
        assert!(!strip(Side::Left, s).contains(0, 10), "the corner has its own use");
    }
}
