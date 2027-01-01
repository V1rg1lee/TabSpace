//! Files released on the tab of a folder. The test windows stand for windows of the Explorer, and their folders are in the
//! state folder of the test: everything else, the copy and the questions included, is done by Windows as in daily use.

use super::commanding::{asks, hint};
use super::dragging::Hold;
use super::experience::ids;
use super::*;
use std::path::PathBuf;
use tabspace::recovery::isolation::FOLDERS;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_ESCAPE};

struct Desk {
    source: TestWindow,
    origin: PathBuf,
    inbox: PathBuf,
}

const FROM: (i32, i32) = (1350, 760);

fn read(p: &std::path::Path) -> Option<String> {
    fs::read_to_string(p).ok()
}

impl Desk {
    fn file(&self, name: &str, text: &str) -> Check {
        fs::write(self.origin.join(name), text).map_err(|e| e.to_string())
    }
    /// Carries the files to this tab, looks at what is announced, and lets go.
    fn release(&self, at: (i32, i32), held: &[u16], says: &str) -> Check {
        self.source.heard();
        click(1300, 612);
        ensure!(until(|| win::foreground() == self.source.win), "the source is not in front: {}", front());
        let mut h = Hold::on(FROM);
        h.to((at.0, at.1 + 120), 20);
        held.iter().for_each(|&k| key_part(k, true));
        h.to(at, 10);
        let said = until(|| {
            // Windows asks again only when the pointer moves, for some programs.
            h.to((at.0 + 1, at.1), 1);
            h.to(at, 1);
            hint().contains(says) && (says.is_empty() || !hint().is_empty())
        });
        let words = hint();
        drop(h);
        pause(60);
        held.iter().for_each(|&k| key_part(k, false));
        ensure!(said, "{words:?} instead of {says:?}");
        Ok(())
    }
    /// The program that carried is told what was done, and goes on.
    fn told(&self) -> Result<String, String> {
        let mut all = Vec::new();
        let over = until(|| {
            all.extend(self.source.heard());
            all.iter().any(|l| l.starts_with("released"))
        });
        ensure!(over, "still carrying");
        Ok(all.concat())
    }
}

/// A question of Windows, asked by the helper of the TabSpace that the bench started: another one may be in daily use.
fn question() -> Option<Win> {
    let mine = exe("tabspace.exe").to_string_lossy().to_lowercase();
    let ours = |w: &Win| {
        let path = win::process_path(w.owner_ids().0).unwrap_or_default().to_lowercase();
        path == mine && !w.class().starts_with("TabSpace") && w.visible()
    };
    win::applications().into_iter().find(|w| ours(w) && Some(*w) != manager_window())
}

/// Closes what Windows still asks when the scenario ends, even on a failure: nobody else would answer.
struct NoQuestionLeft;

impl Drop for NoQuestionLeft {
    fn drop(&mut self) {
        // Nothing may have been asked yet: the helper has just been told.
        pause(300);
        let gone = until(|| match question() {
            Some(w) => {
                w.request_close();
                pause(200);
                false
            }
            None => true,
        });
        if !gone {
            println!("      a question of Windows is still open");
        }
    }
}

fn manager_window() -> Option<Win> {
    workspaces::manager()
}

