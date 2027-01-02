//! Writes the files that a gesture changes, without making the gesture wait for the disk.
//!
//! A file is safe once the disk has answered: a few milliseconds most often, much more when the disk is busy. The files
//! are written one after the other, in the order they were given, and only the last content of each: what is on the disk
//! is a state that TabSpace was in. The recovery journal never comes here: no window changes before it is written.

#![forbid(unsafe_code)]

use super::*;
use std::collections::VecDeque;
use std::io::{self, ErrorKind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

/// What a file must become.
#[derive(Debug)]
struct Page {
    path: PathBuf,
    /// Without it, the file goes.
    text: Option<String>,
    /// For the log.
    what: &'static str,
    diary: Diary,
}

impl Page {
    fn write(&self) -> io::Result<()> {
        match &self.text {
            Some(text) => persist::replace(&self.path, text),
            None => {
                fs::remove_file(&self.path).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
            }
        }
    }
}

#[derive(Debug, Default)]
struct Desk {
    pages: VecDeque<Page>,
    /// A thread is writing. It ends with the last page: nothing stays when nothing changes.
    busy: bool,
}

#[derive(Debug)]
pub(super) struct Scribe {
    desk: Mutex<Desk>,
    free: Condvar,
    failed: AtomicBool,
}

pub(super) static SCRIBE: Scribe = Scribe::new();

impl Scribe {
    const fn new() -> Self {
        Self {
            desk: Mutex::new(Desk { pages: VecDeque::new(), busy: false }),
            free: Condvar::new(),
            failed: AtomicBool::new(false),
        }
    }

    fn desk(&self) -> MutexGuard<'_, Desk> {
        self.desk.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes this text in this file, or removes the file, as soon as possible.
    pub fn hand(&'static self, path: PathBuf, text: Option<String>, what: &'static str, diary: &Diary) {
        let mut desk = self.desk();
        desk.pages.retain(|p| p.path != path);
        desk.pages.push_back(Page { path, text, what, diary: diary.clone() });
        if desk.busy {
            return;
        }
        desk.busy = true;
        drop(desk);
        // Without a thread, the files are written all the same.
        if thread::Builder::new().spawn(|| self.work()).is_err() {
            self.work();
        }
    }

    fn work(&self) {
        loop {
            let mut desk = self.desk();
            let Some(page) = desk.pages.pop_front() else {
                desk.busy = false;
                self.free.notify_all();
                return;
            };
            drop(desk);
            if let Err(e) = page.write() {
                self.failed.store(true, Ordering::Relaxed);
                page.diary.note(&format!("{} cannot be remembered: {e}", page.what));
            }
        }
    }

    /// Waits until everything given is on the disk.
    pub fn settle(&self) {
        let desk = self.desk();
        drop(self.free.wait_while(desk, |d| d.busy).unwrap_or_else(PoisonError::into_inner));
    }

    /// True once after a failure: what was given must be given again.
    pub fn failed(&self) -> bool {
        self.failed.swap(false, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let at = std::env::temp_dir().join(format!("tabspace-scribe-{name}-{}", std::process::id()));
        fs::create_dir_all(&at).expect("a folder");
        at
    }

    #[test]
    fn after_the_wait_each_file_has_its_last_content() {
        static S: Scribe = Scribe::new();
        let at = folder("last");
        let diary = Diary::new(at.clone());
        let (a, b) = (at.join("a.txt"), at.join("b.txt"));
        for n in 0..50 {
            S.hand(a.clone(), Some(n.to_string()), "a", &diary);
            S.hand(b.clone(), (n % 2 == 0).then(|| n.to_string()), "b", &diary);
        }
        S.settle();
        assert_eq!(fs::read_to_string(&a).expect("a"), "49");
        assert!(!b.exists(), "the last order was to remove it");
        assert!(!S.failed());
        // Nobody writes any more: the next one is written too.
        S.hand(b.clone(), Some("again".into()), "b", &diary);
        S.settle();
        assert_eq!(fs::read_to_string(&b).expect("b"), "again");
        fs::remove_dir_all(at).expect("the folder goes");
    }

    #[test]
    fn a_failure_is_said_once() {
        static S: Scribe = Scribe::new();
        let at = folder("failure");
        // A folder has the name of the file.
        let taken = at.join("taken.txt");
        fs::create_dir_all(taken.join("inside")).expect("a folder");
        S.hand(taken, Some("text".into()), "a file", &Diary::new(at.clone()));
        S.settle();
        assert!(S.failed() && !S.failed());
        fs::remove_dir_all(at).expect("the folder goes");
    }
}
