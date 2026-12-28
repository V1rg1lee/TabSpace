//! Moves several windows of other programs together, so that the screen never shows one ahead of another.
//!
//! Windows can place several windows in one step (`DeferWindowPos`), and then they change on the screen in the same
//! picture. That step waits for every application, so it runs on a thread of its own, never on the one that draws the
//! bar. Only the latest places count: while a step is in progress, new places replace each other.
//!
//! A frozen application would hold the step, and all the windows with it. After [`STALL`], the step is left behind and
//! each window gets its own thread: the frozen one then holds only itself. Measured in docs/research/split-view.md.

use super::window::Win;
use crate::model::geom::Rect;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};
use std::{mem, ptr};
use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, PostMessageW, SET_WINDOW_POS_FLAGS, SWP_NOACTIVATE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
};

/// Longest wait for a common step. Slow applications answer well within it; it is seen once when one is frozen.
const STALL: Duration = Duration::from_millis(150);
/// Longest wait for a window moved on its own thread before the others go on without it.
const LATE: Duration = Duration::from_millis(60);

/// A window and the whole rectangle, invisible borders included, where it must be.
pub type Place = (Win, Rect);

#[derive(Debug, Default)]
struct Wanted {
    /// Grows with each change.
    step: u64,
    places: Vec<Place>,
    /// Last step carried out for every window that answers.
    done: u64,
    /// The common step was left behind: an application does not answer.
    apart: bool,
    end: bool,
}

#[derive(Debug, Default)]
struct Shared {
    wanted: Mutex<Wanted>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Wanted> {
        self.wanted.lock().expect("lock poisoned")
    }
    /// Waits for places newer than `seen`. None once the end is asked for and nothing is left to do.
    fn after(&self, seen: u64) -> Option<(u64, Vec<Place>)> {
        let mut w = self.lock();
        while w.step <= seen {
            if w.end {
                return None;
            }
            w = self.changed.wait(w).expect("lock poisoned");
        }
        Some((w.step, w.places.clone()))
    }
}

/// Who is told, by a message without content, that the windows have reached the last places.
#[derive(Debug, Clone, Copy)]
pub struct Told {
    pub win: Win,
    pub message: u32,
}

impl Told {
    fn tell(self) {
        // SAFETY: message without pointer; no effect if the window no longer exists.
        unsafe { PostMessageW(self.win.hwnd(), self.message, 0, 0) };
    }
}

/// Movement in progress. Dropping it does not wait: the last places are still carried out.
#[derive(Debug)]
pub struct Carrier {
    shared: Arc<Shared>,
}

impl Drop for Carrier {
    fn drop(&mut self) {
        self.shared.lock().end = true;
        self.shared.changed.notify_all();
    }
}

impl Carrier {
    pub fn start(told: Told) -> Self {
        let shared = Arc::new(Shared::default());
        let its = shared.clone();
        thread::spawn(move || conduct(&its, told));
        Self { shared }
    }
    /// Changes the wanted places. Those not carried out yet are forgotten.
    pub fn aim(&self, places: Vec<Place>) {
        let mut w = self.shared.lock();
        if w.places != places {
            w.step += 1;
            w.places = places;
            drop(w);
            self.shared.changed.notify_all();
        }
    }
    /// True once the last places were carried out by all the applications that answer.
    pub fn arrived(&self) -> bool {
        let w = self.shared.lock();
        w.done >= w.step
    }
    /// True if an application stopped answering during this movement.
    pub fn apart(&self) -> bool {
        self.shared.lock().apart
    }
}

