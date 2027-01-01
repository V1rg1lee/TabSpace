//! Scenarios of the stacks of tabs.

use super::commanding::{asks, cli};
use super::dragging::Hold;
use super::experience::click_with;
use super::splitting::laid;
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_ESCAPE, VK_RETURN};

/// What TabSpace says of a stack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StackView {
    pub id: u32,
    pub folded: bool,
    pub color: String,
    /// Width that its head asks for.
    pub width: i32,
    pub name: String,
    pub tabs: Vec<Win>,
}

/// Part of a bar in a dump: a number for a tab, `h` and a number for the head of a stack.
pub fn piece(text: &str) -> Option<Piece> {
    match text.strip_prefix('h') {
        Some(k) => k.parse().ok().map(Piece::Head),
        None => text.parse().ok().map(Piece::Tab),
    }
}

fn run(name: &str) -> Check {
    asks(&["command", "run", name])
}

fn order_of(g: &GroupView) -> Vec<Win> {
    g.tabs.iter().map(|t| t.0).collect()
}

/// Group of `w`, once it has this order and these stacks, each with its tabs.
fn stacked(w: Win, order: &[Win], stacks: &[&[Win]], what: &str) -> Result<GroupView, String> {
    let of = || groups().into_iter().find(|g| order_of(g).contains(&w));
    let good = |g: &GroupView| order_of(g) == order && g.stacks.iter().map(|s| &s.tabs[..]).eq(stacks.iter().copied());
    ensure!(until(|| of().is_some_and(|g| good(&g))), "{what}: {:?} instead of {order:?} {stacks:?}", of());
    of().ok_or_else(|| "group lost".into())
}

/// Clicks a tab, as the user does before a command: a group selected by a command does not always get the keyboard.
fn take(w: Win) -> Result<GroupView, String> {
    let of = || groups().into_iter().find(|g| order_of(g).contains(&w)).ok_or_else(|| "group lost".to_owned());
    let g = of()?;
    let i = order_of(&g).iter().position(|x| *x == w).unwrap_or(0);
    let (x, y) = g.tab_point(i)?;
    click(x, y);
    ensure!(until(|| win::foreground() == w), "tab {i} not activated ({})", front());
    pause(150);
    of()
}

/// Middle of the head of stack `k`.
fn head(g: &GroupView, k: usize) -> Result<(i32, i32), String> {
    let l = g.layout();
    let r = l.heads.iter().find(|h| h.0 == k).ok_or_else(|| format!("no head {k} in the bar: {l:?}"))?.1;
    Ok(((r.l + r.r) / 2, (r.t + r.b) / 2))
}

