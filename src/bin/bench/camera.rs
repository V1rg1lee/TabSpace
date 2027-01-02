//! Reads the frames the compositor really shows, through DXGI desktop duplication.
//!
//! `BitBlt` on the screen takes 50 ms here and misses two frames out of three. Duplication delivers every
//! composed frame with its presentation time. `windows-sys` has no COM interfaces, so the few methods needed
//! are called by their position in the documented interface tables. Used by the bench only.

use super::*;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;

type Raw = *mut c_void;

#[link(name = "dxgi", kind = "raw-dylib")]
unsafe extern "system" {
    fn CreateDXGIFactory1(id: *const GUID, out: *mut Raw) -> i32;
}
#[link(name = "d3d11", kind = "raw-dylib")]
unsafe extern "system" {
    fn D3D11CreateDevice(
        adapter: Raw,
        driver: i32,
        software: Raw,
        flags: u32,
        levels: *const i32,
        count: u32,
        sdk: u32,
        device: *mut Raw,
        level: *mut i32,
        context: *mut Raw,
    ) -> i32;
}

const FACTORY1: GUID = GUID::from_u128(0x770aae78_f26f_4dba_a829_253c83d1b387);
const OUTPUT1: GUID = GUID::from_u128(0x00cddea8_939b_4b83_a340_a685226666cc);
const TEXTURE: GUID = GUID::from_u128(0x6f15aaf2_d208_4e89_9ab4_489535d34f9c);

/// Owned COM pointer.
struct Com(Raw);

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: `self.0` owns one reference; `Release` is the third method of every interface.
        unsafe { method::<unsafe extern "system" fn(Raw) -> u32>(self.0, 2)(self.0) };
    }
}

/// Method number `i` of a COM object.
///
/// # Safety
/// `p` must be a live interface whose method `i` has exactly the signature `F`.
unsafe fn method<F: Copy>(p: Raw, i: usize) -> F {
    // SAFETY: a COM object starts with a pointer to its method table; the caller guarantees the rest.
    unsafe { mem::transmute_copy(&*(*p.cast::<*const Raw>()).add(i)) }
}

fn ok(code: i32, what: &str) -> Result<(), String> {
    if code >= 0 { Ok(()) } else { Err(format!("{what}: {code:#x}")) }
}

fn query(p: &Com, id: &GUID, what: &str) -> Result<Com, String> {
    let mut out = null_mut();
    ok(
        // SAFETY: `QueryInterface` is the first method of every interface.
        unsafe { method::<unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> i32>(p.0, 0)(p.0, id, &mut out) },
        what,
    )?;
    Ok(Com(out))
}

/// `D3D11_TEXTURE2D_DESC`.
#[repr(C)]
struct TextureDesc {
    size: (u32, u32),
    mips: u32,
    layers: u32,
    format: u32,
    samples: (u32, u32),
    usage: u32,
    bind: u32,
    cpu: u32,
    misc: u32,
}

/// `DXGI_OUTDUPL_FRAME_INFO`.
#[repr(C)]
#[derive(Default)]
struct FrameInfo {
    presented: i64,
    mouse: i64,
    accumulated: u32,
    rest: [u32; 7],
}

pub struct Camera {
    duplication: Com,
    context: Com,
    device: Com,
    /// Part of the desktop shown by the filmed screen.
    screen: Rect,
}

/// Part of the screen copied from each frame.
pub struct Shot {
    staging: Com,
    pub area: Rect,
    pub pixels: Vec<u32>,
}

