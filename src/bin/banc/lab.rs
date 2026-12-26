//! Candidate ways of moving the inactive windows, measured outside TabSpace so that only the method differs.

use super::*;
use std::cell::RefCell;
use std::sync::Condvar;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, DispatchMessageW, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_MOVESIZEEND,
    EVENT_SYSTEM_MOVESIZESTART, EndDeferWindowPos, PostThreadMessageW, SWP_ASYNCWINDOWPOS, SWP_NOOWNERZORDER,
    SWP_NOREDRAW, SWP_NOSENDCHANGING, SWP_NOZORDER, WINEVENT_OUTOFCONTEXT, WM_QUIT,
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    /// What TabSpace 0.1.0 does: each application moves its own window when it reads the request.
    Async,
    /// Plain blocking calls, one after the other.
    Sync,
    /// Blocking, without asking the application for its opinion first.
    Quiet,
    /// One batch for all windows.
    Batch,
    /// One thread per window, always aiming at the latest position.
    Threads,
    /// Out of sight when the drag starts, back in place when it ends.
    Park,
    /// Same, without waiting for the applications.
    ParkAsync,
}

struct Job {
    way: Way,
    lead: Win,
    others: Vec<Win>,
    /// Offset of each window from the leader, borders included.
    offset: Vec<(i32, i32)>,
    parked: bool,
    lanes: Vec<Arc<Lane>>,
}

/// Latest position wanted for one window, and the thread that applies it.
struct Lane {
    want: Mutex<Option<(i32, i32)>>,
    wake: Condvar,
}

thread_local!(static JOB: RefCell<Option<Job>> = const { RefCell::new(None) });

const MOVE: u32 = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;

fn put(w: Win, (x, y): (i32, i32), extra: u32) {
    // SAFETY: call without pointers; a window that is gone is ignored.
    unsafe { SetWindowPos(w.hwnd(), std::ptr::null_mut(), x, y, 0, 0, MOVE | extra) };
}

unsafe extern "system" fn on_event(_: HWINEVENTHOOK, ev: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    JOB.with(|j| {
        let Ok(mut job) = j.try_borrow_mut() else { return };
        let Some(j) = job.as_mut().filter(|j| object == 0 && child == 0 && Win::from_hwnd(h) == j.lead) else { return };
        let Some(r) = j.lead.rect() else { return };
        let targets: Vec<(Win, (i32, i32))> =
            j.others.iter().zip(&j.offset).map(|(w, o)| (*w, (r.l + o.0, r.t + o.1))).collect();
        let parks = matches!(j.way, Way::Park | Way::ParkAsync);
        let wait = if j.way == Way::ParkAsync { SWP_ASYNCWINDOWPOS } else { SWP_NOSENDCHANGING };
        match ev {
            EVENT_SYSTEM_MOVESIZESTART if parks => {
                j.parked = true;
                j.others.iter().for_each(|w| put(*w, (-2500, 300), wait));
            }
            EVENT_SYSTEM_MOVESIZEEND if parks => {
                j.parked = false;
                targets.iter().for_each(|t| put(t.0, t.1, wait));
            }
            EVENT_OBJECT_LOCATIONCHANGE => match j.way {
                Way::Async => targets.iter().for_each(|t| put(t.0, t.1, SWP_ASYNCWINDOWPOS)),
                Way::Sync => targets.iter().for_each(|t| put(t.0, t.1, 0)),
                Way::Quiet => targets.iter().for_each(|t| put(t.0, t.1, SWP_NOSENDCHANGING | SWP_NOREDRAW)),
                // SAFETY: the batch handle is used until one of the calls fails, then abandoned.
                Way::Batch => unsafe {
                    let mut b = BeginDeferWindowPos(targets.len() as i32);
                    for (w, (x, y)) in targets {
                        if !b.is_null() {
                            b = DeferWindowPos(
                                b,
                                w.hwnd(),
                                std::ptr::null_mut(),
                                x,
                                y,
                                0,
                                0,
                                MOVE | SWP_NOSENDCHANGING,
                            );
                        }
                    }
                    if b.is_null() || EndDeferWindowPos(b) == 0 {
                        println!("    batch refused: error {}", std::io::Error::last_os_error());
                    }
                },
                Way::Threads => {
                    for (lane, t) in j.lanes.iter().zip(targets) {
                        *lane.want.lock().expect("no panic while held") = Some(t.1);
                        lane.wake.notify_one();
                    }
                }
                Way::Park | Way::ParkAsync => {}
            },
            _ => {}
        }
    });
}