/// Decides who moves what, and never waits long for anyone.
fn conduct(shared: &Shared, told: Told) {
    urgent();
    let (work, steps) = channel::<Vec<Place>>();
    let (answer, answers) = channel::<()>();
    let stalled = Arc::new(Mutex::new(false));
    let left = stalled.clone();
    thread::spawn(move || {
        urgent();
        for places in steps {
            together(&places);
            if answer.send(()).is_err() || *left.lock().expect("lock poisoned") {
                // Old places were just carried out behind the back of the others.
                told.tell();
                return;
            }
        }
    });
    let mut lanes: Option<Lanes> = None;
    let mut seen = 0;
    while let Some((step, places)) = shared.after(seen) {
        seen = step;
        if let Some(l) = lanes.as_mut() {
            l.place(&places);
        } else if work.send(places.clone()).is_err() || answers.recv_timeout(STALL).is_err() {
            *stalled.lock().expect("lock poisoned") = true;
            shared.lock().apart = true;
            lanes.insert(Lanes::default()).place(&places);
        }
        let mut w = shared.lock();
        w.done = step;
        let last = w.step == step;
        drop(w);
        if last {
            told.tell();
        }
    }
}

/// One thread for each window, once an application does not answer.
#[derive(Default)]
struct Lanes {
    of: HashMap<Win, Lane>,
}

struct Lane {
    places: Sender<Rect>,
    answers: Receiver<()>,
    busy: bool,
    /// Asked for while it was busy.
    due: Option<Rect>,
}

impl Lanes {
    fn place(&mut self, places: &[Place]) {
        for &(w, r) in places {
            self.of.entry(w).or_insert_with(|| Lane::new(w)).ask(r);
        }
        let limit = Instant::now() + LATE;
        for lane in self.of.values_mut().filter(|l| l.due.is_none()) {
            lane.wait(limit);
        }
    }
}

impl Drop for Lanes {
    /// The last place of a window that was busy: its thread carries it out when the application is back.
    fn drop(&mut self) {
        for lane in self.of.values_mut() {
            if let Some(r) = lane.due.take() {
                let _ = lane.places.send(r);
            }
        }
    }
}

impl Lane {
    fn new(w: Win) -> Self {
        let (places, steps) = channel::<Rect>();
        let (answer, answers) = channel();
        thread::spawn(move || {
            urgent();
            for r in steps {
                alone(w, r);
                let _ = answer.send(());
            }
        });
        Self { places, answers, busy: false, due: None }
    }
    fn ask(&mut self, r: Rect) {
        while self.answers.try_recv().is_ok() {
            self.busy = false;
        }
        if mem::replace(&mut self.busy, true) {
            self.due = Some(r);
        } else {
            self.due = None;
            let _ = self.places.send(r);
        }
    }
    fn wait(&mut self, limit: Instant) {
        if self.busy && self.answers.recv_timeout(limit.saturating_duration_since(Instant::now())).is_ok() {
            self.busy = false;
        }
    }
}

fn urgent() {
    // SAFETY: calls without pointer on the current thread.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
}

const FLAGS: u32 = SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOZORDER;

/// Waits until every application has moved its window.
/// A window that keeps its size is not even asked about it: it has less to do before it moves.
fn flags_for(w: Win, to: Rect) -> SET_WINDOW_POS_FLAGS {
    let same = w.rect().is_some_and(|r| (r.w(), r.h()) == (to.w(), to.h()));
    if same { FLAGS | SWP_NOSIZE } else { FLAGS }
}

fn together(places: &[Place]) {
    // A closed window would make Windows refuse the whole step.
    let there = || places.iter().filter(|(w, _)| w.exists());
    // SAFETY: the batch is made, filled and ended here; a refusal gives null, and it is not used any more.
    let done = unsafe {
        let mut h = BeginDeferWindowPos(places.len() as i32);
        for (w, r) in there() {
            if !h.is_null() {
                h = DeferWindowPos(h, w.hwnd(), ptr::null_mut(), r.l, r.t, r.w(), r.h(), flags_for(*w, *r));
            }
        }
        !h.is_null() && EndDeferWindowPos(h) != 0
    };
    if !done {
        there().for_each(|&(w, r)| alone(w, r));
    }
}

fn alone(w: Win, r: Rect) {
    // SAFETY: no pointer; a failure (window gone) has no effect.
    unsafe { SetWindowPos(w.hwnd(), ptr::null_mut(), r.l, r.t, r.w(), r.h(), FLAGS) };
}
