//! Things released on the tab of a folder: Windows itself files them there.
//!
//! TabSpace copies, moves and deletes nothing. It looks for the folder that a window of the Explorer shows, asks Windows
//! for the `IDropTarget` of this folder, and passes on what the program that carries says. The keys, the choice between a
//! copy and a move, the questions about files that exist already and the refusals are those of Windows.
//!
//! **Everything runs in a helper process**, one for each thing carried: a slow folder cannot freeze the bars, the
//! extensions of the Explorer are never loaded in TabSpace, and a long copy goes on if TabSpace stops.
//!
//! A folder that is not known for certain is no folder: the answer is then the one of a bar without this.

use crate::platform::com::{Apartment, Com, Raw};
use crate::platform::window::{self, Win, wide};
use crate::recovery::isolation;
use std::fmt::Write as _;
use std::io::{BufRead as _, Write as _};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::{env, io, ptr, thread};
use windows_sys::Win32::Foundation::{HWND, POINTL};
use windows_sys::Win32::System::Com::Marshal::{CoMarshalInterface, CoReleaseMarshalData, CoUnmarshalInterface};
use windows_sys::Win32::System::Com::{CLSCTX_LOCAL_SERVER, CoTaskMemFree};
use windows_sys::Win32::System::Ole::OleInitialize;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Shell::Common::ITEMIDLIST;
use windows_sys::Win32::UI::Shell::{
    ILFree, ILIsEqual, SHBindToObject, SHCreateMemStream, SHCreateThreadRef, SHGetNameFromIDList, SHParseDisplayName,
    SHSetThreadRef, ShellWindows,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, GA_ROOT, GW_HWNDPREV, GetAncestor, GetMessageW, GetWindow, IsWindowVisible, MSG,
    MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_NOREMOVE, PM_REMOVE, PeekMessageW, PostQuitMessage,
    PostThreadMessageW, QS_ALLINPUT, TranslateMessage, WM_NULL, WM_QUIT, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows_sys::core::GUID;

// Documented, but absent from `windows-sys`.
#[link(name = "shcore", kind = "raw-dylib")]
unsafe extern "system" {
    fn SetProcessReference(punk: Raw);
}

/// Said by the helper just before it takes the thing carried.
const TAKEN: &str = "taken";
/// Argument that starts the helper.
pub const ARG: &str = "--file-away";
/// Windows of the Explorer that show a folder.
const EXPLORER: &str = "CabinetWClass";

const SHELL_WINDOWS: GUID = GUID::from_u128(0x85cb6900_4d95_11cf_960c_0080c7f4ee85);
const PROVIDER: GUID = GUID::from_u128(0x6d5140c1_7436_11ce_8034_00aa006009fa);
const TOP_BROWSER: GUID = GUID::from_u128(0x4c96be40_915c_11cf_99d3_00aa004ae837);
const BROWSER: GUID = GUID::from_u128(0x000214e2_0000_0000_c000_000000000046);
const FOLDER_VIEW: GUID = GUID::from_u128(0xcde725b0_ccc9_4519_917e_325d72fab4ce);
const PERSIST_FOLDER: GUID = GUID::from_u128(0x1ac3d9f0_175c_11d1_95be_00609797ea4f);
const FOLDER: GUID = GUID::from_u128(0x000214e6_0000_0000_c000_000000000046);
const DATA: GUID = GUID::from_u128(0x0000010e_0000_0000_c000_000000000046);
const IN_BACKGROUND: GUID = GUID::from_u128(0x3d8b0590_f691_11d2_8ea9_006097df5bd4);
const DROP_TARGET: GUID = GUID::from_u128(0x00000122_0000_0000_c000_000000000046);

/// DROPEFFECT_NONE.
const NOTHING: u32 = 0;
/// DROPEFFECT_MOVE.
const MOVE: u32 = 2;

/// True if this window may show a folder. Which one is asked only when something is carried over its tab.
pub fn shows_folder(w: Win) -> bool {
    if isolation::is_test() { isolation::folder_of(w).is_some() } else { w.class() == EXPLORER }
}

// --- In TabSpace ------------------------------------------------------------------------------

/// What a release would do now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// DROPEFFECT, never zero.
    pub effect: u32,
    /// Name of the folder, as Windows shows it.
    pub folder: String,
}