pub struct Lab {
    thread: Option<JoinHandle<()>>,
    id: u32,
}

impl Lab {
    pub fn start(name: &str, lead: Win, others: &[Win]) -> Result<Self, String> {
        let way = match name {
            "async" => Way::Async,
            "sync" => Way::Sync,
            "quiet" => Way::Quiet,
            "batch" => Way::Batch,
            "threads" => Way::Threads,
            "park" => Way::Park,
            "park-async" => Way::ParkAsync,
            "cloak" => return Err(try_cloak(others)),
            _ => return Err(format!("unknown mover {name}")),
        };
        let origin = lead.rect().ok_or("the active window is gone")?;
        let offset = others.iter().map(|w| w.rect().map_or((0, 0), |r| (r.l - origin.l, r.t - origin.t))).collect();
        let others = others.to_vec();
        let (tx, rx) = channel();
        let thread = spawn(move || {
            let lanes: Vec<Arc<Lane>> =
                others.iter().map(|_| Arc::new(Lane { want: Mutex::new(None), wake: Condvar::new() })).collect();
            if way == Way::Threads {
                for (lane, w) in lanes.iter().cloned().zip(others.iter().copied()) {
                    spawn(move || {
                        loop {
                            let mut want = lane.want.lock().expect("no panic while held");
                            while want.is_none() {
                                want = lane.wake.wait(want).expect("no panic while held");
                            }
                            let to = want.take();
                            drop(want);
                            if let Some(to) = to {
                                put(w, to, SWP_NOSENDCHANGING);
                            }
                        }
                    });
                }
            }
            JOB.with(|j| *j.borrow_mut() = Some(Job { way, lead, others, offset, parked: false, lanes }));
            // SAFETY: the callback runs on this thread, which pumps messages and removes the hooks itself.
            unsafe {
                SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
                let hook = |a, b| {
                    SetWinEventHook(
                        a,
                        b,
                        std::ptr::null_mut(),
                        Some(on_event),
                        lead.owner_ids().0,
                        0,
                        WINEVENT_OUTOFCONTEXT,
                    )
                };
                let hooks = [
                    hook(EVENT_SYSTEM_MOVESIZESTART, EVENT_SYSTEM_MOVESIZEEND),
                    hook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
                ];
                let _ = tx.send(GetCurrentThreadId());
                let mut m = MSG::default();
                while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&m);
                }
                hooks.into_iter().for_each(|h| {
                    UnhookWinEvent(h);
                });
            }
        });
        let id = rx.recv().map_err(|e| e.to_string())?;
        Ok(Self { thread: Some(thread), id })
    }
}

/// Hiding a window of another program from the compositor: documented, but only for one's own windows.
fn try_cloak(others: &[Win]) -> String {
    let on = 1i32;
    let codes: Vec<String> = others
        .iter()
        // SAFETY: four-byte attribute, as documented for DWMWA_CLOAK.
        .map(|w| unsafe { DwmSetWindowAttribute(w.hwnd(), DWMWA_CLOAK as u32, (&raw const on).cast(), 4) })
        .map(|r| format!("{r:#x}, cloaked"))
        .collect();
    format!(
        "DWMWA_CLOAK on another program's window: {codes:?} {:?}",
        others.iter().map(|w| w.cloaked()).collect::<Vec<_>>()
    )
}

impl Drop for Lab {
    fn drop(&mut self) {
        // SAFETY: message to our own thread, which ends its loop.
        unsafe { PostThreadMessageW(self.id, WM_QUIT, 0, 0) };
        let _ = self.thread.take().map(JoinHandle::join);
    }
}
