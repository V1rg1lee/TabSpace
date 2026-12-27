//! What another program carries over our windows: files, a text, an image.
//!
//! Windows asks the window under the pointer, through an `IDropTarget`, what would happen if the thing were released
//! there. This one only listens. It never reads what is carried, and the answer is chosen by the caller.

use crate::platform::window::Win;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carried {
    /// It is over one of our windows, at this point of the screen.
    Over(i32, i32),
    /// It left, or it was released where nothing is accepted.
    Left,
    /// It was released on a window that accepts it.
    Dropped(i32, i32),
}

/// Told what happens, and answers what a release would do: [`REFUSED`] or [`COPIED`].
type Listener = fn(Carried) -> u32;

static LISTENER: OnceLock<Listener> = OnceLock::new();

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

unsafe extern "system" fn one(_: Raw) -> u32 {
    1
}

unsafe extern "system" fn enter(_: Raw, _data: Raw, _keys: u32, at: POINTL, effect: *mut u32) -> i32 {
    // SAFETY: Windows gives a valid place for the answer.
    unsafe { *effect &= tell(Carried::Over(at.x, at.y)) };
    0
}

unsafe extern "system" fn over(_: Raw, _keys: u32, at: POINTL, effect: *mut u32) -> i32 {
    // SAFETY: Windows gives a valid place for the answer.
    unsafe { *effect &= tell(Carried::Over(at.x, at.y)) };
    0
}

unsafe extern "system" fn leave(_: Raw) -> i32 {
    tell(Carried::Left);
    0
}

unsafe extern "system" fn dropped(_: Raw, _data: Raw, _keys: u32, at: POINTL, effect: *mut u32) -> i32 {
    // SAFETY: Windows gives a valid place for the answer.
    unsafe { *effect &= tell(Carried::Dropped(at.x, at.y)) };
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