/// A question: this window, these keys, what the program that carries allows.
type Asked = (isize, u32, u32);

#[derive(Debug, Default)]
struct Said {
    answer: Option<(Asked, Offer)>,
    /// The helper has the thing carried: see [`Ticket`].
    taken: bool,
    done: Option<u32>,
    ended: bool,
}

/// The helper process that looks after the thing being carried.
#[derive(Debug)]
pub struct Courier {
    child: Child,
    /// Closed, it tells the helper to stop.
    input: Option<ChildStdin>,
    asked: Option<Asked>,
    said: Arc<Mutex<Said>>,
    filing: bool,
}

fn parts<const N: usize>(line: &str) -> Option<([i64; N], &str)> {
    let (mut out, mut rest) = ([0; N], line);
    for o in &mut out {
        let (word, left) = rest.split_once(' ').unwrap_or((rest, ""));
        (*o, rest) = (word.parse().ok()?, left);
    }
    Some((out, rest))
}

impl Said {
    fn hear(&mut self, line: &str) {
        if let Some(([w, keys, allowed, effect], name)) = line.strip_prefix("can ").and_then(parts::<4>) {
            let asked = (w as isize, keys as u32, allowed as u32);
            self.answer = Some((asked, Offer { effect: effect as u32, folder: name.to_owned() }));
        } else if let Some(([effect], _)) = line.strip_prefix("done ").and_then(parts::<1>) {
            self.done = Some(effect as u32);
        } else if line == TAKEN {
            self.taken = true;
        }
    }
}

impl Courier {
    /// `data` is the `IDataObject` that Windows gave to the window under the pointer.
    ///
    /// # Safety
    /// `data` is a valid COM object, of this thread.
    pub unsafe fn start(data: Raw) -> Option<Self> {
        const NO_WINDOW: u32 = 0x0800_0000;
        // SAFETY: guaranteed by the caller.
        let ticket = unsafe { Ticket::of(data) }?;
        let text = ticket.text();
        let mut child = Command::new(env::current_exe().ok()?)
            .arg(ARG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn()
            .ok()?;
        let (input, output) = (child.stdin.take()?, child.stdout.take()?);
        let said = Arc::<Mutex<Said>>::default();
        let to = Arc::clone(&said);
        thread::spawn(move || {
            let lock = || to.lock().unwrap_or_else(PoisonError::into_inner);
            io::BufReader::new(output).lines().map_while(Result::ok).for_each(|l| lock().hear(&l));
            // The helper is gone: what it did not take goes back now.
            let mut said = lock();
            said.ended = true;
            ticket.end(said.taken);
        });
        let mut it = Self { child, input: Some(input), asked: None, said, filing: false };
        it.tell(&text).then_some(it)
    }

    fn said(&self) -> std::sync::MutexGuard<'_, Said> {
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&mut self, line: &str) -> bool {
        self.input.as_mut().is_some_and(|i| writeln!(i, "{line}").and_then(|()| i.flush()).is_ok())
    }

    /// What a release on the tab of this window would do. `None` as long as nobody knows: this never waits.
    pub fn consult(&mut self, w: Win, keys: u32, at: POINTL, allowed: u32) -> Option<Offer> {
        let asked = (w.0, keys, allowed);
        if self.asked != Some(asked) {
            self.asked = Some(asked);
            self.tell(&format!("over {} {keys} {} {} {allowed}", w.0, at.x, at.y));
        }
        let said = self.said();
        said.answer.as_ref().filter(|a| a.0 == asked && a.1.effect != NOTHING).map(|a| a.1.clone())
    }

