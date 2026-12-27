//! Properties by which a window tells the taskbar which button it belongs to.
//!
//! Documented by Windows (`SHGetPropertyStoreForWindow`), and written from outside: nothing enters the application, whose
//! window neither moves nor changes. Windows keeps them with the window: they go when it closes.

use crate::platform::identity::{Key, Raw, STORE_IID, VT_LPWSTR, Value, method};
use crate::platform::window::{Win, process_birth, wide};
use crate::recovery::dressed::{BACK, Dressed, Held, ICON, MODEL, NAME, NO_PIN, Values};
use crate::recovery::isolation;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::{ptr, slice};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows_sys::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;
use windows_sys::core::GUID;

const SET: GUID = GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3);
const VT_EMPTY: u16 = 0;
const VT_BOOL: u16 = 11;

const fn key(i: usize) -> Key {
    // RelaunchDisplayNameResource, RelaunchIconResource, PreventPinning, ID.
    let id = match i {
        NAME => 4,
        ICON => 3,
        NO_PIN => 9,
        _ => 5,
    };
    Key { set: SET, id }
}

/// Identifiers that windows had before TabSpace gave them the one of their group: an application stays what it is.
static ORIGINALS: Mutex<Option<HashMap<Win, Held>>> = Mutex::new(None);

/// Identifier that the application gave to a window that now has the one of a group.
pub fn original_model(w: Win) -> Option<String> {
    let all = ORIGINALS.lock().unwrap_or_else(PoisonError::into_inner);
    match all.as_ref()?.get(&w)? {
        Held::Text(t) => Some(t.clone()),
        _ => None,
    }
}

fn remember(w: Win, model: Option<Held>) {
    let mut all = ORIGINALS.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_default();
    match model {
        Some(m) => _ = all.insert(w, m),
        None => _ = all.remove(&w),
    }
}

/// A test makes these calls fail, one step or all of them.
fn fault(name: &str) -> bool {
    isolation::is_test() && std::env::var("TABSPACE_FAULT").as_deref() == Ok(name)
}

/// COM for the present thread, given back with its value. The guardian and `restore` have none.
struct Com(bool);

impl Com {
    fn enter() -> Self {
        // SAFETY: call without pointer. A refusal means that the thread has COM already, in another way.
        Self(unsafe { CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) } >= 0)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: balances the call that succeeded, on the same thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// IPropertyStore of a window.
struct Store(Raw);

impl Drop for Store {
    fn drop(&mut self) {
        type Release = unsafe extern "system" fn(Raw) -> u32;
        // SAFETY: object owned by this value; Release is at index 2.
        unsafe { method::<Release>(self.0, 2)(self.0) };
    }
}

impl Store {
    fn of(w: Win) -> Option<Self> {
        let mut store: Raw = ptr::null_mut();
        // SAFETY: `store` is valid for writing; an unknown window is refused.
        let hr = unsafe { SHGetPropertyStoreForWindow(w.hwnd(), &STORE_IID, &mut store) };
        (hr >= 0 && !store.is_null()).then_some(Self(store))
    }

    /// `None` if the value cannot be read, or is of a kind that could not be put back.
    fn read(&self, i: usize) -> Option<Held> {
        type GetValue = unsafe extern "system" fn(Raw, *const Key, *mut Value) -> i32;
        let mut v = Value::empty();
        // SAFETY: GetValue is at index 5. The text belongs to us and is freed once, after having been read up to its zero.
        unsafe {
            if method::<GetValue>(self.0, 5)(self.0, &key(i), &mut v) < 0 {
                return None;
            }
            match v.kind {
                VT_EMPTY => Some(Held::Absent),
                VT_BOOL => Some(Held::Flag(v.text as usize & 0xffff != 0)),
                VT_LPWSTR if !v.text.is_null() => {
                    let n = (0..4000).take_while(|&i| *v.text.add(i) != 0).count();
                    let text = String::from_utf16(slice::from_raw_parts(v.text, n));
                    CoTaskMemFree(v.text.cast());
                    text.ok().map(Held::Text)
                }
                _ => None,
            }
        }
    }

    fn write(&self, i: usize, to: &Held) -> bool {
        type SetValue = unsafe extern "system" fn(Raw, *const Key, *const Value) -> i32;
        type Commit = unsafe extern "system" fn(Raw) -> i32;
        let text = if let Held::Text(t) = to { wide(t) } else { Vec::new() };
        let mut v = Value::empty();
        match to {
            // An empty value removes the property.
            Held::Absent => {}
            Held::Flag(on) => {
                (v.kind, v.text) = (VT_BOOL, if *on { 0xffff_usize as *mut u16 } else { ptr::null_mut() })
            }
            Held::Text(_) => (v.kind, v.text) = (VT_LPWSTR, text.as_ptr().cast_mut()),
        }
        // SAFETY: SetValue is at index 6 and Commit at index 7. The store copies the value, which lives during the call.
        unsafe { method::<SetValue>(self.0, 6)(self.0, &key(i), &v) >= 0 && method::<Commit>(self.0, 7)(self.0) >= 0 }
    }

    fn all(&self) -> Option<Values> {
        Some([self.read(0)?, self.read(1)?, self.read(2)?, self.read(3)?])
    }
}

/// What the window says now, whoever wrote it.
pub fn said(w: Win) -> Option<Values> {
    let _com = Com::enter();
    Store::of(w)?.all()
}

/// What the window said without TabSpace. `None` if it cannot be known, or could not be put back.
pub fn read(w: Win) -> Option<Values> {
    let now = said(w)?;
    // Left by a run whose journal was lost: nobody knows what was there before, and most windows say nothing.
    Some(if now[MODEL].is_ours() { Values::default() } else { now })
}

/// Writes what the record says. False if a part of it was refused: the record then says what to undo.
pub fn dress(d: &Dressed) -> bool {
    let _com = Com::enter();
    let Some(store) = Store::of(d.win) else { return false };
    remember(d.win, Some(d.before[MODEL].clone()));
    (0..4).all(|i| !(fault("taskbar-dress") && i == NO_PIN) && store.write(i, &d.wrote[i]))
}

/// How a window took its properties back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Read again: everything is as it was, or as the application wanted it since.
    Back,
    Gone,
    /// To be tried again. The record must be kept.
    Refused,
}

/// Puts back what the record says, on the same window only.
pub fn undress(d: &Dressed) -> After {
    if d.win.owner_ids().0 != d.pid || process_birth(d.pid) != Some(d.born) {
        remember(d.win, None);
        return After::Gone;
    }
    let _com = Com::enter();
    let Some((store, before)) = Store::of(d.win).and_then(|s| s.all().map(|n| (s, n))) else { return After::Refused };
    if fault("taskbar-undress") {
        return After::Refused;
    }
    let undo = d.undo(&before);
    let written = BACK.iter().all(|&i| undo[i].as_ref().is_none_or(|to| store.write(i, to)));
    let right = written && store.all().is_some_and(|n| d.undo(&n).iter().all(Option::is_none));
    if !right {
        return After::Refused;
    }
    remember(d.win, None);
    After::Back
}