impl Camera {
    /// Films the screen that contains `at`.
    pub fn open(at: Rect) -> Result<Self, String> {
        type Enum = unsafe extern "system" fn(Raw, u32, *mut Raw) -> i32;
        let mut p = null_mut();
        // SAFETY: valid identifier and output pointer.
        ok(unsafe { CreateDXGIFactory1(&FACTORY1, &mut p) }, "DXGI")?;
        let factory = Com(p);
        for a in 0.. {
            // SAFETY: `EnumAdapters1` is method 12 of IDXGIFactory1, `EnumOutputs` method 7 of IDXGIAdapter.
            unsafe {
                if method::<Enum>(factory.0, 12)(factory.0, a, &mut p) < 0 {
                    break;
                }
                let adapter = Com(p);
                for o in 0.. {
                    if method::<Enum>(adapter.0, 7)(adapter.0, o, &mut p) < 0 {
                        break;
                    }
                    let output = Com(p);
                    // DXGI_OUTPUT_DESC: 32 UTF-16 units for the name, then the desktop rectangle.
                    let mut desc = [0i32; 24];
                    method::<unsafe extern "system" fn(Raw, *mut i32) -> i32>(output.0, 7)(output.0, desc.as_mut_ptr());
                    let screen = Rect::new(desc[16], desc[17], desc[18], desc[19]);
                    if screen.contains((at.l + at.r) / 2, (at.t + at.b) / 2) {
                        return Self::on(&adapter, &output, screen);
                    }
                }
            }
        }
        Err("no screen to film".into())
    }
    fn on(adapter: &Com, output: &Com, screen: Rect) -> Result<Self, String> {
        let (mut device, mut context, mut p, mut level) = (null_mut(), null_mut(), null_mut(), 0);
        // SAFETY: the adapter is live; an explicit adapter requires driver type 0; 7 is the only SDK version.
        let code = unsafe {
            D3D11CreateDevice(adapter.0, 0, null_mut(), 0, null(), 0, 7, &mut device, &mut level, &mut context)
        };
        ok(code, "D3D11")?;
        let (device, context) = (Com(device), Com(context));
        let output = query(output, &OUTPUT1, "IDXGIOutput1")?;
        // SAFETY: `DuplicateOutput` is method 22 of IDXGIOutput1.
        let code = unsafe {
            method::<unsafe extern "system" fn(Raw, Raw, *mut Raw) -> i32>(output.0, 22)(output.0, device.0, &mut p)
        };
        ok(code, "desktop duplication")?;
        Ok(Self { duplication: Com(p), context, device, screen })
    }
    pub fn shot(&self, area: Rect) -> Result<Shot, String> {
        // 87 is DXGI_FORMAT_B8G8R8A8_UNORM; usage 3 is a staging texture, read by the processor.
        let desc = TextureDesc {
            size: (area.w() as u32, area.h() as u32),
            mips: 1,
            layers: 1,
            format: 87,
            samples: (1, 0),
            usage: 3,
            bind: 0,
            cpu: 0x20000,
            misc: 0,
        };
        let mut p = null_mut();
        // SAFETY: `CreateTexture2D` is method 5 of ID3D11Device; complete description, no initial data.
        let code = unsafe {
            method::<unsafe extern "system" fn(Raw, *const TextureDesc, *const c_void, *mut Raw) -> i32>(
                self.device.0,
                5,
            )(self.device.0, &desc, null(), &mut p)
        };
        ok(code, "staging texture")?;
        Ok(Shot { staging: Com(p), area, pixels: vec![0; (area.w() * area.h()) as usize] })
    }
    /// Picture of a screen at rest. A new duplication always starts with the whole screen.
    pub fn still(at: Rect, area: Rect) -> Result<Shot, String> {
        let camera = Self::open(at)?;
        let mut shot = camera.shot(area)?;
        for _ in 0..10 {
            camera.next(&mut shot, 100)?;
            if shot.pixels.iter().any(|&p| p != 0) {
                return Ok(shot);
            }
        }
        Err("the screen stays black".into())
    }
    /// Waits for the next frame and copies `shot.area` from it. Gives the number of frames composed since the
    /// previous call, or `None` if nothing changed on screen for `ms`.
    pub fn next(&self, shot: &mut Shot, ms: u32) -> Result<Option<u32>, String> {
        let (d, c) = (self.duplication.0, self.context.0);
        let (mut info, mut p) = (FrameInfo::default(), null_mut());
        // SAFETY: `AcquireNextFrame` is method 8 of IDXGIOutputDuplication, `ReleaseFrame` method 14.
        let release = || unsafe { method::<unsafe extern "system" fn(Raw) -> i32>(d, 14)(d) };
        // SAFETY: same as above; valid output pointers.
        let code = unsafe {
            method::<unsafe extern "system" fn(Raw, u32, *mut FrameInfo, *mut Raw) -> i32>(d, 8)(
                d, ms, &mut info, &mut p,
            )
        };
        if code as u32 == 0x887a_0027 {
            return Ok(None);
        }
        ok(code, "next frame")?;
        let resource = Com(p);
        if info.presented == 0 {
            // Only the pointer moved.
            release();
            return Ok(Some(0));
        }
        let texture = query(&resource, &TEXTURE, "frame texture")?;
        let a = shot.area.offset(-self.screen.l, -self.screen.t);
        let area = [a.l as u32, a.t as u32, 0, a.r as u32, a.b as u32, 1];
        let mut map: (*const u8, u32, u32) = (null(), 0, 0);
        // SAFETY: methods 46, 14 and 15 of ID3D11DeviceContext. The box lies inside the screen, the staging
        // texture has its exact size, and the mapping is read row by row before being released.
        unsafe {
            method::<unsafe extern "system" fn(Raw, Raw, u32, u32, u32, u32, Raw, u32, *const u32)>(c, 46)(
                c,
                shot.staging.0,
                0,
                0,
                0,
                0,
                texture.0,
                0,
                area.as_ptr(),
            );
            type Map = unsafe extern "system" fn(Raw, Raw, u32, u32, u32, *mut (*const u8, u32, u32)) -> i32;
            ok(method::<Map>(c, 14)(c, shot.staging.0, 0, 1, 0, &mut map), "reading the frame")?;
            let w = shot.area.w() as usize;
            for (y, row) in shot.pixels.chunks_exact_mut(w).enumerate() {
                std::ptr::copy_nonoverlapping(map.0.add(y * map.1 as usize).cast(), row.as_mut_ptr(), w);
            }
            method::<unsafe extern "system" fn(Raw, Raw, u32)>(c, 15)(c, shot.staging.0, 0);
        }
        release();
        Ok(Some(info.accumulated))
    }
}
