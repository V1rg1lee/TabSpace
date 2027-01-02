//! Properties that a window gives to the taskbar: an `IPropertyStore`, and the values read from it.

use crate::platform::com::{Com, Raw};
use crate::platform::window::Win;
use std::marker::PhantomData;
use std::{ptr, slice};
use windows_sys::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
use windows_sys::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;
use windows_sys::core::GUID;

const STORE: GUID = GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99);
const VT_EMPTY: u16 = 0;
const VT_BOOL: u16 = 11;
const VT_LPWSTR: u16 = 31;

/// PROPERTYKEY.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Key {
    pub set: GUID,
    pub id: u32,
}

/// PROPVARIANT, of which only texts and switches are looked at. `text` holds the value of the others.
#[repr(C)]
struct Variant {
    kind: u16,
    reserved: [u16; 3],
    text: *mut u16,
    more: usize,
}

const _: () = assert!(size_of::<Variant>() == size_of::<PROPVARIANT>());
const _: () = assert!(align_of::<Variant>() == align_of::<PROPVARIANT>());

impl Variant {
    const fn of(kind: u16, text: *mut u16) -> Self {
        Self { kind, reserved: [0; 3], text, more: 0 }
    }
}

/// A value that Windows gave: whatever its kind, it is freed on destruction.
pub struct Given(Variant);

impl Drop for Given {
    fn drop(&mut self) {
        // SAFETY: same layout as PROPVARIANT, checked above; written by Windows, or empty. Freed once, here.
        unsafe { PropVariantClear((&raw mut self.0).cast()) };
    }
}

impl Given {
    pub fn is_empty(&self) -> bool {
        self.0.kind == VT_EMPTY
    }
    pub fn flag(&self) -> Option<bool> {
        // VARIANT_BOOL is the first 16 bits.
        (self.0.kind == VT_BOOL).then_some(self.0.text as usize & 0xffff != 0)
    }
    /// Its first characters, `most` of them.
    pub fn text(&self, most: usize) -> Option<&[u16]> {
        let text = self.0.text;
        (self.0.kind == VT_LPWSTR && !text.is_null()).then(|| {
            // SAFETY: Windows gives a text that ends with a zero, read up to there and alive as long as this value.
            unsafe {
                let n = (0..most).take_while(|&i| *text.add(i) != 0).count();
                slice::from_raw_parts(text, n)
            }
        })
    }
}

/// A value to write. It borrows its text.
pub struct Value<'a>(Variant, PhantomData<&'a [u16]>);

impl<'a> Value<'a> {
    /// Removes the property.
    pub const fn nothing() -> Self {
        Self(Variant::of(VT_EMPTY, ptr::null_mut()), PhantomData)
    }
    pub fn flag(on: bool) -> Self {
        Self(Variant::of(VT_BOOL, ptr::without_provenance_mut(if on { 0xffff } else { 0 })), PhantomData)
    }
    /// `None` if the text does not end with a zero.
    pub fn text(zero_terminated: &'a [u16]) -> Option<Self> {
        (zero_terminated.last() == Some(&0))
            .then(|| Self(Variant::of(VT_LPWSTR, zero_terminated.as_ptr().cast_mut()), PhantomData))
    }
}

/// The properties of a window. They go with it.
pub struct Store(Com);

impl Store {
    pub fn of(w: Win) -> Option<Self> {
        // SAFETY: `p` is valid for writing; an unknown window is refused. On success the reference is for the caller.
        unsafe { Com::given(|p| SHGetPropertyStoreForWindow(w.hwnd(), &STORE, p)) }.map(Self)
    }

    pub fn get(&self, key: &Key) -> Option<Given> {
        type GetValue = unsafe extern "system" fn(Raw, *const Key, *mut Variant) -> i32;
        let mut v = Given(Variant::of(VT_EMPTY, ptr::null_mut()));
        // SAFETY: GetValue is at index 5 of IPropertyStore; an empty value, valid for writing.
        let hr = unsafe { self.0.slot::<GetValue>(5)(self.0.raw(), key, &mut v.0) };
        (hr >= 0).then_some(v)
    }

    pub fn set(&self, key: &Key, to: &Value) -> bool {
        type SetValue = unsafe extern "system" fn(Raw, *const Key, *const Variant) -> i32;
        type Commit = unsafe extern "system" fn(Raw) -> i32;
        // SAFETY: SetValue is at index 6 and Commit at index 7. The store copies the value, which lives during the call.
        unsafe {
            self.0.slot::<SetValue>(6)(self.0.raw(), key, &to.0) >= 0 && self.0.slot::<Commit>(7)(self.0.raw()) >= 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_says_only_what_it_is() {
        let given = |v: Value| std::mem::ManuallyDrop::new(Given(v.0));
        let text: Vec<u16> = "abc\0".encode_utf16().collect();
        let v = given(Value::text(&text).expect("a text that ends with a zero"));
        assert_eq!(v.text(100), Some(&text[..3]));
        assert_eq!(v.text(2), Some(&text[..2]));
        assert!(v.flag().is_none() && !v.is_empty());
        assert!(Value::text(&text[..3]).is_none(), "Windows would read beyond it");
        assert!(Value::text(&[]).is_none());
        for on in [false, true] {
            let v = given(Value::flag(on));
            assert_eq!(v.flag(), Some(on));
            assert!(v.text(100).is_none(), "a switch is not an address");
        }
        assert!(given(Value::nothing()).is_empty());
    }
}