/// Made of chosen tabs, named on its head, folded by a click, filled and emptied by hand, moved as a whole to a new group
/// and back. No window moves for that, except those that change groups.
pub fn stacks() -> Check {
    let Set { a, b, c, app } = trio_in((150, 220, 1150, 520))?;
    let d = TestWindow::new("Delta", (250, 250, 600, 400), &[]);
    let e = TestWindow::new("Epsilon", (270, 270, 600, 400), &[]);
    let w = [a.win, b.win, c.win, d.win, e.win];
    order(&format!("add {} {} {}", w[0].0, w[3].0, w[4].0));
    ensure!(until(|| one().is_ok_and(|g| g.tabs.len() == 5)), "five tabs expected: {:?}", one());
    take(w[1])?;
    let g = steady()?;
    let frame = g.frame;
    // Beta and Delta, which are not side by side.
    click_with(&[VK_CONTROL], g.tab_point(3)?);
    ensure!(one()?.chosen.len() == 2, "two chosen tabs: {:?}", one());
    run("stacks.create")?;
    let g = stacked(w[1], &[w[0], w[1], w[3], w[2], w[4]], &[&[w[1], w[3]]], "made")?;
    ensure!(g.frame == frame && g.active == Some(w[1]) && g.stacks[0].color == "red", "something else changed: {g:?}");
    ensure!(cli(&["command", "run", "stacks.move-to-group", "1"]).0 != 0, "there is no other group");
    additions::photo("stack")?;

    // One click folds it: the active tab is still there, the other one is not.
    let (x, y) = head(&g, 0)?;
    click(x, y);
    ensure!(until(|| one().is_ok_and(|g| g.stacks[0].folded)), "a click does not fold it: {:?}", one());
    let g = steady()?;
    ensure!(win::foreground() == w[1] && g.layout().tab(2).is_none(), "folded: {g:?}");
    additions::photo("stack-folded")?;
    // The next tab is inside: it shows, and the stack stays folded.
    run("tabs.next")?;
    ensure!(until(|| one().is_ok_and(|g| g.active == Some(w[3]))), "the next tab is hidden in the stack: {:?}", one());
    steady()?;
    let (x, y) = head(&one()?, 0)?;
    click(x, y);
    ensure!(until(|| one().is_ok_and(|g| !g.stacks[0].folded)), "a click does not unfold it: {:?}", one());

    // Alpha goes in by hand, after Beta; then Escape changes nothing; then it goes out at the end.
    let g = steady()?;
    let mut h = Hold::on(g.tab_point(0)?);
    let r = g.layout().tab(1).ok_or("Beta is not in the bar")?;
    h.to((r.r - 14, r.t + 12), 20);
    h.rest();
    let g = stacked(w[0], &[w[1], w[0], w[3], w[2], w[4]], &[&[w[1], w[0], w[3]]], "dropped in")?;
    let mut h = Hold::on(g.tab_point(1)?);
    let r = g.layout().tab(4).ok_or("Epsilon is not in the bar")?;
    h.to((r.r - 10, r.t + 12), 20);
    keys(&[VK_ESCAPE]);
    h.rest();
    let g = stacked(w[0], &[w[1], w[0], w[3], w[2], w[4]], &[&[w[1], w[0], w[3]]], "after Escape")?;
    let mut h = Hold::on(g.tab_point(1)?);
    h.to((r.r - 10, r.t + 12), 20);
    h.rest();
    let g = stacked(w[0], &[w[1], w[3], w[2], w[4], w[0]], &[&[w[1], w[3]]], "dropped out")?;

    // By its head, past Gamma; then in the air: a new group, which is still a stack.
    let mut h = Hold::on(head(&g, 0)?);
    let r = g.layout().tab(3).ok_or("Epsilon is not in the bar")?;
    h.to((r.l + 20, r.t + 12), 20);
    h.rest();
    let g = stacked(w[0], &[w[2], w[1], w[3], w[4], w[0]], &[&[w[1], w[3]]], "moved by its head")?;
    let mut h = Hold::on(head(&g, 0)?);
    h.to((frame.l + 500, frame.t + 400), 24);
    h.rest();
    ensure!(until(|| groups().len() == 2), "no new group: {:?}", groups());
    stacked(w[0], &[w[2], w[4], w[0]], &[], "left behind")?;
    let new = stacked(w[1], &[w[1], w[3]], &[&[w[1], w[3]]], "in its group")?;
    ensure!(new.stacks[0].color == "red", "its color was lost: {new:?}");
    // And back, all at once.
    order(&format!("move-all {} {} {}", w[1].0, w[3].0, w[0].0));
    ensure!(until(|| groups().len() == 1), "one group expected: {:?}", groups());
    stacked(w[0], &[w[2], w[4], w[0], w[1], w[3]], &[&[w[1], w[3]]], "back")?;
    steady()?;
    // By commands, from its active tab.
    take(w[1])?;
    run("stacks.move-left")?;
    stacked(w[0], &[w[2], w[4], w[1], w[3], w[0]], &[&[w[1], w[3]]], "one step left")?;
    run("stacks.remove-tab")?;
    stacked(w[0], &[w[2], w[4], w[1], w[3], w[0]], &[&[w[3]]], "taken out")?;
    take(w[3])?;
    run("stacks.dissolve")?;
    stacked(w[0], &[w[2], w[4], w[1], w[3], w[0]], &[], "undone")?;
    ensure!(steady()?.frame == frame, "the group moved: {:?}", one());
    drop(app);
    for t in [&a, &b, &c, &d, &e] {
        ensure!(until(|| t.win.rect() == Some(t.start)), "not returned: {:?} {:?}", t.win.rect(), t.start);
    }
    Ok(())
}

