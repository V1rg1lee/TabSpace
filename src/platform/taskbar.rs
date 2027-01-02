//! Properties by which a window tells the taskbar which button it belongs to.
//!
//! Documented by Windows (`SHGetPropertyStoreForWindow`), and written from outside: nothing enters the application, whose
//! window neither moves nor changes. Windows keeps them with the window: they go when it closes.

#![forbid(unsafe_code)]

use crate::platform::com::Apartment;
use crate::platform::property::{Key, Store, Value};
use crate::platform::window::{Win, process_birth, wide};
use crate::recovery::dressed::{BACK, Dressed, Held, ICON, MODEL, NAME, NO_PIN, Values};
use crate::recovery::isolation;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use windows_sys::core::GUID;

const SET: GUID = GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3);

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

/// `None` if the value cannot be read, or is of a kind that could not be put back.
fn held(store: &Store, i: usize) -> Option<Held> {
    let v = store.get(&key(i))?;
    if v.is_empty() {
        return Some(Held::Absent);
    }
    v.flag().map(Held::Flag).or_else(|| String::from_utf16(v.text(4000)?).ok().map(Held::Text))
}

fn write(store: &Store, i: usize, to: &Held) -> bool {
    match to {
        Held::Absent => store.set(&key(i), &Value::nothing()),
        Held::Flag(on) => store.set(&key(i), &Value::flag(*on)),
        Held::Text(t) => Value::text(&wide(t)).is_some_and(|v| store.set(&key(i), &v)),
    }
}

fn all(store: &Store) -> Option<Values> {
    Some([held(store, 0)?, held(store, 1)?, held(store, 2)?, held(store, 3)?])
}

/// What the window says now, whoever wrote it.
pub fn said(w: Win) -> Option<Values> {
    let _com = Apartment::enter();
    all(&Store::of(w)?)
}

/// What the window said without TabSpace. `None` if it cannot be known, or could not be put back.
pub fn read(w: Win) -> Option<Values> {
    let now = said(w)?;
    // Left by a run whose journal was lost: nobody knows what was there before, and most windows say nothing.
    Some(if now[MODEL].is_ours() { Values::default() } else { now })
}

/// Writes what the record says. False if a part of it was refused: the record then says what to undo.
pub fn dress(d: &Dressed) -> bool {
    let _com = Apartment::enter();
    let Some(store) = Store::of(d.win) else { return false };
    remember(d.win, Some(d.before[MODEL].clone()));
    (0..4).all(|i| !(fault("taskbar-dress") && i == NO_PIN) && write(&store, i, &d.wrote[i]))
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
    let _com = Apartment::enter();
    let Some((store, before)) = Store::of(d.win).and_then(|s| all(&s).map(|n| (s, n))) else { return After::Refused };
    if fault("taskbar-undress") {
        return After::Refused;
    }
    let undo = d.undo(&before);
    let written = BACK.iter().all(|&i| undo[i].as_ref().is_none_or(|to| write(&store, i, to)));
    let right = written && all(&store).is_some_and(|n| d.undo(&n).iter().all(Option::is_none));
    if !right {
        return After::Refused;
    }
    remember(d.win, None);
    After::Back
}
