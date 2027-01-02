//! A false library for `tests/planted.rs`: loaded, it leaves a file `<library>.<program>.hit` beside itself, and refuses.
#![no_std]

use core::ffi::c_void;
use core::ptr;

#[panic_handler]
fn stop(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleFileNameW(module: *mut c_void, text: *mut u16, size: u32) -> u32;
    fn CreateFileW(name: *const u16, a: u32, s: u32, p: *const c_void, c: u32, f: u32, t: *mut c_void) -> isize;
    fn CloseHandle(h: isize) -> i32;
}

const LONG: usize = 600;

#[unsafe(no_mangle)]
extern "system" fn DllMain(own: *mut c_void, why: u32, _: *mut c_void) -> i32 {
    const LOADED: u32 = 1;
    if why != LOADED {
        return 0;
    }
    let (mut name, mut program) = ([0u16; 2 * LONG], [0u16; LONG]);
    // SAFETY: both places have at least the size given.
    let (mut end, long) = unsafe {
        let long = |h, to: *mut u16| GetModuleFileNameW(h, to, LONG as u32 - 1) as usize;
        (long(own, name.as_mut_ptr()), long(ptr::null_mut(), program.as_mut_ptr()))
    };
    let begin = program[..long].iter().rposition(|&c| c == u16::from(b'\\')).map_or(0, |i| i + 1);
    let dot = [u16::from(b'.')];
    for part in [&dot[..], &program[begin..long], &[46, 104, 105, 116]] {
        for &c in part.iter().take(LONG) {
            name[end] = c;
            end += 1;
        }
    }
    // SAFETY: a name that ends with a zero. GENERIC_WRITE, shared, OPEN_ALWAYS.
    unsafe { CloseHandle(CreateFileW(name.as_ptr(), 0x4000_0000, 7, ptr::null(), 4, 0x80, ptr::null_mut())) };
    0
}
