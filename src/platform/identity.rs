//! What an application is for Windows: identifier, program, folder, and the documented ways to start it.

use crate::model::app_id::{App, AppId, FOLDERS, expand, is_place, is_program, shorten};
use crate::model::look::Marks;
use crate::platform::taskbar;
use crate::platform::window::{Handle, Win, open_process, process_path, wide};
use crate::recovery::dressed::OURS;
use crate::recovery::isolation;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fmt, io, ptr, slice};
use windows_sys::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows_sys::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RegGetValueW,
};
use windows_sys::Win32::UI::Shell::ApplicationActivationManager;
use windows_sys::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;
use windows_sys::core::GUID;

pub(super) type Raw = *mut c_void;

pub(super) const STORE_IID: GUID = GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99);
const ACTIVATION_IID: GUID = GUID::from_u128(0x2e941141_7f97_4756_ba1d_9decde894a3d);
/// `CreateProcess` refuses a program that asks for administrator rights.
const NEEDS_ELEVATION: i32 = 740;

/// PROPERTYKEY.
#[repr(C)]
pub(super) struct Key {
    pub set: GUID,
    pub id: u32,
}

/// PROPVARIANT, of which only texts and switches are read. `text` holds the value of the others.
#[repr(C)]
pub(super) struct Value {
    pub kind: u16,
    reserved: [u16; 3],
    pub text: *mut u16,
    more: usize,
}

impl Value {
    pub const fn empty() -> Self {
        Self { kind: 0, reserved: [0; 3], text: ptr::null_mut(), more: 0 }
    }
}

const MODEL_KEY: Key = Key { set: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), id: 5 };
pub(super) const VT_LPWSTR: u16 = 31;

/// Method `i` of a COM object.
///
/// # Safety
/// `object` is alive, and `F` is the exact signature of its method at index `i`.
pub(super) unsafe fn method<F: Copy>(object: Raw, i: usize) -> F {
    // SAFETY: a COM object starts with a pointer to its method table; the caller guarantees the rest.
    unsafe { (*object.cast::<*const *const c_void>()).add(i).cast::<F>().read() }
}

/// Identifier that the application gave to this window, for the buttons of the taskbar.
fn model_of_window(w: Win) -> Option<String> {
    type GetValue = unsafe extern "system" fn(Raw, *const Key, *mut Value) -> i32;
    type Release = unsafe extern "system" fn(Raw) -> u32;
    let mut store: Raw = ptr::null_mut();
    let mut v = Value::empty();
    // SAFETY: IPropertyStore: Release at index 2, GetValue at index 5. The text belongs to us and is freed once, after
    // having been read up to its zero.
    unsafe {
        if SHGetPropertyStoreForWindow(w.hwnd(), &STORE_IID, &mut store) < 0 || store.is_null() {
            return None;
        }
        let hr = method::<GetValue>(store, 5)(store, &MODEL_KEY, &mut v);
        method::<Release>(store, 2)(store);
        if hr < 0 || v.kind != VT_LPWSTR || v.text.is_null() {
            return None;
        }
        let n = (0..1000).take_while(|&i| *v.text.add(i) != 0).count();
        let text = String::from_utf16_lossy(slice::from_raw_parts(v.text, n));
        CoTaskMemFree(v.text.cast());
        if text.starts_with(OURS) {
            // The one of its group: the application is still itself.
            return taskbar::original_model(w);
        }
        Some(text).filter(|t| !t.is_empty())
    }
}

/// Identifier of the package of a process, for applications of the Store.
fn model_of_process(pid: u32) -> Option<String> {
    let h: Handle = open_process(pid)?;
    let mut b = [0u16; 300];
    let mut n = b.len() as u32;
    // SAFETY: `n` contains the size of the buffer, then the length of the text and its zero.
    let error = unsafe { GetApplicationUserModelId(h.0, &mut n, b.as_mut_ptr()) };
    (error == 0 && n > 1).then(|| String::from_utf16_lossy(&b[..n as usize - 1]))
}

/// Identity of the application of a window, `None` if its program is out of reach.
pub fn app_of(w: Win) -> Option<AppId> {
    let pid = w.owner_ids().0;
    let path = process_path(pid)?;
    let model = model_of_window(w).or_else(|| model_of_process(pid)).unwrap_or_default();
    Some(AppId {
        program: Path::new(&path).file_name()?.to_str()?.to_owned(),
        model: AppId::clean_model(&model),
        class: AppId::stable_class(&w.class()),
    })
}

/// The application of a window as a profile remembers it: no title, document or command line.
pub fn describe(w: Win) -> Option<App> {
    let id = app_of(w).filter(AppId::is_usable)?;
    // Windows finds a packaged application by its identifier, and its folder changes with each version.
    let place = if id.is_packaged() { String::new() } else { shorten(&process_path(w.owner_ids().0)?, &folders()) };
    let place = if is_place(&place, &id.program) { place } else { String::new() };
    Some(App { id, place, launch: true, marks: Marks::default() })
}

/// The usual folders of this computer.
fn folders() -> Vec<(&'static str, String)> {
    let of = |name: &'static str| Some((name, env::var(name.trim_matches('%')).ok().filter(|p| !p.is_empty())?));
    FOLDERS.into_iter().filter_map(of).collect()
}