    /// The thing was released: Windows files it. Gives what was done with it, for the program that carried it.
    ///
    /// The program that carried it waits meanwhile, as for any folder. The messages of this thread go on being handled.
    pub fn deliver(&mut self, w: Win, keys: u32, at: POINTL, allowed: u32) -> u32 {
        // The keys of the mouse are no longer held: the answer was given while they were.
        if !self.said().answer.as_ref().is_some_and(|a| a.0.0 == w.0 && a.1.effect != NOTHING) {
            return NOTHING;
        }
        self.filing = self.tell(&format!("drop {} {keys} {} {} {allowed}", w.0, at.x, at.y));
        if !self.filing {
            return NOTHING;
        }
        loop {
            {
                let said = self.said();
                if let Some(effect) = said.done {
                    return effect & allowed;
                }
                if said.ended {
                    return NOTHING;
                }
            }
            let mut m = MSG::default();
            // SAFETY: standard message loop; `m` is valid for writing.
            unsafe {
                MsgWaitForMultipleObjectsEx(0, ptr::null(), 40, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                while PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if m.message == WM_QUIT {
                        // For the main loop. Windows goes on with the files: the helper does not need us.
                        PostQuitMessage(m.wParam as i32);
                        return NOTHING;
                    }
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
        }
    }
}

impl Drop for Courier {
    fn drop(&mut self) {
        self.input = None;
        if !self.filing {
            // Our own helper process, with nothing to lose.
            let _ = self.child.kill();
        }
    }
}

// --- From one process to the other ------------------------------------------------------------

const LOCAL: u32 = 0;
const SEEK_SET: u32 = 0;
const SEEK_CUR: u32 = 1;
type Seek = unsafe extern "system" fn(Raw, i64, u32, *mut u64) -> i32;
type ReadSome = unsafe extern "system" fn(Raw, *mut u8, u32, *mut u32) -> i32;

/// What another process needs to reach an object of this one.
///
/// Windows holds the object until somebody takes it with this. If nobody does, because the helper was stopped first, it
/// must be given back: otherwise the program that carries would keep the object, and all it holds, until its own end.
#[derive(Debug)]
struct Ticket {
    bytes: Vec<u8>,
    /// The helper looks after it. Given back twice, an object could go while someone uses it: in doubt, this is true.
    taken: bool,
}

fn stream_of(bytes: &[u8]) -> Option<Com> {
    // SAFETY: the stream copies these bytes. It is new, and ours.
    unsafe {
        Com::given(|p| {
            *p = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
            0
        })
    }
}

impl Ticket {
    /// # Safety
    /// `data` is a valid COM object, of this thread.
    unsafe fn of(data: Raw) -> Option<Self> {
        let stream = stream_of(&[])?;
        let (mut size, mut read) = (0, 0);
        // SAFETY: an empty stream, then methods 3 (Read) and 5 (Seek) of IStream, with places valid for writing.
        unsafe {
            if CoMarshalInterface(stream.raw(), &DATA, data, LOCAL, ptr::null(), 0) < 0 {
                return None;
            }
            stream.slot::<Seek>(5)(stream.raw(), 0, SEEK_CUR, &mut size);
            stream.slot::<Seek>(5)(stream.raw(), 0, SEEK_SET, ptr::null_mut());
            let mut bytes = vec![0u8; usize::try_from(size).unwrap_or(0)];
            stream.slot::<ReadSome>(3)(stream.raw(), bytes.as_mut_ptr(), bytes.len() as u32, &mut read);
            (size > 0 && u64::from(read) == size).then_some(Self { bytes, taken: false })
        }
    }

    /// The helper is gone. `taken` if it said that it was taking the object.
    fn end(mut self, taken: bool) {
        self.taken = taken;
    }

    fn text(&self) -> String {
        self.bytes.iter().fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
    }

    fn read(text: &str) -> Option<Self> {
        let pair = |i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok();
        let bytes = (0..text.len()).step_by(2).map(pair).collect::<Option<_>>()?;
        Some(Self { bytes, taken: false })
    }

    /// The object. Only the helper does this, once.
    fn take(mut self) -> Option<Com> {
        self.taken = true;
        let stream = stream_of(&self.bytes)?;
        // SAFETY: bytes written by `of` in our own process, and a place valid for writing.
        unsafe { Com::given(|p| CoUnmarshalInterface(stream.raw(), &DATA, p)) }
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if self.taken {
            return;
        }
        let _com = Apartment::enter();
        if let Some(stream) = stream_of(&self.bytes) {
            // SAFETY: what `of` wrote, from its start, and that nobody took.
            unsafe { CoReleaseMarshalData(stream.raw()) };
        }
    }
}

// --- In the helper ----------------------------------------------------------------------------

/// A place of the Explorer, freed on destruction.
struct Place(*mut ITEMIDLIST);

impl Drop for Place {
    fn drop(&mut self) {
        // SAFETY: a list that Windows gave us.
        unsafe { ILFree(self.0) };
    }
}

impl PartialEq for Place {
    fn eq(&self, other: &Self) -> bool {
        // SAFETY: two valid lists.
        unsafe { ILIsEqual(self.0, other.0) != 0 }
    }
}

impl Place {
    fn at(path: &str) -> Option<Self> {
        let mut p = ptr::null_mut();
        // SAFETY: zero-terminated text, and a place valid for writing.
        let hr = unsafe { SHParseDisplayName(wide(path).as_ptr(), ptr::null_mut(), &mut p, 0, ptr::null_mut()) };
        (hr >= 0 && !p.is_null()).then(|| Self(p))
    }
    fn name(&self) -> Option<String> {
        let mut text = ptr::null_mut();
        // SAFETY: valid list; the text is read before it is freed.
        unsafe {
            if SHGetNameFromIDList(self.0, 0, &mut text) < 0 || text.is_null() {
                return None;
            }
            let n = (0..).take_while(|&i| *text.add(i) != 0).count();
            let name = String::from_utf16_lossy(std::slice::from_raw_parts(text, n));
            CoTaskMemFree(text.cast());
            Some(name)
        }
    }
    /// What Windows does with a thing released on the background of this folder.
    fn target(&self, owner: HWND) -> Option<Com> {
        type View = unsafe extern "system" fn(Raw, HWND, *const GUID, *mut Raw) -> i32;
        // SAFETY: index 8 of IShellFolder = CreateViewObject(this, owner, in GUID, out object).
        unsafe {
            let folder = Com::given(|p| SHBindToObject(ptr::null_mut(), self.0, ptr::null_mut(), &FOLDER, p))?;
            Com::given(|p| folder.slot::<View>(8)(folder.raw(), owner, &DROP_TARGET, p))
        }
    }
}

/// VARIANT, for a number only.
#[repr(C)]
#[derive(Clone, Copy)]
struct Variant {
    kind: u16,
    reserved: [u16; 3],
    value: i64,
    more: i64,
}

/// The views of this window of the Explorer, one for each of its own tabs, with the window of each. The second answer is
/// false if something did not answer: it may be another tab of this window.
fn views(w: Win) -> Option<(Vec<(HWND, Com)>, bool)> {
    type Count = unsafe extern "system" fn(Raw, *mut i32) -> i32;
    type Item = unsafe extern "system" fn(Raw, Variant, *mut Raw) -> i32;
    type Window = unsafe extern "system" fn(Raw, *mut HWND) -> i32;
    const VT_I4: u16 = 3;
    let all = Com::create(&ShellWindows, CLSCTX_LOCAL_SERVER, &SHELL_WINDOWS)?;
    let mut count = 0;
    // SAFETY: documented tables. IShellWindows: 7 = get_Count, 8 = Item. IShellBrowser: 3 = GetWindow.
    unsafe {
        if all.slot::<Count>(7)(all.raw(), &mut count) < 0 {
            return None;
        }
        let (mut found, mut complete) = (Vec::new(), true);
        for i in 0..count {
            let index = Variant { kind: VT_I4, reserved: [0; 3], value: i.into(), more: 0 };
            let item = Com::given(|p| all.slot::<Item>(8)(all.raw(), index, p));
            let browser = item.and_then(|i| i.query(&PROVIDER)?.service(&TOP_BROWSER, &BROWSER));
            let mut own = ptr::null_mut();
            let Some(browser) = browser.filter(|b| b.slot::<Window>(3)(b.raw(), &mut own) >= 0) else {
                complete = false;
                continue;
            };
            if GetAncestor(own, GA_ROOT) == w.hwnd() {
                found.push((own, browser));
            }
        }
        Some((found, complete))
    }
}

/// The folder that a window of the Explorer shows now. `None` at the slightest doubt.
fn folder_of(w: Win) -> Option<Place> {
    if isolation::is_test() {
        return Place::at(&isolation::folder_of(w)?);
    }
    if w.class() != EXPLORER {
        return None;
    }
    let (mut all, complete) = views(w)?;
    let several = all.len() > 1;
    if several {
        // SAFETY: calls that only read, and accept a window that is gone.
        unsafe {
            all.retain(|v| IsWindowVisible(v.0) != 0);
            // The one shown is above the others.
            let windows: Vec<HWND> = all.iter().map(|v| v.0).collect();
            let covered = |h: HWND| {
                let above = |h: &HWND| Some(GetWindow(*h, GW_HWNDPREV)).filter(|a| !a.is_null());
                std::iter::successors(Some(h), above).skip(1).any(|a| windows.contains(&a))
            };
            all.retain(|v| !covered(v.0));
        }
    }
    let [(_, browser)] = all.as_slice() else { return None };
    type Folder = unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> i32;
    type Current = unsafe extern "system" fn(Raw, *mut *mut ITEMIDLIST) -> i32;
    // SAFETY: documented tables. IShellBrowser: 15 = QueryActiveShellView. IFolderView: 5 = GetFolder. IPersistFolder2:
    // 5 = GetCurFolder, whose list belongs to us.
    let place = unsafe {
        let view = browser.object(15)?.query(&FOLDER_VIEW)?;
        let folder = Com::given(|p| view.slot::<Folder>(5)(view.raw(), &PERSIST_FOLDER, p))?;
        let mut list = ptr::null_mut();
        let hr = folder.slot::<Current>(5)(folder.raw(), &mut list);
        (hr >= 0 && !list.is_null()).then(|| Place(list))?
    };
    // With several tabs, the title is the one of the tab shown: a second opinion, which costs nothing.
    (!several && complete || w.title().contains(&place.name()?)).then_some(place)
}

type Enter = unsafe extern "system" fn(Raw, Raw, u32, POINTL, *mut u32) -> i32;
type Over = unsafe extern "system" fn(Raw, u32, POINTL, *mut u32) -> i32;
type Leave = unsafe extern "system" fn(Raw) -> i32;

/// What a program that lets its things be filed in the background offers: IDataObjectAsyncCapability.
///
/// The folders of Windows then copy in a thread of their own, and nothing says when it is done: this process stopped
/// before, and nothing was filed. They are asked to file at once, in this process, which has only that to do, and the
/// program that carried is set free as if they had not been.
struct Background(Com);

/// How the thing can be filed.
enum Manner {
    /// The program that carried waits for the end.
    Waited,
    /// It goes on: it hears of the end through this.
    Free(Background),
    /// Windows would do it in the background whatever is asked: it might never be done.
    Unsure,
}

impl Background {
    fn of(data: &Com) -> Manner {
        type Set = unsafe extern "system" fn(Raw, i32) -> i32;
        type Get = unsafe extern "system" fn(Raw, *mut i32) -> i32;
        type Start = unsafe extern "system" fn(Raw, Raw) -> i32;
        let Some(it) = data.query(&IN_BACKGROUND) else { return Manner::Waited };
        // SAFETY: indices 3 to 5 of IDataObjectAsyncCapability = SetAsyncMode, GetAsyncMode, StartOperation, with their
        // signatures. No context is given: it is optional.
        unsafe {
            let wanted = || {
                let mut on = 0;
                it.slot::<Get>(4)(it.raw(), &mut on) >= 0 && on != 0
            };
            if !wanted() {
                return Manner::Waited;
            }
            it.slot::<Set>(3)(it.raw(), 0);
            if wanted() {
                return Manner::Unsure;
            }
            if it.slot::<Start>(5)(it.raw(), ptr::null_mut()) < 0 { Manner::Waited } else { Manner::Free(Self(it)) }
        }
    }

    fn end(&self, result: i32, effect: u32) {
        type End = unsafe extern "system" fn(Raw, i32, Raw, u32) -> i32;
        // SAFETY: index 7 of IDataObjectAsyncCapability = EndOperation, once after StartOperation.
        unsafe { self.0.slot::<End>(7)(self.0.raw(), result, ptr::null_mut(), effect) };
    }
}

/// The folder under the thing carried.
struct Under {
    win: Win,
    place: Place,
    name: String,
    target: Com,
    /// Released there: nothing leaves any more.
    spent: bool,
}

impl Drop for Under {
    fn drop(&mut self) {
        if !self.spent {
            // SAFETY: index 5 of IDropTarget = DragLeave. Entered when this was made.
            unsafe { self.target.slot::<Leave>(5)(self.target.raw()) };
        }
    }
}

struct Clerk {
    data: Com,
    /// Windows needs a window for its menu and its questions.
    owner: HWND,
    under: Option<Under>,
    /// The last window asked about shows no folder that can be known.
    unknown: Option<Win>,
}

impl Clerk {
    /// What a release on this window would do, and the name of its folder.
    fn over(&mut self, w: Win, keys: u32, at: POINTL, allowed: u32) -> Option<(u32, String)> {
        let mut effect = allowed;
        if let Some(u) = self.under.as_ref().filter(|u| u.win == w) {
            // SAFETY: index 4 of IDropTarget = DragOver(this, keys, point, in and out effect).
            let hr = unsafe { u.target.slot::<Over>(4)(u.target.raw(), keys, at, &mut effect) };
            return (hr >= 0).then(|| (effect & allowed, u.name.clone()));
        }
        self.under = None;
        if self.unknown == Some(w) {
            return None;
        }
        self.unknown = Some(w);
        let place = folder_of(w)?;
        let (name, target) = (place.name()?, place.target(self.owner)?);
        // SAFETY: index 3 of IDropTarget = DragEnter(this, data, keys, point, in and out effect).
        let hr = unsafe { target.slot::<Enter>(3)(target.raw(), self.data.raw(), keys, at, &mut effect) };
        if hr < 0 {
            return None;
        }
        self.unknown = None;
        self.under = Some(Under { win: w, place, name: name.clone(), target, spent: false });
        Some((effect & allowed, name))
    }

    /// Files the thing, if the window still shows the folder whose name was said. `done` hears once what the program that
    /// carried must be told.
    fn drop(&mut self, w: Win, keys: u32, at: POINTL, allowed: u32, done: impl Fn(u32)) {
        let Some(mut u) = self.under.take_if(|u| u.win == w) else { return done(NOTHING) };
        if folder_of(w).as_ref() != Some(&u.place) {
            return done(NOTHING);
        }
        let manner = Background::of(&self.data);
        if matches!(manner, Manner::Unsure) {
            return done(NOTHING);
        }
        if matches!(manner, Manner::Free(_)) {
            let mut effect = allowed;
            // SAFETY: index 4 of IDropTarget = DragOver, as in `over`.
            let hr = unsafe { u.target.slot::<Over>(4)(u.target.raw(), keys, at, &mut effect) };
            // Of a move, Windows takes the originals away itself: told of it, the program that carried would delete them,
            // before they are copied.
            done(if hr >= 0 && effect & MOVE == 0 { effect & allowed } else { NOTHING });
        }
        window::claim_front();
        u.spent = true;
        let mut effect = allowed;
        // SAFETY: index 6 of IDropTarget = Drop, with the signature of DragEnter. It takes the place of DragLeave.
        let hr = unsafe { u.target.slot::<Enter>(6)(u.target.raw(), self.data.raw(), keys, at, &mut effect) };
        let effect = if hr >= 0 { effect & allowed } else { NOTHING };
        match manner {
            Manner::Free(b) => b.end(hr, effect),
            _ => done(effect),
        }
    }
}

fn say(line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

/// Body of the helper process. False on failure.
pub fn serve() -> bool {
    let mut first = String::new();
    // SAFETY: this thread keeps COM until its end. The counter lives as long as the process.
    let (references, held) = unsafe {
        if OleInitialize(ptr::null()) < 0 {
            return false;
        }
        // Windows copies in threads of this process: each one holds this, and the process waits for them.
        let count: &'static mut i32 = Box::leak(Box::new(0));
        let count: *mut i32 = count;
        let held = Com::given(|p| SHCreateThreadRef(count, p));
        if let Some(h) = &held {
            SHSetThreadRef(h.raw());
            SetProcessReference(h.raw());
        }
        (count, held)
    };
    if io::stdin().read_line(&mut first).is_err() {
        return false;
    }
    let Some(ticket) = Ticket::read(first.trim()) else { return false };
    say(TAKEN);
    let Some(data) = ticket.take() else { return false };
    // SAFETY: a class of Windows, and a window of this thread that is never shown.
    let owner = unsafe {
        let none = ptr::null_mut();
        let class = wide("STATIC");
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            ptr::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            none,
            none,
            none,
            ptr::null(),
        )
    };
    let mut clerk = Clerk { data, owner, under: None, unknown: None };
    let (tx, rx) = mpsc::channel::<String>();
    let mut m = MSG::default();
    // SAFETY: gives this thread its queue, then call without pointer.
    let me = unsafe {
        PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_NOREMOVE);
        GetCurrentThreadId()
    };
    thread::spawn(move || {
        // SAFETY: wakes the other thread.
        let wake = || unsafe { PostThreadMessageW(me, WM_NULL, 0, 0) };
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
            wake();
        }
        drop(tx);
        wake();
    });
    let mut open = true;
    while open {
        loop {
            match rx.try_recv() {
                Ok(line) => clerk.obey(&line),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    open = false;
                    break;
                }
            }
        }
        // SAFETY: standard message loop; `m` is valid for writing.
        if open && unsafe { GetMessageW(&mut m, ptr::null_mut(), 0, 0) } > 0 {
            // SAFETY: a message just received.
            unsafe { DispatchMessageW(&m) };
        }
    }
    drop((clerk, held));
    // SAFETY: as above. Windows sends a message when the last reference goes, and writes the counter before. The references
    // of this thread and of the process are given back first.
    unsafe {
        SHSetThreadRef(ptr::null_mut());
        SetProcessReference(ptr::null_mut());
        while references.read_volatile() > 0 && GetMessageW(&mut m, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    true
}

impl Clerk {
    fn obey(&mut self, line: &str) {
        let (drop, rest) = match line.split_once(' ') {
            Some(("over", rest)) => (false, rest),
            Some(("drop", rest)) => (true, rest),
            _ => return,
        };
        let Some(([w, keys, x, y, allowed], _)) = parts::<5>(rest) else { return };
        let (w, keys, at, allowed) =
            (Win(w as isize), keys as u32, POINTL { x: x as i32, y: y as i32 }, allowed as u32);
        if drop {
            self.drop(w, keys, at, allowed, |effect| say(&format!("done {effect}")));
        } else {
            let (effect, name) = self.over(w, keys, at, allowed).unwrap_or_default();
            say(&format!("can {} {keys} {allowed} {effect} {name}", w.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::Shell::SHCreateDataObject;

    #[test]
    fn an_answer_counts_only_for_its_own_question() {
        let mut s = Said::default();
        s.hear("can 42 1 7 2 My folder");
        let offer = Offer { effect: 2, folder: "My folder".into() };
        assert_eq!(s.answer, Some(((42, 1, 7), offer)));
        s.hear("can 42 x");
        s.hear("nonsense");
        assert!(s.done.is_none() && s.answer.is_some_and(|a| a.1.effect == 2), "a broken line changed something");
        s = Said::default();
        s.hear("done 1");
        assert_eq!(s.done, Some(1));
    }

    #[test]
    fn places_are_compared_as_places() {
        // SAFETY: COM for this thread.
        unsafe { OleInitialize(ptr::null()) };
        let dir = env::temp_dir();
        let path = dir.to_string_lossy();
        let (a, b) = (Place::at(&path), Place::at(&path));
        assert!(a.is_some() && a == b);
        assert!(a != dir.parent().and_then(|p| Place::at(&p.to_string_lossy())));
        assert!(Place::at("Z:\\nowhere\\at all").is_none());
    }

    /// References held on an object.
    fn holders(c: &Com) -> u32 {
        type Count = unsafe extern "system" fn(Raw) -> u32;
        // SAFETY: indices 1 and 2 of every COM interface = AddRef, Release. They balance each other.
        unsafe {
            c.slot::<Count>(1)(c.raw());
            c.slot::<Count>(2)(c.raw())
        }
    }

    /// Handles the messages until the object is held this many times: other threads give it back through them.
    fn comes_back_to(c: &Com, n: u32) -> bool {
        let mut m = MSG::default();
        (0..500).any(|_| {
            // SAFETY: standard message loop; `m` is valid for writing.
            unsafe {
                MsgWaitForMultipleObjectsEx(0, ptr::null(), 10, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                while PeekMessageW(&mut m, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&m);
                }
            }
            holders(c) == n
        })
    }

    #[test]
    fn a_thing_that_the_helper_never_took_is_given_back() {
        // SAFETY: COM for this thread, then an object without content.
        let data = unsafe {
            OleInitialize(ptr::null());
            Com::given(|p| SHCreateDataObject(ptr::null(), 0, ptr::null(), ptr::null_mut(), &DATA, p))
        }
        .expect("an object that carries");
        let before = holders(&data);
        // SAFETY: the object above.
        let ticket = unsafe { Ticket::of(data.raw()) }.expect("a ticket");
        assert!(holders(&data) > before, "a ticket that nobody took holds the object");
        drop(ticket);
        assert!(comes_back_to(&data, before));
        // The helper started here is this program of tests, which refuses the argument and stops: it takes nothing.
        // SAFETY: the object above.
        let courier = unsafe { Courier::start(data.raw()) };
        assert!(comes_back_to(&data, before), "held {} times instead of {before}", holders(&data));
        drop(courier);
    }

    #[test]
    fn a_folder_says_what_it_would_do_with_a_file_of_the_same_disk() {
        use windows_sys::Win32::UI::Shell::ILFindLastID;
        let dir = env::temp_dir().join(format!("tabspace-filing-{}", std::process::id()));
        let inside = dir.join("inside");
        std::fs::create_dir_all(&inside).expect("a folder for the test");
        std::fs::write(dir.join("a.txt"), "a").expect("a file for the test");
        // SAFETY: COM for this thread, then a list that lives during the call.
        let data = unsafe {
            OleInitialize(ptr::null());
            let parent = Place::at(&dir.to_string_lossy()).expect("the folder");
            let file = Place::at(&dir.join("a.txt").to_string_lossy()).expect("the file");
            let items = [ILFindLastID(file.0).cast_const()];
            Com::given(|p| SHCreateDataObject(parent.0, 1, items.as_ptr(), ptr::null_mut(), &DATA, p))
        };
        let data = data.expect("an object that carries the file");
        // SAFETY: the object above.
        let ticket = unsafe { Ticket::of(data.raw()) }.expect("a ticket");
        let data = Ticket::read(&ticket.text()).and_then(Ticket::take).expect("the object again");
        ticket.end(true);
        let target = Place::at(&inside.to_string_lossy()).and_then(|p| p.target(ptr::null_mut())).expect("a target");
        let ask = |keys| {
            let (mut effect, at) = (7, POINTL { x: 10, y: 10 });
            // SAFETY: indices 3 and 5 of IDropTarget, with their signatures.
            unsafe {
                let hr = target.slot::<Enter>(3)(target.raw(), data.raw(), keys, at, &mut effect);
                target.slot::<Leave>(5)(target.raw());
                (hr >= 0, effect)
            }
        };
        let (control, button) = (8, 1);
        assert_eq!((ask(button), ask(button | control)), ((true, 2), (true, 1)));
        drop((data, target));
        std::fs::remove_dir_all(&dir).expect("the folder of the test goes");
    }
}
