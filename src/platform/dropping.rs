//! What another program carries over our windows: files, a text, an image.
//!
//! Windows asks the window under the pointer, through an `IDropTarget`, what would happen if the thing were released
//! there. This one never reads what is carried. The answer is chosen by the caller, unless the pointer is on the tab of a
//! folder: it is then the one of this folder, see [`crate::platform::filing`].

use crate::platform::com::Com;
use crate::platform::filing::{Courier, Offer};
use crate::platform::window::Win;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::POINTL;
use windows_sys::Win32::System::Ole::{OleInitialize, RegisterDragDrop, RevokeDragDrop};
use windows_sys::core::GUID;

type Raw = *mut c_void;

const UNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_c000_000000000046);
const DROP_TARGET: GUID = GUID::from_u128(0x00000122_0000_0000_c000_000000000046);
const E_NOINTERFACE: i32 = 0x8000_4002_u32 as i32;

/// DROPEFFECT_NONE: released here, the thing goes back to where it was.
pub const REFUSED: u32 = 0;
/// DROPEFFECT_COPY.
pub const COPIED: u32 = 1;
/// DROPEFFECT_MOVE.
pub const MOVED: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carried {
    /// It is over one of our windows, at this point of the screen.
    Over(i32, i32),
    /// It left, or it was released where nothing is accepted.
    Left,
    /// It was released on a window that accepts it.
    Dropped(i32, i32),
    /// What a release would do here has changed: see [`offer`].
    Offered,
}

/// Told what happens, and answers what a release would do: [`REFUSED`] or [`COPIED`].
type Listener = fn(Carried) -> u32;

static LISTENER: OnceLock<Listener> = OnceLock::new();

thread_local! {
    /// The thing carried over our windows, and the program that looks after it once it has been over a folder.
    static HELD: RefCell<Option<(Com, Option<Courier>)>> = const { RefCell::new(None) };
    /// The folder whose tab is under the pointer.
    static FOLDER: Cell<Option<Win>> = const { Cell::new(None) };
    static OFFER: RefCell<Option<Offer>> = const { RefCell::new(None) };
    /// Changes each time something comes over our windows, leaves them or is released there.
    static TURN: Cell<u32> = const { Cell::new(0) };
    /// Something released is being filed: one at a time.
    static FILING: Cell<bool> = const { Cell::new(false) };
}

/// The listener says that the pointer is on the tab of this window, which shows a folder.
pub fn on_folder(w: Win) {
    FOLDER.set(Some(w));
}

/// What a release would do here, for the words on the screen.
pub fn offer() -> Option<Offer> {
    OFFER.with_borrow(Clone::clone)
}

fn set_offer(new: Option<Offer>) {
    if OFFER.replace(new.clone()) != new {
        tell(Carried::Offered);
    }
}

/// The answer for this point: the one of the folder, or the one of the listener.
fn consult(keys: u32, at: POINTL, allowed: u32) -> u32 {
    // An answer that could not be given at once must not count for another place.
    FOLDER.set(None);
    let own = tell(Carried::Over(at.x, at.y));
    let offer = FOLDER.get().filter(|_| !FILING.get()).and_then(|w| {
        // Out of its place meanwhile: to ask the program that carries it, COM lets this thread be called again.
        let (turn, (data, mut courier)) = (TURN.get(), HELD.take()?);
        if courier.is_none() {
            // SAFETY: the object is held, and belongs to this thread.
            courier = unsafe { Courier::start(data.raw()) };
        }
        let offer = courier.as_mut().and_then(|c| c.consult(w, keys, at, allowed));
        if TURN.get() == turn {
            HELD.set(Some((data, courier)));
        }
        offer
    });
    let effect = offer.as_ref().map_or(own, |o| o.effect);
    set_offer(offer);
    effect
}

/// What was carried until now is no longer there.
fn turn() {
    TURN.set(TURN.get().wrapping_add(1));
}

fn tell(c: Carried) -> u32 {
    LISTENER.get().map_or(REFUSED, |f| f(c))
}