/// Program registered by its installer under "App Paths".
fn registered(program: &str) -> Option<PathBuf> {
    let key = wide(&format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{program}"));
    let read = |root: HKEY| {
        let mut b = [0u16; 520];
        let mut size = (b.len() * 2) as u32;
        let kinds = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
        // SAFETY: `size` is that of the buffer; both texts live during the call. The result always ends with a zero.
        let error = unsafe {
            RegGetValueW(root, key.as_ptr(), ptr::null(), kinds, ptr::null_mut(), b.as_mut_ptr().cast(), &mut size)
        };
        let n = b.iter().position(|&c| c == 0)?;
        (error == 0).then(|| String::from_utf16_lossy(&b[..n]).trim_matches('"').to_owned())
    };
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().filter_map(read).find_map(|p| sound(&p, program))
}

/// The path if it is a complete one to this very program, which exists.
fn sound(path: &str, program: &str) -> Option<PathBuf> {
    is_place(path, program).then(|| PathBuf::from(path)).filter(|p| p.is_file())
}

/// How an application would be started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    /// By its identifier, as the Start menu does.
    Package(String),
    /// This program, without any argument.
    Program(PathBuf),
}

impl fmt::Display for Start {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Package(id) => f.write_str(id),
            Self::Program(p) => write!(f, "{}", p.display()),
        }
    }
}

/// Finds how to start an application on this computer. Nothing is started.
pub fn find(app: &App) -> Option<Start> {
    if !is_program(&app.id.program) {
        return None;
    }
    if app.id.is_packaged() {
        return Some(Start::Package(app.id.model.clone()));
    }
    let known = expand(&app.place, &folders()).and_then(|p| sound(&p, &app.id.program));
    known.or_else(|| registered(&app.id.program)).map(Start::Program)
}

/// Why an application did not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    NeedsAdministrator,
    Refused,
    /// A test starts only its own programs.
    NotForTests,
}

/// Starts an application as a double click would, without argument, document, shell or additional rights. The window
/// comes later, or never: a program that starts is not a result.
///
/// May take long: never call it from the thread that draws.
pub fn start(how: &Start) -> Result<(), Failure> {
    match how {
        _ if !isolation::may_start(how) => Err(Failure::NotForTests),
        Start::Package(id) => activate(id).then_some(()).ok_or(Failure::Refused),
        Start::Program(path) => {
            let mut c = Command::new(path);
            // Those of a test, or of a developer, are not for other programs.
            for (k, _) in env::vars_os().filter(|(k, _)| k.to_string_lossy().starts_with("TABSPACE_")) {
                c.env_remove(k);
            }
            c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            if let Some(folder) = path.parent() {
                c.current_dir(folder);
            }
            c.spawn().map(drop).map_err(|e: io::Error| match e.raw_os_error() {
                Some(NEEDS_ELEVATION) => Failure::NeedsAdministrator,
                _ => Failure::Refused,
            })
        }
    }
}

fn activate(id: &str) -> bool {
    type Activate = unsafe extern "system" fn(Raw, *const u16, *const u16, i32, *mut u32) -> i32;
    type Release = unsafe extern "system" fn(Raw) -> u32;
    /// AO_NOERRORUI: we tell the user ourselves.
    const QUIET: i32 = 2;
    let (id, mut pid, mut manager) = (wide(id), 0, ptr::null_mut());
    // SAFETY: COM is opened and closed on this thread. IApplicationActivationManager: Release at index 2,
    // ActivateApplication at index 3; the identifier lives during the call, and there is no argument.
    unsafe {
        let opened = CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let hr = CoCreateInstance(
            &ApplicationActivationManager,
            ptr::null_mut(),
            CLSCTX_LOCAL_SERVER,
            &ACTIVATION_IID,
            &mut manager,
        );
        let done = hr >= 0 && !manager.is_null() && {
            let hr = method::<Activate>(manager, 3)(manager, id.as_ptr(), ptr::null(), QUIET, &mut pid);
            method::<Release>(manager, 2)(manager);
            hr >= 0
        };
        if opened {
            CoUninitialize();
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(program: &str, place: &str) -> App {
        App {
            id: AppId { program: program.into(), ..AppId::default() },
            place: place.into(),
            launch: true,
            marks: Marks::default(),
        }
    }

    #[test]
    fn a_program_is_found_only_where_it_really_is() {
        let found = find(&app("cmd.exe", r"%SystemRoot%\System32\cmd.exe"));
        assert!(matches!(&found, Some(Start::Program(p)) if p.is_file()), "{found:?}");
        assert_eq!(find(&app("cmd.exe", r"%SystemRoot%\Nowhere\cmd.exe")), None, "no search in other folders");
        assert_eq!(find(&app("cmd.exe", r"%SystemRoot%\System32\notepad.exe")), None, "another program");
        assert_eq!(find(&app("tabspace-nothing.exe", "")), None);
    }

    #[test]
    fn a_packaged_application_is_started_by_its_identifier() {
        let mut a = app("Calc.exe", r"C:\elsewhere\Calc.exe");
        a.id.model = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into();
        assert_eq!(find(&a), Some(Start::Package(a.id.model.clone())));
    }
}