/// Stacks after an exit, a crash at rest and with the stack in hand, a window that comes back late, and in a workspace.
pub fn back() -> Check {
    use super::workspaces::{aligned, open, results, saved};
    let e = open("editor", "One", (150, 220, 900, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let b = open("browser", "Three", (300, 260, 700, 460));
    let mut app = Instance::start();
    order(&format!("group {} {} {}", e.win.0, t.win.0, b.win.0));
    order(&format!("rename {} Development", e.win.0));
    aligned(e.win)?;
    aligned(e.win)?;
    let g = take(t.win)?;
    click_with(&[VK_CONTROL], g.tab_point(2)?);
    run("stacks.create")?;
    asks(&["command", "run", "stacks.color", "teal"])?;
    run("stacks.toggle-folded")?;
    let all = [e.win, t.win, b.win];
    let same = |what: &str| {
        let g = stacked(e.win, &all, &[&all[1..]], what)?;
        ensure!(g.stacks[0].folded && g.stacks[0].color == "teal", "{what}: {g:?}");
        aligned(e.win)
    };
    same("made")?;
    let file = saved("workspace save Dev")?;
    ensure!(file.lines().any(|l| l.starts_with("stack = ")), "no stack in the workspace: {file}");
    drop(app);
    app = Instance::again();
    same("after an exit")?;
    for held in [false, true] {
        let g = one()?;
        let hold = held.then(|| head(&g, 0)).transpose()?.map(|at| {
            let mut h = Hold::on(at);
            h.to((g.frame.l + 300, g.frame.t + 300), 14);
            h
        });
        app.0.kill().map_err(|e| e.to_string())?;
        let _ = app.0.wait();
        drop(hold);
        let home = || [&e, &t, &b].iter().all(|w| w.win.rect() == Some(w.start) && w.win.visible());
        ensure!(until(home), "not returned after the crash, in hand: {held}");
        ensure!(until(|| !journal_path().exists()), "the journal stayed");
        app = Instance::again();
        same(if held { "after a crash, in hand" } else { "after a crash" })?;
    }
    // The workspace gives it back where it was undone, and undoing that takes it away again.
    take(t.win)?;
    run("stacks.dissolve")?;
    stacked(e.win, &all, &[], "undone")?;
    order("workspace restore Dev");
    pause(150);
    let lines = results(15)?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    same("restored")?;
    order("workspace undo");
    pause(150);
    results(15)?;
    stacked(e.win, &all, &[], "restoration undone")?;
    drop(app);
    Ok(())
}

/// A stack goes into a group with panes inside panes: the panes stay, the stack too, and the other way round.
pub fn with_panes() -> Check {
    let Set { a, b, c, app } = trio_in((150, 180, 1150, 420))?;
    let d = TestWindow::new("Delta", (250, 640, 600, 300), &[]);
    let e = TestWindow::new("Epsilon", (270, 660, 600, 300), &[]);
    let f = TestWindow::new("Zeta", (290, 680, 600, 300), &[]);
    let (a, b, c) = (a.win, b.win, c.win);
    order(&format!("pane split {} right", b.0));
    laid()?;
    order(&format!("select {}", b.0));
    laid()?;
    order(&format!("pane split {} bottom", c.0));
    let g = laid()?;
    let panes = g.split.clone().ok_or("no split view")?.split;
    ensure!(!panes.is_flat(), "not nested: {g:?}");
    order(&format!("group {} {} {}", d.win.0, e.win.0, f.win.0));
    ensure!(until(|| groups().len() == 2), "two groups expected: {:?}", groups());
    let other = || groups().into_iter().find(|g| order_of(g).contains(&d.win)).ok_or_else(|| "group lost".to_owned());
    ensure!(until(|| other().is_ok_and(|g| g.aligned())), "not aligned: {:?}", other());
    take(d.win)?;
    click_with(&[VK_CONTROL], other()?.tab_point(1)?);
    run("stacks.create")?;
    let s = stacked(d.win, &[d.win, e.win, f.win], &[&[d.win, e.win]], "made")?;
    // By its head, between the tabs of the group with panes.
    let to = groups().into_iter().find(|g| order_of(g).contains(&a)).ok_or("group lost")?;
    let r = to.layout().tab(1).ok_or("no second tab")?;
    let mut h = Hold::on(head(&s, 0)?);
    h.to((r.r - 12, r.t + 12), 30);
    h.rest();
    let g = stacked(a, &[a, b, d.win, e.win, c], &[&[d.win, e.win]], "in the group with panes")?;
    ensure!(g.split.as_ref().is_some_and(|v| v.split == panes || v.split.len() == 3), "the panes were lost: {g:?}");
    additions::photo("stack-panes")?;
    drop(app);
    // Zeta, left alone, is out of its group already: it stays where the user sees it.
    for t in [&d, &e] {
        ensure!(until(|| t.win.rect() == Some(t.start)), "not returned: {:?} {:?}", t.win.rect(), t.start);
    }
    Ok(())
}

/// Everything at once: a group with panes inside panes and a stack goes to another Space and back, is found by the name of
/// the stack, comes back from a workspace, and gives every window back when TabSpace dies with the stack in hand.
pub fn together() -> Check {
    use super::mission::{opened, shows};
    use super::spaces::{Desktops, KEYS, arrived, started_with};
    use super::splitting::view;
    use super::workspaces::{open, results, saved};
    let desks = Desktops::enter()?;
    let there = desks.add("9")?;
    let e = open("editor", "One", (150, 220, 1150, 520));
    let t = open("terminal", "Two", (420, 300, 620, 420));
    let b = open("browser", "Three", (300, 260, 700, 460));
    let m = open("mail", "Four", (360, 280, 640, 420));
    let n = open("notes", "Five", (380, 320, 600, 400));
    let all = [&e, &t, &b, &m, &n];
    let w = all.map(|x| x.win);
    // Without the workspaces of the scenarios before, and with the shortcut of Mission Control.
    drop(Instance::start());
    let mut app = started_with(KEYS, &all)?;
    order(&format!("rename {} Development", w[0].0));
    order(&format!("select {}", w[0].0));
    order(&format!("pane split {} right", w[1].0));
    laid()?;
    order(&format!("select {}", w[1].0));
    laid()?;
    order(&format!("pane split {} bottom", w[2].0));
    laid()?;
    // The pane at the bottom and a hidden tab, in one stack.
    take(w[2])?;
    click_with(&[VK_CONTROL], one()?.tab_point(3)?);
    run("stacks.create")?;
    run("stacks.rename")?;
    ensure!(until(|| win::foreground().class() == "TabSpaceRename"), "no field for the name: {}", front());
    // The field stays within the head that it names.
    let (g, field) = (one()?, win::foreground().rect().unwrap_or_default());
    let pill = g.layout().heads.first().ok_or("no head")?.1;
    ensure!(
        field.l > pill.l && field.r < pill.r && field.t >= pill.t && field.b < g.frame.t - 2,
        "the field {field:?} goes out of the head {pill:?}"
    );
    additions::photo("stack-naming")?;
    super::commanding::write("letters");
    keys(&[VK_RETURN]);
    ensure!(until(|| win::foreground() == w[2]), "the keyboard did not go back: {}", front());
    let want = laid()?;
    let panes = view(&want)?.split.clone();
    ensure!(!panes.is_flat() && panes.len() == 3, "not nested: {want:?}");
    let same = |what: &str| {
        let g = stacked(w[0], &w, &[&w[2..4]], what)?;
        ensure!(g.stacks[0].name.eq_ignore_ascii_case("letters"), "{what}: {:?}", g.stacks);
        let g = laid()?;
        ensure!(view(&g)?.split == panes && g.frame == want.frame, "{what}: {g:?} instead of {want:?}");
        Ok::<_, String>(g)
    };
    same("made")?;

    order(&format!("space {} id {there:x}", w[0].0));
    arrived(&desks, w[0], there)?;
    desks.go(there)?;
    ensure!(until(|| one().is_ok_and(|g| g.shown)), "no bar on the other Space");
    same("on the other Space")?;
    order(&format!("space {} id {:x}", w[0].0, desks.home()));
    arrived(&desks, w[0], desks.home())?;
    desks.go(desks.home())?;
    ensure!(until(|| one().is_ok_and(|g| g.shown)), "no bar back home");
    same("back home")?;

    opened()?;
    super::commanding::write("letters");
    let o = shows("the stack is not found by its name", |o| o.hits == 2)?;
    let found: Vec<isize> = o.found.iter().map(|f| f.0).collect();
    ensure!(found == [w[2].0, w[3].0], "other windows were found: {found:?}");
    keys(&[VK_ESCAPE]);
    keys(&[VK_ESCAPE]);
    pause(300);
    same("after Mission Control")?;

    let file = saved("workspace save Dev")?;
    ensure!(file.contains("layout = tree ") && file.contains("stack = "), "something is missing: {file}");
    take(w[2])?;
    run("stacks.dissolve")?;
    order(&format!("pane remove {}", w[1].0));
    stacked(w[0], &w, &[], "undone")?;
    order("workspace restore Dev");
    pause(150);
    let lines = results(15)?;
    ensure!(lines.iter().all(|l| l.starts_with("ok")), "{lines:?}");
    let g = same("restored")?;

    let mut h = Hold::on(head(&g, 0)?);
    h.to((g.frame.l + 300, g.frame.t + 300), 14);
    app.0.kill().map_err(|e| e.to_string())?;
    let _ = app.0.wait();
    drop(h);
    let home = || all.iter().all(|x| x.win.rect() == Some(x.start) && x.win.visible() && !x.win.cloaked());
    ensure!(until(home), "not returned after the crash: {:?}", all.map(|x| (x.win.rect(), x.start)));
    ensure!(until(|| !journal_path().exists()), "the journal stayed");
    app = Instance::again();
    same("after a crash with the stack in hand")?;
    drop(app);
    drop((e, t, b, m, n));
    desks.restore()
}
