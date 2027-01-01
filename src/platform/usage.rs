//! What TabSpace costs the computer: its memory and what it is made of, its processor time, what it holds of Windows.
//!
//! Every figure is read from Windows or counted here. What nothing accounts for is shown as such.

use crate::platform::window::Handle;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::{mem, ptr};
use windows_sys::Win32::Foundation::{FILETIME, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Memory::{
    GetProcessHeap, HeapLock, HeapUnlock, HeapWalk, MEM_COMMIT, MEM_IMAGE, MEM_PRIVATE, MEMORY_BASIC_INFORMATION,
    PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_READWRITE, PAGE_WRITECOPY, PROCESS_HEAP_ENTRY,
    VirtualQuery,
};
use windows_sys::Win32::System::ProcessStatus::{
    GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
};
use windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows_sys::Win32::System::SystemServices::PROCESS_HEAP_ENTRY_BUSY;
use windows_sys::Win32::System::Threading::{
    GR_GDIOBJECTS, GR_USEROBJECTS, GetCurrentProcess, GetGuiResources, GetProcessHandleCount, GetProcessTimes,
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Bytes of the images being drawn or shown, counted where they are made and freed.
static IMAGES: AtomicUsize = AtomicUsize::new(0);
/// Process that returns the windows if this one dies, 0 before it started.
static GUARDIAN: AtomicU32 = AtomicU32::new(0);

pub fn image_made(bytes: usize) {
    IMAGES.fetch_add(bytes, Ordering::Relaxed);
}
pub fn image_freed(bytes: usize) {
    IMAGES.fetch_sub(bytes, Ordering::Relaxed);
}
pub fn guardian_is(pid: u32) {
    GUARDIAN.store(pid, Ordering::Relaxed);
}

/// What the private memory is made of, in bytes. The parts add up to the total.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Parts {
    pub images: usize,
    /// In use in the heap: the data of TabSpace, and those of the parts of Windows it calls.
    pub data: usize,
    /// Kept in the heap for what comes next.
    pub spare: usize,
    /// Own copies of what programs and libraries write in their files.
    pub libraries: usize,
    pub stacks: usize,
    /// The other process, whole.
    pub guardian: usize,
    pub other: usize,
}

impl Parts {
    pub const fn all(self) -> [usize; 7] {
        [self.images, self.data, self.spare, self.libraries, self.stacks, self.guardian, self.other]
    }

    pub fn total(self) -> usize {
        self.all().iter().sum()
    }

    /// Gives to `other` what is left of `private`. The figures are not read at the same instant: a part never takes more
    /// than what remains.
    fn within(mut self, private: usize) -> Self {
        let mut left = private;
        for part in [&mut self.images, &mut self.libraries, &mut self.stacks, &mut self.data, &mut self.spare] {
            *part = (*part).min(left);
            left -= *part;
        }
        self.other = left;
        self
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Usage {
    pub parts: Parts,
    /// In the memory chips at this moment, what other programs share included.
    pub physical: usize,
    /// Share of the whole processor since the last look, in percent. `None` at the first one.
    pub now: Option<f64>,
    /// Same, since TabSpace started.
    pub since_start: f64,
    pub threads: u32,
    pub handles: u32,
    pub gdi: u32,
    pub user: u32,
}

/// Looks at the cost from time to time.
#[derive(Debug, Default)]
pub struct Meter {
    /// Time of the last look, and processor time used until then, in units of 100 ns.
    last: Option<(u64, u64)>,
    pub seen: Usage,
}

impl Meter {
    pub fn look(&mut self) {
        // SAFETY: gives a constant that needs no closing.
        let me = unsafe { GetCurrentProcess() };
        let pid = GUARDIAN.load(Ordering::Relaxed);
        // SAFETY: right to read figures only; closed by `Handle`.
        let other = (pid != 0).then(|| Handle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) }));
        let guardian = other.as_ref().map(|h| h.0).filter(|h| !h.is_null());
        let ((private, physical), (theirs, their_physical)) = (memory(me), guardian.map_or((0, 0), memory));
        let (mut all, libraries) = pieces();
        let data = mark_heap(&mut all);
        let sum = |which: fn(&Piece) -> bool| all.iter().filter(|p| which(p)).map(|p| p.given).sum::<usize>();
        let (stacks, spare) = (sum(|p| p.guarded), sum(|p| p.heap).saturating_sub(data));
        let images = IMAGES.load(Ordering::Relaxed);
        let parts = Parts { images, data, spare, libraries, stacks, guardian: theirs, other: 0 }.within(private);

        let (born, mine) = times(me).unwrap_or_default();
        let used = mine + guardian.and_then(times).map_or(0, |t| t.1);
        let mut now = FILETIME::default();
        // SAFETY: writes one structure.
        unsafe { GetSystemTimeAsFileTime(&mut now) };
        let now = ticks(now);
        let share = self.last.map(|(at, before)| percent(used.saturating_sub(before), now.saturating_sub(at)));
        self.last = Some((now, used));
        // SAFETY: counts of our own process.
        let (gdi, user) = unsafe { (GetGuiResources(me, GR_GDIOBJECTS), GetGuiResources(me, GR_USEROBJECTS)) };
        self.seen = Usage {
            parts,
            physical: physical + their_physical,
            now: share,
            since_start: percent(used, now.saturating_sub(born)),
            threads: threads(&[std::process::id(), pid]),
            handles: handles(me) + guardian.map_or(0, handles),
            gdi,
            user,
        };
    }
}

