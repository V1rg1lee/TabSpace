//! A file put beside the program must never be taken for a part of Windows.
//!
//! The portable version runs from any folder, the one of the downloads included, where a site may have left a `dwmapi.dll`.
//! Every library of Windows gets a false copy beside the program, which leaves a mark if it is loaded: at the start, by
//! Windows itself, or later, by a part of Windows that asks for another one.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::{env, fs};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetErrorMode};
use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let it = Self(env::temp_dir().join(format!("tabspace-planted-{}-{name}", std::process::id())));
        fs::create_dir_all(&it.0).expect("a folder");
        it
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The false library, compiled once.
fn decoy() -> &'static [u8] {
    static DECOY: OnceLock<Vec<u8>> = OnceLock::new();
    DECOY.get_or_init(|| {
        let at = Folder::new("decoy");
        let made = at.0.join("decoy.dll");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/planted/decoy.rs");
        let options = "--edition 2024 --crate-type cdylib -C panic=abort -C opt-level=s -C target-feature=+crt-static";
        let compiler = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let end = Command::new(compiler).args(options.split(' ')).arg("-o").arg(&made).arg(source).status();
        assert!(end.expect("the compiler").success(), "the false library was not compiled");
        fs::read(made).expect("the false library")
    })
}

/// Names of the libraries of Windows.
fn libraries() -> Vec<String> {
    let windows = PathBuf::from(env::var_os("SystemRoot").expect("the folder of Windows"));
    let files = fs::read_dir(windows.join("System32")).expect("its libraries").flatten();
    files.map(|f| f.file_name().to_string_lossy().to_lowercase()).filter(|n| n.ends_with(".dll")).collect()
}

/// Puts a false copy of each library in this folder.
fn plant(folder: &Path) {
    /// A file of NTFS has at most 1,024 names.
    const NAMES: usize = 1000;
    for (i, names) in libraries().chunks(NAMES).enumerate() {
        let first = folder.join(format!("false-{i}"));
        fs::write(&first, decoy()).expect("a false library");
        for n in names {
            fs::hard_link(&first, folder.join(n)).expect("another name of it");
        }
    }
}

/// The false libraries that were loaded.
fn loaded(folder: &Path) -> Vec<String> {
    let files = fs::read_dir(folder).expect("the folder").flatten();
    files.map(|f| f.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".hit")).collect()
}

/// Runs a copy of `exe` from a folder where each library of Windows has a false copy.
fn runs_among_false_ones(exe: &str, orders: &[&str]) {
    let name = Path::new(exe).file_name().expect("a file");
    let folder = Folder::new(&name.to_string_lossy());
    plant(&folder.0);
    fs::copy(exe, folder.0.join(name)).expect("a copy of the program");
    // SAFETY: call without pointer. Programs started from here inherit it: Windows shows no box if one of them cannot start.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS) };
    for order in orders {
        let end = Command::new(folder.0.join(name))
            .arg(order)
            .current_dir(&folder.0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("started");
        // Unable to load a library, Windows ends the program with a code of its own, 0xc000….
        let code = end.code().unwrap_or(i32::MIN);
        assert!((0..1000).contains(&code), "{} {order}: ended with {code:#x}", name.display());
        assert_eq!(loaded(&folder.0), [""; 0], "{} {order}", name.display());
    }
}

/// Asks Windows for a library, as a part of Windows would do.
fn load(name: &str) {
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a name that ends with a zero. The false library refuses to be loaded: nothing to give back.
    let h = unsafe { LoadLibraryW(name.as_ptr()) };
    assert!(h.is_null(), "a false library stayed");
}

#[test]
fn a_library_asked_for_by_name_later_comes_from_windows_only() {
    const NAME: &str = "tabspace-decoy.dll";
    let folder = Folder::new("later");
    fs::write(folder.0.join(NAME), decoy()).expect("a false library");
    let before = env::current_dir().expect("a folder");
    env::set_current_dir(&folder.0).expect("the folder");
    load(NAME);
    let marks = loaded(&folder.0);
    assert_eq!(marks.len(), 1, "without a mark, the tests see nothing");
    fs::remove_file(folder.0.join(&marks[0])).expect("the mark goes");
    tabspace::platform::system::trust_windows_only();
    load(NAME);
    env::set_current_dir(before).expect("the folder before");
    assert_eq!(loaded(&folder.0), [""; 0]);
}

#[test]
fn the_helper_loads_only_what_belongs_to_windows() {
    runs_among_false_ones(env!("CARGO_BIN_EXE_tabspace-cli"), &["--version", "--help"]);
}

/// `--file-away` is the helper of the files: it starts COM, then ends, for nobody speaks to it.
#[test]
fn the_program_loads_only_what_belongs_to_windows() {
    runs_among_false_ones(env!("CARGO_BIN_EXE_tabspace"), &["list", "--file-away"]);
}