/// A folder of many files, from a program that lets Windows copy in the background, as the Explorer does: all of them
/// arrive, and that program is free before the end.
pub fn folder_many() -> Check {
    let _quiet = NoQuestionLeft;
    const MANY: usize = 1500;
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let _app = Instance::start();
    let dir = state_dir();
    let (origin, inbox) = (dir.join("origin"), dir.join("inbox"));
    let pile = origin.join("pile");
    for d in [&pile, &inbox] {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    for i in 0..MANY {
        fs::write(pile.join(format!("{i}.txt")), "x").map_err(|e| e.to_string())?;
    }
    fs::write(dir.join(FOLDERS), format!("{} {}\n", b.win.0, inbox.display())).map_err(|e| e.to_string())?;
    let carries = format!("drags={}", pile.display());
    let source = TestWindow::new("Source", (1150, 600, 420, 260), &[&carries, "background"]);
    let d = Desk { source, origin, inbox };
    order(&format!("group {}", ids(&[a.win, b.win])));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    let count = |p: PathBuf| fs::read_dir(p).map_or(0, |r| r.count());
    for (held, says) in [(&[VK_CONTROL][..], "Copy to"), (&[][..], "Move to")] {
        _ = fs::remove_dir_all(d.inbox.join("pile"));
        d.release(one()?.tab_point(1)?, held, says)?;
        let told = d.told()?;
        let here = count(d.inbox.join("pile"));
        let want = if held.is_empty() { "released effect=0" } else { "released effect=1" };
        ensure!(told.contains(want), "{says}: the program that carried was told {told}");
        let all = || count(d.inbox.join("pile")) == MANY;
        ensure!(dragging::until_ms(20_000, all), "{says}: {} of {MANY} arrived", count(d.inbox.join("pile")));
        let left = || count(d.origin.join("pile")) == if held.is_empty() { 0 } else { MANY };
        ensure!(until(left), "{says}: {} left", count(d.origin.join("pile")));
        let mut heard = told.clone();
        let filed = || {
            heard += &d.source.heard().concat();
            heard.contains("filed")
        };
        ensure!(until(filed), "{says}: the program that carried never heard of the end");
        println!("      {says}: {here} of {MANY} there when the program that carried went on");
    }
    Ok(())
}

/// Moved, copied with Ctrl, several at once, inside a stack; a question when the name is taken; nothing at all when the
/// folder is not there, when the window shows none, or when the user does not want it.
pub fn folder_tabs() -> Check {
    let _quiet = NoQuestionLeft;
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    let a = TestWindow::new("Alpha", (150, 220, 800, 520), &[]);
    let b = TestWindow::new("Beta", (420, 300, 620, 420), &[]);
    let c = TestWindow::new("Gamma", (90, 330, 700, 460), &[]);
    let app = Instance::start();
    let dir = state_dir();
    let (origin, inbox, gone) = (dir.join("origin"), dir.join("inbox"), dir.join("gone"));
    for d in [&origin, &inbox] {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let folders = format!("{} {}\n{} {}\n", b.win.0, inbox.display(), c.win.0, gone.display());
    fs::write(dir.join(FOLDERS), folders).map_err(|e| e.to_string())?;
    let (one_file, two) = (origin.join("one.txt"), origin.join("two.txt"));
    let carries = format!("drags={}|{}", one_file.display(), two.display());
    let source = TestWindow::new("Source", (1150, 600, 420, 260), &[&carries]);
    let d = Desk { source, origin, inbox };
    let text = |dir: &PathBuf, name: &str| read(&dir.join(name));
    let here = |dir: &PathBuf, name: &'static str, t: &'static str| {
        let p = dir.join(name);
        move || read(&p).as_deref() == Some(t)
    };

    order(&format!("group {}", ids(&[a.win, b.win, c.win])));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    let tab = |n: usize| one()?.tab_point(n);

    // Two files, moved: same disk, no key.
    d.file("one.txt", "first")?;
    d.file("two.txt", "second")?;
    d.release(tab(1)?, &[], "Move to")?;
    ensure!(until(here(&d.inbox, "two.txt", "second")) && until(here(&d.inbox, "one.txt", "first")), "not moved");
    ensure!(until(|| text(&d.origin, "one.txt").is_none() && text(&d.origin, "two.txt").is_none()), "left behind");
    d.told()?;
    ensure!(hint().is_empty(), "the words stay: {:?}", hint());

    // Copied with Ctrl, on the tab of a folder inside a stack.
    let names = ["one.txt", "two.txt"];
    names.iter().for_each(|n| _ = fs::remove_file(d.inbox.join(n)));
    d.file("one.txt", "first again")?;
    d.file("two.txt", "second again")?;
    let (x, y) = tab(1)?;
    click(x, y);
    ensure!(until(|| win::foreground() == b.win), "Beta not active: {}", front());
    asks(&["command", "run", "stacks.create"])?;
    ensure!(until(|| one().is_ok_and(|g| g.stacks.len() == 1)), "no stack: {:?}", one());
    keys(&[VK_ESCAPE]);
    d.release(tab(1)?, &[VK_CONTROL], "Copy to")?;
    ensure!(
        until(here(&d.inbox, "one.txt", "first again")) && until(here(&d.inbox, "two.txt", "second again")),
        "no copy"
    );
    ensure!(names.iter().all(|n| text(&d.origin, n).is_some()), "a copy took the originals away");
    let told = d.told()?;
    ensure!(told.contains("effect=1"), "the program that carried was told {told}");

    // The names are taken: Windows asks, TabSpace goes on working meanwhile, and a refusal changes nothing.
    d.file("one.txt", "another")?;
    d.file("two.txt", "another")?;
    d.release(tab(1)?, &[], "Move to")?;
    ensure!(until(|| question().is_some()), "Windows asks nothing");
    ensure!(text(&d.inbox, "one.txt").as_deref() == Some("first again"), "replaced before the answer");
    let (x, y) = tab(0)?;
    click(x, y);
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(a.win))), "TabSpace waits for the answer");
    let asks = question().ok_or("the question is gone")?;
    // SAFETY: a window of our own helper, without pointer.
    unsafe { PostMessageW(asks.hwnd(), WM_CLOSE, 0, 0) };
    ensure!(until(|| question().is_none()), "the question stays");
    d.told()?;
    pause(300);
    for n in names {
        ensure!(text(&d.origin, n).as_deref() == Some("another"), "{n} left in spite of the refusal");
        ensure!(text(&d.inbox, n).is_some_and(|t| t.ends_with("again")), "{n} replaced in spite of the refusal");
    }

    // A folder that is not there, a window that shows none, and a user who does not want it.
    let untouched = |what: &str| {
        let told = d.told()?;
        ensure!(told.contains("effect=0"), "{what}: {told}");
        ensure!(names.iter().all(|n| text(&d.origin, n).as_deref() == Some("another")), "{what}: a file left");
        Ok::<(), String>(())
    };
    d.release(tab(2)?, &[], "")?;
    untouched("no such folder")?;
    d.release(tab(0)?, &[], "")?;
    untouched("no folder")?;
    drop(app);
    let set = dir.join("settings.txt");
    let old = fs::read_to_string(&set).unwrap_or_default();
    fs::write(&set, old.replace("folder-drops = yes", "") + "\nfolder-drops = no\n").map_err(|e| e.to_string())?;
    let _app = Instance::again();
    order(&format!("group {}", ids(&[a.win, b.win, c.win])));
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "no group");
    d.release(tab(1)?, &[], "")?;
    untouched("switched off")?;
    // The helpers stop with what they carried.
    Ok(())
}