const fn ticks(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}

/// Share of all the processors together, as in the Task Manager.
fn percent(used: u64, elapsed: u64) -> f64 {
    let processors = std::thread::available_parallelism().map_or(1, usize::from);
    if elapsed == 0 { 0.0 } else { (used as f64 * 100.0 / elapsed as f64 / processors as f64).min(100.0) }
}

/// Private memory and physical memory.
fn memory(process: HANDLE) -> (usize, usize) {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = mem::size_of_val(&m) as u32;
    // SAFETY: `m` has the size announced, and starts as the shorter structure.
    let ok = unsafe { GetProcessMemoryInfo(process, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size) } != 0;
    if ok { (m.PrivateUsage, m.WorkingSetSize) } else { (0, 0) }
}

/// Time of the start, and processor time used.
fn times(process: HANDLE) -> Option<(u64, u64)> {
    let (mut born, mut end, mut kernel, mut user) = Default::default();
    // SAFETY: writes four structures.
    let ok = unsafe { GetProcessTimes(process, &mut born, &mut end, &mut kernel, &mut user) } != 0;
    ok.then(|| (ticks(born), ticks(kernel) + ticks(user)))
}

fn handles(process: HANDLE) -> u32 {
    let mut n = 0;
    // SAFETY: writes one number.
    unsafe { GetProcessHandleCount(process, &mut n) };
    n
}

