//! An object of COM, held by its pointer.

use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr;
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows_sys::core::GUID;

pub type Raw = *mut c_void;

/// COM for the present thread, given back with its value.
#[derive(Debug)]
pub struct Apartment {
    ours: bool,
    /// The thread that entered is the one that leaves.
    _here: PhantomData<*const ()>,
}

impl Apartment {
    pub fn enter() -> Self {
        // SAFETY: call without pointer. A refusal means that the thread has COM already, in another way.
        let ours = unsafe { CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) } >= 0;
        Self { ours, _here: PhantomData }
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.ours {
            // SAFETY: balances the call that succeeded, on the same thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// Owned COM pointer, released on destruction. Never null. Only the `unsafe` functions below make one: whoever holds a
/// `Com` holds a valid object.
#[derive(Debug)]
pub struct Com(Raw);

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: `Release` is at index 2 of every COM interface; the reference belongs to us.
        unsafe { self.slot::<unsafe extern "system" fn(Raw) -> u32>(2)(self.0) };
    }
}

impl Com {
    /// Keeps an object that belongs to someone else.
    ///
    /// # Safety
    /// `p` is null or a valid COM object.
    pub unsafe fn share(p: Raw) -> Option<Self> {
        if p.is_null() {
            return None;
        }
        let it = Self(p);
        // SAFETY: `AddRef` is at index 1 of every COM interface. It pays for the release made by `drop`.
        unsafe { it.slot::<unsafe extern "system" fn(Raw) -> u32>(1)(p) };
        Some(it)
    }
    /// The pointer, for a call to Windows. It is valid as long as `self`.
    pub fn raw(&self) -> Raw {
        self.0
    }
    /// The method at this index, to be called with [`Self::raw`] first.
    ///
    /// # Safety
    /// `F` must be the exact signature of the method at index `i`.
    pub unsafe fn slot<F: Copy>(&self, i: usize) -> F {
        // SAFETY: a COM object starts with a pointer to its method table; the caller guarantees the
        // index and the signature.
        unsafe { (*self.0.cast::<*const *const c_void>()).add(i).cast::<F>().read() }
    }
    pub fn create(clsid: &GUID, ctx: u32, iid: &GUID) -> Option<Self> {
        // SAFETY: valid pointers. On success, CoCreateInstance writes a reference that belongs to the caller.
        unsafe { Self::given(|p| CoCreateInstance(clsid, ptr::null_mut(), ctx, iid, p)) }
    }
    /// The object that this call writes, on success only.
    ///
    /// # Safety
    /// If `call` gives a success, it leaves in its argument null, or a valid COM object with one reference that nobody
    /// else gives back.
    pub unsafe fn given(call: impl FnOnce(&mut Raw) -> i32) -> Option<Self> {
        let mut p = ptr::null_mut();
        let hr = call(&mut p);
        // Made on success only: made in all cases, a failure would release an object that does not exist.
        (hr >= 0 && !p.is_null()).then(|| Self(p))
    }
    /// Another interface of the same object.
    pub fn query(&self, iid: &GUID) -> Option<Self> {
        type Query = unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> i32;
        // SAFETY: `QueryInterface` is at index 0 of every COM interface. It writes a new reference.
        unsafe { Self::given(|p| self.slot::<Query>(0)(self.0, iid, p)) }
    }
    /// An object that this one knows.
    ///
    /// # Safety
    /// `self` is an `IServiceProvider`.
    pub unsafe fn service(&self, service: &GUID, iid: &GUID) -> Option<Self> {
        type Query = unsafe extern "system" fn(Raw, *const GUID, *const GUID, *mut Raw) -> i32;
        // SAFETY: guaranteed by the caller. QueryService is at index 3, and writes a new reference.
        unsafe { Self::given(|p| self.slot::<Query>(3)(self.0, service, iid, p)) }
    }
    /// Calls a method `(this, out object)`.
    ///
    /// # Safety
    /// Method `i` must have this signature, and write a new reference.
    pub unsafe fn object(&self, i: usize) -> Option<Self> {
        // SAFETY: guaranteed by the caller.
        unsafe { Self::given(|p| self.slot::<unsafe extern "system" fn(Raw, *mut Raw) -> i32>(i)(self.0, p)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_call_gives_nothing_and_releases_nothing() {
        const REFUSED: i32 = -1;
        // SAFETY: the first call fails, the second one leaves null.
        let (refused, empty) = unsafe { (Com::given(|_| REFUSED), Com::given(|_| 0)) };
        assert!(refused.is_none() && empty.is_none());
        let _com = Apartment::enter();
        // No program answers for this class.
        let unknown = GUID::from_u128(0x5f1c_2a90_0000_4000_8000_0000_0000_0001);
        assert!(Com::create(&unknown, 1, &unknown).is_none());
    }
}