/// Method table of `IDropTarget`.
#[repr(C)]
struct Methods {
    query: unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> i32,
    add: unsafe extern "system" fn(Raw) -> u32,
    release: unsafe extern "system" fn(Raw) -> u32,
    enter: unsafe extern "system" fn(Raw, Raw, u32, POINTL, *mut u32) -> i32,
    over: unsafe extern "system" fn(Raw, u32, POINTL, *mut u32) -> i32,
    leave: unsafe extern "system" fn(Raw) -> i32,
    drop: unsafe extern "system" fn(Raw, Raw, u32, POINTL, *mut u32) -> i32,
}

/// The only object: it lives as long as the program, so nothing is counted.
#[repr(C)]
struct Target(&'static Methods);

static METHODS: Methods = Methods { query, add: one, release: one, enter, over, leave, drop: dropped };
static TARGET: Target = Target(&METHODS);

/// # Safety
/// Called through COM: `id` is valid for reading, `out` for writing.
unsafe extern "system" fn query(this: Raw, id: *const GUID, out: *mut Raw) -> i32 {
    // SAFETY: Windows gives a readable identifier and a place to write the answer.
    unsafe {
        let same = |g: &GUID| {
            let i = &*id;
            (i.data1, i.data2, i.data3, i.data4) == (g.data1, g.data2, g.data3, g.data4)
        };
        let known = same(&UNKNOWN) || same(&DROP_TARGET);
        *out = if known { this } else { std::ptr::null_mut() };
        if known { 0 } else { E_NOINTERFACE }
    }
}

extern "system" fn one(_: Raw) -> u32 {
    1
}

/// # Safety
/// Called through COM: `data` is a valid data object, `effect` is valid for reading and writing.
unsafe extern "system" fn enter(_: Raw, data: Raw, keys: u32, at: POINTL, effect: *mut u32) -> i32 {
    // SAFETY: Windows gives a valid object, and a valid place for the answer.
    unsafe {
        let held = Com::share(data).map(|d| (d, None));
        turn();
        HELD.replace(held);
        *effect &= consult(keys, at, *effect);
    }
    0
}

/// # Safety
/// Called through COM: `effect` is valid for reading and writing.
unsafe extern "system" fn over(_: Raw, keys: u32, at: POINTL, effect: *mut u32) -> i32 {
    // SAFETY: Windows gives a valid place for the answer.
    unsafe { *effect &= consult(keys, at, *effect) };
    0
}

extern "system" fn leave(_: Raw) -> i32 {
    turn();
    HELD.take();
    set_offer(None);
    tell(Carried::Left);
    0
}

/// # Safety
/// Called through COM: `effect` is valid for reading and writing.
unsafe extern "system" fn dropped(_: Raw, _data: Raw, keys: u32, at: POINTL, effect: *mut u32) -> i32 {
    // Looked at again: the thing may have moved since the last word.
    FOLDER.set(None);
    tell(Carried::Over(at.x, at.y));
    let folder = FOLDER.get().filter(|_| !FILING.get());
    turn();
    let held = HELD.take();
    let offered = offer().is_some();
    set_offer(None);
    let own = tell(Carried::Dropped(at.x, at.y));
    // SAFETY: Windows gives a valid place for the answer.
    let allowed = unsafe { *effect };
    let done = match (folder, held) {
        (Some(w), Some((_data, Some(mut courier)))) if offered => {
            FILING.set(true);
            let done = courier.deliver(w, keys, at, allowed);
            FILING.set(false);
            done
        }
        _ => own,
    };
    // SAFETY: as above.
    unsafe { *effect = done & allowed };
    0
}

/// Prepares this thread, once. `false` if Windows refuses: nothing will be heard.
pub fn listen(f: Listener) -> bool {
    // SAFETY: call without pointer to read. The thread keeps COM until its end.
    LISTENER.set(f).is_ok() && unsafe { OleInitialize(std::ptr::null()) } >= 0
}

/// Listens over this window, which belongs to the thread that called [`listen`].
pub fn watch(w: Win) -> bool {
    LISTENER.get().is_some()
        // SAFETY: the object is static, with the exact method table of IDropTarget.
        && unsafe { RegisterDragDrop(w.hwnd(), (&raw const TARGET).cast_mut().cast()) } >= 0
}

/// To call before the window is destroyed.
pub fn unwatch(w: Win) {
    // SAFETY: a window that was not watched only gives an error.
    unsafe { RevokeDragDrop(w.hwnd()) };
}