fn threads(pids: &[u32]) -> u32 {
    // SAFETY: closed by `Handle`.
    let all = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if all == INVALID_HANDLE_VALUE {
        return 0;
    }
    let all = Handle(all);
    let mut p = PROCESSENTRY32W { dwSize: mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut n = 0;
    // SAFETY: valid handle, `p` has the size announced.
    let mut more = unsafe { Process32FirstW(all.0, &mut p) };
    while more != 0 {
        if p.th32ProcessID != 0 && pids.contains(&p.th32ProcessID) {
            n += p.cntThreads;
        }
        // SAFETY: same.
        more = unsafe { Process32NextW(all.0, &mut p) };
    }
    n
}

/// Memory reserved in one piece: a stack, a part of the heap, an image.
#[derive(Debug, Clone, Copy)]
struct Piece {
    from: usize,
    to: usize,
    /// Bytes really given by Windows.
    given: usize,
    /// Has the guard page of a stack.
    guarded: bool,
    heap: bool,
}

/// Walks through the memory of this process. Gives its private pieces, and the bytes that programs and libraries may write.
fn pieces() -> (Vec<Piece>, usize) {
    const WRITABLE: u32 = PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
    let (mut all, mut libraries) = (Vec::<Piece>::new(), 0);
    let mut at = ptr::null::<core::ffi::c_void>();
    let mut r = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: only asks about an address, whatever it holds; `r` has the size announced.
    while unsafe { VirtualQuery(at, &mut r, mem::size_of_val(&r)) } != 0 {
        let Some(next) = (r.BaseAddress as usize).checked_add(r.RegionSize) else { break };
        if r.State == MEM_COMMIT && r.Type == MEM_IMAGE && r.Protect & WRITABLE != 0 {
            libraries += r.RegionSize;
        } else if r.State == MEM_COMMIT && r.Type == MEM_PRIVATE {
            let from = r.AllocationBase as usize;
            if all.last().is_none_or(|p| p.from != from) {
                all.push(Piece { from, to: next, given: 0, guarded: false, heap: false });
            }
            if let Some(p) = all.last_mut() {
                p.to = next;
                p.given += r.RegionSize;
                p.guarded |= r.Protect & PAGE_GUARD != 0;
            }
        }
        at = next as *const _;
    }
    (all, libraries)
}

/// Marks the pieces of the heap of this process, and gives the bytes in use there. What Windows sums up by itself
/// (`HeapSummary`) says more than the heap really has. Other heaps are small, and can vanish at any time: they are left out.
fn mark_heap(all: &mut [Piece]) -> usize {
    let mut used = 0;
    let mut e = PROCESS_HEAP_ENTRY::default();
    let mut near = 0;
    // SAFETY: this heap lasts as long as the process. It is locked during the walk, which allocates nothing.
    unsafe {
        let heap = GetProcessHeap();
        if HeapLock(heap) == 0 {
            return 0;
        }
        while HeapWalk(heap, &mut e) != 0 {
            if u32::from(e.wFlags) & PROCESS_HEAP_ENTRY_BUSY != 0 {
                used += e.cbData as usize + usize::from(e.cbOverhead);
            }
            let at = e.lpData as usize;
            let holds = |p: &Piece| (p.from..p.to).contains(&at);
            if !all.get(near).is_some_and(holds) {
                near = all.partition_point(|p| p.to <= at);
            }
            if let Some(p) = all.get_mut(near).filter(|p| holds(p)) {
                p.heap = true;
            }
        }
        HeapUnlock(heap);
    }
    used
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_add_up_to_what_windows_says() {
        let p = Parts { images: 50, data: 30, spare: 9, libraries: 10, stacks: 5, guardian: 7, other: 0 };
        let whole = p.within(120);
        assert_eq!((whole.other, whole.total()), (16, 127));
        // Read at two instants, they may seem to be more than the whole.
        let less = p.within(70);
        assert_eq!((less.images, less.libraries, less.stacks, less.data, less.spare, less.other), (50, 10, 5, 5, 0, 0));
        assert_eq!(less.total(), 77);
    }

    #[test]
    fn a_look_reads_this_process_and_its_images() {
        let mut m = Meter::default();
        let started = std::time::Instant::now();
        m.look();
        let took = started.elapsed();
        assert_eq!(m.seen.now, None);
        let first = m.seen.parts;
        // 64 MB more in the heap are seen there.
        let kept = std::hint::black_box(vec![7u8; 64 << 20]);
        m.look();
        let parts = m.seen.parts;
        println!("{took:?} {first:?}");
        // Nothing is counted twice: something always stays unexplained, if only what Windows keeps for the process.
        assert!(first.other > 0, "{first:?}");
        assert!(parts.data >= first.data + kept.len() / 2, "{first:?} {parts:?}");
        assert!(parts.stacks > 0 && parts.libraries > 0 && m.seen.threads > 0 && m.seen.handles > 0);
        assert!(m.seen.now.is_some_and(|n| (0.0..=100.0).contains(&n)));

        drop(kept);
        // SAFETY: gives a constant that needs no closing.
        let private = || memory(unsafe { GetCurrentProcess() }).0;
        let (before, counted) = (private(), IMAGES.load(Ordering::Relaxed));
        let image = crate::platform::gfx::Canvas::new(4096, 4096, 96);
        let (with, held) = (private() - before, IMAGES.load(Ordering::Relaxed) - counted);
        drop(image);
        assert!(with.abs_diff(held) < held / 4, "{with} {held}");
    }
}
