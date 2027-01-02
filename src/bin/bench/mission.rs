//! Scenarios of Mission Control, on desktops and with windows of the test only.

use super::compare::{pixel, stats, usage};
use super::demo::{app, shot};
use super::dragging::until_ms;
use super::spaces::{Desktops, F10, KEYS, PREFIX, arrived, chord, field_text, group_with, started_with};
use super::*;
use tabspace::spaces::Layout;
use windows_sys::Win32::System::Threading::{
    GR_GDIOBJECTS, GR_USEROBJECTS, GetGuiResources, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F2, VK_RETURN, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;

/// What Mission Control says of itself.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    pub win: isize,
    pub selected: u128,
    /// Window under the keyboard, 0 if none.
    pub focus: isize,
    pub on: String,
    pub hits: usize,
    /// Number of windows chosen together.
    pub chosen: usize,
    pub images: usize,
    pub opened: f64,
    pub room: Rect,
    pub spaces: Vec<(u128, Rect, usize)>,
    pub new: Rect,
    pub save: Rect,
    pub workspaces: Rect,
    /// Group (0 for a window alone) and place.
    pub cards: Vec<(u32, Rect)>,
    pub tabs: Vec<(isize, Rect)>,
    pub found: Vec<(isize, Rect)>,
    /// What it says at the bottom.
    pub note: String,
}

pub fn middle(r: Rect) -> (i32, i32) {
    ((r.l + r.r) / 2, (r.t + r.b) / 2)
}

fn rect(text: &str) -> Rect {
    let n: Vec<i32> = text.split(',').filter_map(|v| v.parse().ok()).collect();
    if let [l, t, r, b] = n[..] { Rect::new(l, t, r, b) } else { Rect::default() }
}

/// Mission Control as it is now, `None` if it is closed.
pub fn seen() -> Option<Seen> {
    let mut s = Seen::default();
    for line in dump().lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match words[..] {
            ["overview", ..] => {
                let get = |k: &str| words.iter().find_map(|w| w.strip_prefix(k)?.strip_prefix('=')).unwrap_or("");
                s.win = get("win").parse().ok()?;
                s.selected = u128::from_str_radix(get("selected"), 16).ok()?;
                s.focus = get("focus").parse().ok()?;
                s.on = get("on").into();
                s.hits = get("hits").parse().ok()?;
                s.chosen = get("chosen").parse().ok()?;
                s.images = get("images").parse().ok()?;
                s.opened = get("opened").parse().ok()?;
                s.room = rect(get("room"));
            }
            ["ov-space", id, r, n] => {
                let n = n.trim_start_matches("cards=").parse().ok()?;
                s.spaces.push((u128::from_str_radix(id, 16).ok()?, rect(r), n));
            }
            ["ov-new", r] => s.new = rect(r),
            ["ov-note", ..] => s.note = words[1..].join(" "),
            ["ov-save", r] => s.save = rect(r),
            ["ov-workspaces", r] => s.workspaces = rect(r),
            ["ov-card", g, r] => s.cards.push((g.parse().ok()?, rect(r))),
            ["ov-tab", w, r] => s.tabs.push((w.parse().ok()?, rect(r))),
            ["ov-hit", w, r] => s.found.push((w.parse().ok()?, rect(r))),
            _ => {}
        }
    }
    (s.win != 0).then_some(s)
}

/// Opens it with the shortcut, and waits for the keyboard.
pub fn opened() -> Result<Seen, String> {
    chord(F10);
    ensure!(until(|| seen().is_some_and(|s| win::foreground().0 == s.win)), "not open: {:?}", win::foreground());
    pause(150);
    seen().ok_or_else(|| "closed at once".into())
}

/// Pictures for the documentation, in both themes.
pub fn pictures() -> Check {
    let desks = Desktops::enter()?;
    let (work, web) = (desks.add("Development")?, desks.add("Research")?);
    // Known by their identity, not by their name: they can have the names of a real use.
    ensure!(desks.sp.rename(work, "Development") && desks.sp.rename(web, "Research"), "desktops not named");
    for theme in ["dark", "light"] {
        let _back = TestWindow::new("Background", (-20, -60, 1960, 1200), &["plain"]);
        let wins = [
            app("Quarterly report", (150, 220, 800, 520), "icon=14"),
            app("Pictures", (170, 240, 800, 520), "icon=108"),
            app("Settings", (210, 280, 800, 520), "icon=109"),
            app("Notes", (1080, 330, 720, 460), "icon=97"),
            app("Archive", (1100, 350, 720, 460), "icon=165"),
            app("Music", (300, 350, 720, 460), "icon=103"),
            app("Drawings", (320, 350, 720, 460), "icon=70"),
            app("Calculator", (1300, 160, 420, 560), "icon=15"),
            app("Mail", (900, 420, 900, 560), "icon=20"),
        ];
        let _p = started_with(&format!("{KEYS}theme = {theme}\n"), &[&wins[0], &wins[1], &wins[2]])?;
        order(&format!("rename {} Planning", wins[0].win.0));
        for (pair, name, to) in [(&wins[3..5], "Editor", Some(work)), (&wins[5..7], "Reading", None)] {
            order(&format!("group {} {}", pair[0].win.0, pair[1].win.0));
            pause(300);
            order(&format!("rename {} {name}", pair[0].win.0));
            if let Some(to) = to {
                order(&format!("space {} id {to:x}", pair[0].win.0));
                arrived(&desks, pair[0].win, to)?;
            }
        }
        ensure!(desks.sp.move_window(wins[8].win, web), "window not moved");
        let g = group_with(wins[0].win).ok_or("group lost")?;
        let (x, y) = g.tab_point(1)?;
        click(x, y);
        pause(400);
        let s = opened()?;
        println!("    {theme}: open in {:.0} ms, {} cards, {} images", s.opened, s.cards.len(), s.images);
        let whole = Win(s.win).rect().ok_or("closed")?;
        pause(500);
        shot(&format!("mission-control-{theme}"), whole)?;
        // The group in hand over another Space, then put back.
        let grip = s.cards.first().ok_or("no card")?.1;
        let to = middle(s.space(web)?);
        carry((grip.l + 60, grip.t + 20), (to.0 + 10, to.1 + 20), 250);
        shot(&format!("mission-control-drag-{theme}"), whole)?;
        keys(&[VK_ESCAPE]);
        drop_here();
        pause(200);
        click_on(s.space(work)?);
        pause(300);
        shot(&format!("mission-control-other-space-{theme}"), whole)?;
        write("ed");
        pause(300);
        shot(&format!("mission-control-search-{theme}"), whole)?;
        keys(&[VK_ESCAPE]);
        pause(150);
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open");
        pause(200);
        // The same on another screen, if there is one.
        if let Some(m) = every_screen().into_iter().find(|m| m.full != whole) {
            move_to((m.work.l + m.work.r) / 2, m.work.b - 60);
            let o = opened()?;
            pause(500);
            shot(&format!("mission-control-wide-{theme}"), Win(o.win).rect().ok_or("closed")?)?;
            keys(&[VK_ESCAPE]);
            ensure!(until(|| seen().is_none()), "still open");
        }
    }
    desks.restore()
}

/// Three desktops of the test: groups on the first and the second, a window alone on each.
struct Scene {
    desks: Desktops,
    there: u128,
    /// Alpha, Beta and Gamma, grouped here.
    a: TestWindow,
    b: TestWindow,
    c: TestWindow,
    /// Delta and Epsilon, grouped there.
    d: TestWindow,
    e: TestWindow,
    /// Alone here, then there.
    solo: TestWindow,
    far: TestWindow,
    _app: Instance,
}

fn scene(n: &str) -> Result<Scene, String> {
    let desks = Desktops::enter()?;
    let there = desks.add(n)?;
    let open = |name, x, y| TestWindow::new(name, (x, y, 640, 420), &[]);
    let [a, b, c] = [("Alpha", 150), ("Beta", 420), ("Gamma", 90)].map(|(n, x)| open(n, x, 240));
    let _app = started_with(KEYS, &[&a, &b, &c])?;
    order(&format!("rename {} Work", a.win.0));
    let [d, e] = [("Delta", 300), ("Epsilon", 340)].map(|(n, x)| open(n, x, 300));
    order(&format!("group {} {}", d.win.0, e.win.0));
    pause(300);
    order(&format!("space {} id {there:x}", d.win.0));
    arrived(&desks, d.win, there)?;
    let (solo, far) = (open("Solo", 900, 200), open("Faraway", 1000, 260));
    ensure!(desks.sp.move_window(far.win, there), "window not moved");
    let (x, y) = group_with(a.win).ok_or("group lost")?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");
    Ok(Scene { desks, there, a, b, c, d, e, solo, far, _app })
}

impl Scene {
    fn home(&self) -> u128 {
        self.desks.home()
    }
    /// This desktop is on screen, this window has the keyboard, and Mission Control is gone.
    fn on(&self, id: u128, w: Win) -> Check {
        let here = || Layout::read().is_some_and(|l| l.current() == id);
        ensure!(
            until(|| here() && win::foreground() == w && seen().is_none()),
            "right desktop: {}, in front: {:?} instead of {w:?}, closed: {}",
            here(),
            win::foreground(),
            seen().is_none()
        );
        Ok(())
    }
    fn end(self) -> Check {
        let desks = self.desks;
        drop((self._app, self.a, self.b, self.c, self.d, self.e, self.solo, self.far));
        desks.restore()
    }
}

impl Seen {
    fn space(&self, id: u128) -> Result<Rect, String> {
        self.spaces.iter().find(|s| s.0 == id).map(|s| s.1).ok_or_else(|| "Space not shown".into())
    }
    fn tab(&self, w: Win) -> Result<Rect, String> {
        self.tabs.iter().find(|t| t.0 == w.0).map(|t| t.1).ok_or_else(|| "tab not shown".into())
    }
    /// Card of this group, or of the only window alone.
    fn card(&self, gid: u32) -> Result<Rect, String> {
        self.cards.iter().find(|c| c.0 == gid).map(|c| c.1).ok_or_else(|| format!("no card {gid}: {:?}", self.cards))
    }
}

fn now() -> Result<Seen, String> {
    seen().ok_or_else(|| "Mission Control closed".into())
}

/// Waits until what is shown meets `ok`.
pub fn shows(what: &str, ok: impl Fn(&Seen) -> bool) -> Result<Seen, String> {
    ensure!(until(|| seen().is_some_and(|s| ok(&s))), "{what}: {:?}", seen());
    now()
}

pub fn click_on(r: Rect) {
    let (x, y) = middle(r);
    click(x, y);
}

fn write(text: &str) {
    for c in text.bytes() {
        keys(&[u16::from(c.to_ascii_uppercase())]);
        pause(15);
    }
}

/// Takes something from one place to another in small steps. `rest`: time spent there before the release.
pub fn carry(from: (i32, i32), to: (i32, i32), rest: u64) {
    move_to(from.0, from.1);
    pause(40);
    press(from.0, from.1);
    for i in 1..=12 {
        pause(12);
        move_to(from.0 + (to.0 - from.0) * i / 12, from.1 + (to.1 - from.1) * i / 12);
    }
    pause(rest);
}

/// A place of the room without any card: large cards may fill it up to its corners, and leave only the space between them.
fn vacant(o: &Seen) -> Result<(i32, i32), String> {
    const AWAY: i32 = 6;
    let free = |x: i32, y: i32| {
        let near = |r: &Rect| Rect::new(r.l - AWAY, r.t - AWAY, r.r + AWAY, r.b + AWAY).contains(x, y);
        !o.cards.iter().any(|c| near(&c.1))
    };
    let across = (o.room.l + 8..o.room.r - 7).rev().step_by(2);
    let mut places = across.flat_map(|x| (o.room.t + 8..o.room.b - 7).rev().step_by(8).map(move |y| (x, y)));
    places.find(|p| free(p.0, p.1)).ok_or_else(|| format!("no empty place among the cards: {o:?}"))
}

pub fn drop_here() {
    button(MOUSEEVENTF_LEFTUP);
}

/// Everything by the keyboard and the mouse: looking around changes nothing, and each choice goes to the right window.
pub fn navigate() -> Check {
    let s = scene("21")?;
    let before = groups();
    // Looking at another Space, then closing: nothing changed.
    opened()?;
    let o = now()?;
    ensure!(o.selected == s.home() && o.focus == s.a.win.0, "should open on the window in use: {o:?}");
    ensure!(o.cards.len() == 2 && o.images == 2, "one group and one window here: {o:?}");
    click_on(o.space(s.there)?);
    let o = shows("the other Space is not selected", |o| o.selected == s.there)?;
    ensure!(o.cards.len() == 2 && o.tabs.len() == 2, "contents of the other Space: {o:?}");
    ensure!(Layout::read().is_some_and(|l| l.current() == s.home()), "looking at a Space went there");
    keys(&[VK_ESCAPE]);
    s.on(s.home(), s.a.win)?;
    ensure!(format!("{before:?}") == format!("{:?}", groups()), "closing changed the groups");
    opened()?;
    chord(F10);
    s.on(s.home(), s.a.win)?;

    // A tab here, that was not the one in use, by the mouse. Then another by the arrows.
    click_on(opened()?.tab(s.c.win)?);
    s.on(s.home(), s.c.win)?;
    opened()?;
    keys(&[VK_LEFT]);
    keys(&[VK_RETURN]);
    s.on(s.home(), s.b.win)?;
    steady()?;

    // A tab there: Windows changes desktop, the right tab is in front.
    let other = if group_with(s.d.win).and_then(|g| g.active) == Some(s.d.win) { s.e.win } else { s.d.win };
    click_on(opened()?.space(s.there)?);
    let o = shows("the other Space is not selected", |o| o.selected == s.there)?;
    click_on(o.tab(other)?);
    s.on(s.there, other)?;
    ensure!(until(|| group_with(other).is_some_and(|g| g.shown && g.aligned())), "group: {:?}", group_with(other));

    // Back to the first Space, by the keyboard alone: up to the Spaces, sideways, Enter.
    opened()?;
    keys(&[VK_UP]);
    let o = shows("the arrows do not reach the Spaces", |o| o.on == "space")?;
    let at = |id| o.spaces.iter().position(|x| x.0 == id).unwrap_or(0);
    let (from, to) = (at(s.there), at(s.home()));
    for _ in 0..from.abs_diff(to) {
        keys(&[if from > to { VK_LEFT } else { VK_RIGHT }]);
    }
    shows("the arrows do not choose the Space", |o| o.selected == s.home())?;
    keys(&[VK_RETURN]);
    s.on(s.home(), s.b.win)?;

    // A window outside any group, minimized: it comes back.
    s.solo.win.show_async(SW_MINIMIZE);
    ensure!(until(|| s.solo.win.minimized()), "not minimized");
    let o = opened()?;
    click_on(o.card(0)?);
    ensure!(until(|| !s.solo.win.minimized()), "still minimized");
    s.on(s.home(), s.solo.win)?;
    s.end()
}

/// Typing finds a window of any Space, and goes there.
pub fn searches() -> Check {
    let s = scene("22")?;
    opened()?;
    write("epsi");
    let o = shows("Epsilon is not found alone", |o| o.on == "hit" && o.hits == 1)?;
    ensure!(o.focus == s.e.win.0, "another window: {o:?}");
    keys(&[VK_RETURN]);
    s.on(s.there, s.e.win)?;

    // By the name of its group: the whole group, in its order. Escape clears, then closes.
    opened()?;
    write("work");
    let o = shows("the group is not found", |o| o.hits == 3)?;
    let found: Vec<isize> = o.found.iter().map(|f| f.0).collect();
    ensure!(found == [s.a.win.0, s.b.win.0, s.c.win.0], "order: {found:?}");
    keys(&[VK_DOWN]);
    shows("the arrows do not choose", |o| o.focus == s.b.win.0)?;
    keys(&[VK_ESCAPE]);
    shows("Escape does not clear", |o| o.hits == 0 && o.on != "hit")?;
    write("zzqx");
    shows("something is found for nonsense", |o| o.on == "hit" && o.hits == 0)?;
    keys(&[VK_RETURN]);
    pause(150);
    ensure!(seen().is_some(), "Enter without result closed the window");
    keys(&[VK_ESCAPE]);
    keys(&[VK_ESCAPE]);
    s.on(s.there, s.e.win)?;

    // A window of the group on another Space, by the mouse, then the Space itself by its name.
    opened()?;
    write("beta");
    let o = shows("Beta is not found", |o| o.hits == 1 && !o.found.is_empty())?;
    click_on(o.found[0].1);
    s.on(s.home(), s.b.win)?;
    opened()?;
    // Letters only: the digits need Shift on some keyboards.
    write("tabspace");
    let o = shows("the Space is not found", |o| o.hits > 0)?;
    let at = o.found.iter().position(|f| f.0 == 0).ok_or("no result for the Space itself")?;
    click_on(o.found[at].1);
    s.on(s.there, s.e.win)?;
    s.end()
}

/// Groups dropped on Spaces: moved whole, or left alone.
pub fn drag_groups() -> Check {
    let s = scene("23")?;
    let before = steady_group(s.a.win)?;
    let gid = before.id;
    let grip = |o: &Seen| o.card(gid).map(|r| (r.l + 60, r.t + 20));

    // Escape, a drop on nothing, then on its own Space: nothing happens.
    let o = opened()?;
    carry(grip(&o)?, middle(o.space(s.there)?), 60);
    keys(&[VK_ESCAPE]);
    drop_here();
    pause(200);
    let after = seen().ok_or("Escape during a drag closed everything")?;
    ensure!(after.selected == s.home(), "the release after Escape counted as a click");
    for to in [(o.room.l + 5, o.room.t - 90), middle(o.space(s.home())?)] {
        carry(grip(&o)?, to, 60);
        drop_here();
        pause(200);
    }
    let g = group_with(s.a.win).ok_or("group lost")?;
    ensure!(g.space == s.home() && !g.moving, "a cancelled drag moved the group: {g:?}");

    // There, then back: whole, in order, with the same tab in use. Mission Control stays open and up to date.
    let t = Instant::now();
    carry(grip(&o)?, middle(o.space(s.there)?), 60);
    drop_here();
    arrived_quietly(&s, s.a.win, s.there)?;
    println!("    group moved {} ms after the start of the drag", t.elapsed().as_millis());
    let o = shows("cards not updated", |o| o.cards.len() == 1)?;
    ensure!(o.spaces.iter().any(|x| x.0 == s.there && x.2 == 3), "count of the other Space: {o:?}");
    click_on(o.space(s.there)?);
    let o = shows("the group is not there", |o| o.cards.iter().any(|c| c.0 == gid))?;
    carry(grip(&o)?, middle(o.space(s.home())?), 60);
    drop_here();
    arrived_quietly(&s, s.a.win, s.home())?;
    let g = group_with(s.a.win).ok_or("group lost")?;
    let tabs = |g: &GroupView| g.tabs.iter().map(|t| t.0).collect::<Vec<_>>();
    ensure!((tabs(&g), g.active, &g.name) == (tabs(&before), before.active, &before.name), "changed: {g:?}");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| seen().is_none()), "still open");
    ensure!(until(|| !win::foreground().cloaked()), "the keyboard is on another desktop");
    s.end()
}

/// The group is on `to`, and Mission Control is still there.
fn arrived_quietly(s: &Scene, w: Win, to: u128) -> Check {
    ensure!(until(|| group_with(w).is_some_and(|g| !g.moving && g.space == to)), "not there: {:?}", group_with(w));
    let all = group_with(w).ok_or("group lost")?.tabs;
    ensure!(all.iter().all(|t| s.desks.sp.desktop_of(t.0) == to), "a window did not follow");
    ensure!(seen().is_some_and(|o| win::foreground().0 == o.win), "Mission Control lost the keyboard");
    ensure!(Layout::read().is_some_and(|l| l.current() == s.home()), "the user was taken elsewhere");
    Ok(())
}

fn steady_group(w: Win) -> Result<GroupView, String> {
    ensure!(until(|| group_with(w).is_some_and(|g| g.aligned())), "not aligned: {:?}", group_with(w));
    group_with(w).ok_or_else(|| "group lost".into())
}

/// Tabs and windows dropped on groups, on windows and on Spaces, here and across Spaces.
pub fn drag_tabs() -> Check {
    let s = scene("24")?;
    let has = |w: Win, with: Win| group_with(w).is_some_and(|g| g.tabs.iter().any(|t| t.0 == with) && !g.moving);
    let desk = |w: Win, id: u128| until(|| s.desks.sp.desktop_of(w) == id);
    let gid = steady_group(s.a.win)?.id;

    // A window outside any group joins the one here.
    let o = opened()?;
    carry(middle(o.card(0)?), middle(o.card(gid)?), 60);
    drop_here();
    ensure!(until(|| has(s.a.win, s.solo.win)), "Solo did not join: {:?}", groups());
    let o = shows("the card of Solo stays", |o| o.cards.len() == 1 && o.tabs.len() == 4)?;

    // A tab goes to a group of another Space: the Space opens under the pointer, then the group takes it.
    let from = middle(o.tab(s.b.win)?);
    carry(from, middle(o.space(s.there)?), 700);
    let o = shows("the Space does not open under the pointer", |o| o.selected == s.there)?;
    let to = middle(o.card(steady_id(s.d.win)?)?);
    move_to(to.0 - 6, to.1);
    pause(40);
    move_to(to.0, to.1);
    pause(60);
    drop_here();
    ensure!(until(|| has(s.d.win, s.b.win)), "Beta did not join there: {:?}", groups());
    ensure!(desk(s.b.win, s.there), "Beta is on another desktop than its group");
    ensure!(!has(s.a.win, s.b.win), "Beta is in two groups");
    ensure!(Layout::read().is_some_and(|l| l.current() == s.home()), "the user was taken elsewhere");

    // It comes back alone, dropped on the first Space.
    let o = shows("Beta not shown there", |o| o.tabs.iter().any(|t| t.0 == s.b.win.0))?;
    carry(middle(o.tab(s.b.win)?), middle(o.space(s.home())?), 60);
    drop_here();
    ensure!(until(|| group_with(s.b.win).is_none()), "Beta still in a group");
    ensure!(desk(s.b.win, s.home()), "Beta not back on the first Space");
    let size = |r: Rect| (r.w(), r.h());
    let own = || s.b.win.rect().is_some_and(|r| size(r) == size(s.b.start));
    ensure!(until(own), "Beta did not take its own size back: {:?}", s.b.win.rect());

    // Two windows alone make a group: Beta and Solo, taken out of its own first.
    click_on(now()?.space(s.home())?);
    let o = shows("first Space not selected", |o| o.selected == s.home() && o.cards.len() == 2)?;
    let empty = vacant(&o)?;
    carry(middle(o.tab(s.solo.win)?), empty, 60);
    drop_here();
    ensure!(until(|| group_with(s.solo.win).is_none()), "Solo still in the group");
    let o = shows("Solo has no card", |o| o.cards.iter().filter(|c| c.0 == 0).count() == 2)?;
    let alone: Vec<Rect> = o.cards.iter().filter(|c| c.0 == 0).map(|c| c.1).collect();
    carry(middle(alone[0]), middle(alone[1]), 60);
    drop_here();
    ensure!(until(|| has(s.b.win, s.solo.win)), "no group with Beta and Solo: {:?}", groups());

    // A window alone changes Space, and is not touched otherwise.
    click_on(now()?.space(s.there)?);
    let o = shows("no window alone there", |o| o.selected == s.there && o.cards.iter().any(|c| c.0 == 0))?;
    let was = s.far.win.rect();
    carry(middle(o.card(0)?), middle(o.space(s.home())?), 60);
    drop_here();
    ensure!(desk(s.far.win, s.home()), "Faraway did not change Space");
    ensure!(s.far.win.rect() == was && group_with(s.far.win).is_none(), "Faraway was changed on the way");

    // Dropped on the last tile, it gets a Space of its own.
    click_on(now()?.space(s.home())?);
    let o = shows("Faraway not shown here", |o| o.selected == s.home() && o.cards.iter().any(|c| c.0 == 0))?;
    carry(middle(o.card(0)?), middle(o.new), 60);
    drop_here();
    let elsewhere = || ![s.home(), s.there].contains(&s.desks.sp.desktop_of(s.far.win));
    ensure!(until(|| elsewhere() && s.far.win.cloaked()), "no Space of its own for Faraway");
    ensure!(s.far.win.rect() == was, "Faraway was changed on the way to its Space");

    keys(&[VK_ESCAPE]);
    ensure!(until(|| seen().is_none()), "still open");
    ensure!(until(|| groups().iter().all(|g| !g.shown || g.aligned())), "not aligned: {:?}", groups());
    s.end()
}

/// Several windows chosen in Mission Control go together: to another Space, into a group, out of it. Pins and names show
/// and are found.
pub fn choose() -> Check {
    let s = scene("31")?;
    let mine = |w: Win| group_with(w).map(|g| (g.tabs.iter().map(|t| t.0).collect::<Vec<_>>(), g.pinned, g.moving));
    order(&format!("pin {}", s.b.win.0));
    order(&format!("name-tab {} Ledger", s.c.win.0));
    let o = opened()?;
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.b.win)?));
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.c.win)?));
    ensure!(until(|| now().is_ok_and(|o| o.chosen == 2)), "not chosen: {}", now()?.chosen);
    // Escape forgets the choice, and Mission Control stays.
    keys(&[VK_ESCAPE]);
    ensure!(until(|| now().is_ok_and(|o| o.chosen == 0)), "still chosen after Escape");
    // Together to the other Space, where they make a group of their own.
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.b.win)?));
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.c.win)?));
    carry(middle(o.tab(s.c.win)?), middle(o.space(s.there)?), 60);
    drop_here();
    let desk = |w: Win, id: u128| until(|| s.desks.sp.desktop_of(w) == id);
    ensure!(desk(s.b.win, s.there) && desk(s.c.win, s.there), "not on the other Space");
    let together = || mine(s.b.win) == Some((vec![s.b.win, s.c.win], 1, false));
    ensure!(until(together), "not together, or no longer pinned: {:?}", mine(s.b.win));
    // Alpha is left alone, and lives on.
    ensure!(until(|| group_with(s.a.win).is_none()) && s.a.win.visible(), "Alpha: {:?}", mine(s.a.win));
    // There, both go into the group of Delta: the whole group, so nothing of it is left.
    click_on(now()?.space(s.there)?);
    let o = shows("other Space not selected", |o| o.selected == s.there && o.tabs.len() == 4)?;
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.b.win)?));
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.c.win)?));
    carry(middle(o.tab(s.b.win)?), middle(o.card(steady_id(s.d.win)?)?), 60);
    drop_here();
    let all = vec![s.b.win, s.d.win, s.e.win, s.c.win];
    ensure!(until(|| mine(s.d.win) == Some((all.clone(), 1, false))), "not joined: {:?}", mine(s.d.win));
    // Found by the name given to the tab, which its application does not know.
    write("ledger");
    let o = shows("not found by its name", |o| o.hits == 1)?;
    ensure!(o.focus == s.c.win.0, "another window was found");
    keys(&[VK_ESCAPE]);
    // Out of the group, both at once.
    let o = shows("search not left", |o| o.tabs.len() == 4)?;
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.b.win)?));
    experience::click_with(&[VK_CONTROL], middle(o.tab(s.c.win)?));
    carry(middle(o.tab(s.c.win)?), vacant(&o)?, 60);
    drop_here();
    let out = || group_with(s.b.win).is_none() && group_with(s.c.win).is_none();
    ensure!(until(out), "still in the group: {:?}", mine(s.b.win));
    ensure!(until(|| mine(s.d.win).is_some_and(|g| g.0 == [s.d.win, s.e.win])), "Delta: {:?}", mine(s.d.win));
    ensure!(Layout::read().is_some_and(|l| l.current() == s.home()), "the user was taken elsewhere");
    s.end()
}

/// Groups arranged inside Mission Control: tabs in another order, two groups joined, and the way to the workspaces.
pub fn arrange() -> Check {
    let s = scene("27")?;
    let order_of =
        |w: Win| -> Vec<Win> { group_with(w).map(|g| g.tabs.iter().map(|t| t.0).collect()).unwrap_or_default() };
    let (a, b, c) = (s.a.win, s.b.win, s.c.win);
    ensure!(order_of(a) == [a, b, c], "{:?}", order_of(a));
    let frame = steady_group(a)?.frame;

    // A tab takes the place of another one in its own card.
    let o = opened()?;
    carry(middle(o.tab(a)?), middle(o.tab(c)?), 60);
    if env::var_os("BENCH_SHOTS").is_some() {
        demo::shot("mission-reorder", Monitor::at_rect(s.a.start).full)?;
    }
    drop_here();
    ensure!(until(|| order_of(a) == [b, c, a]), "not reordered: {:?}", order_of(a));
    let o = shows("the card keeps the old order", |o| o.tab(b).is_ok_and(|x| o.tab(a).is_ok_and(|y| x.l < y.l)))?;
    // Dropped elsewhere in its card, it does not move.
    let card = o.card(steady_id(a)?)?;
    carry(middle(o.tab(b)?), ((card.l + card.r) / 2, card.t + 20), 60);
    drop_here();
    pause(200);
    ensure!(order_of(a) == [b, c, a], "moved by a drop on its own card: {:?}", order_of(a));
    // With the keyboard: Beta goes one place to the right, and stays selected.
    shows("still open", |o| o.on != "hit")?;
    let aside = vacant(&o)?;
    move_to(aside.0, aside.1);
    if now()?.on != "card" {
        keys(&[VK_TAB]);
    }
    let o = shows("no card selected", |o| o.on == "card")?;
    let first = Win(o.focus);
    let was = order_of(a);
    let at = was.iter().position(|w| *w == first).ok_or("the selected tab is not in the group")?;
    let (key, to) = if at + 1 < was.len() { (VK_RIGHT, at + 1) } else { (VK_LEFT, at - 1) };
    keys(&[VK_CONTROL, key]);
    ensure!(until(|| order_of(a).get(to) == Some(&first)), "Ctrl and an arrow: {:?}", order_of(a));
    ensure!(until(|| seen().is_some_and(|o| o.focus == first.0)), "the selection was lost");

    // A group takes a window alone, and does not move.
    let gid = steady_id(a)?;
    let o = now()?;
    carry(middle(o.card(gid)?), middle(o.card(0)?), 60);
    drop_here();
    ensure!(until(|| order_of(a).contains(&s.solo.win)), "the group did not take Solo: {:?}", groups());
    ensure!(steady_group(a)?.frame.close_to(frame, 1), "the group moved");

    // The group of the other Space comes here, then joins this one.
    click_on(now()?.space(s.there)?);
    let o = shows("other Space not selected", |o| o.selected == s.there)?;
    let other = steady_id(s.d.win)?;
    carry(middle(o.card(other)?), middle(o.space(s.home())?), 60);
    drop_here();
    ensure!(until(|| s.desks.sp.desktop_of(s.d.win) == s.home()), "the group did not come");
    steady_group(s.d.win)?;
    click_on(now()?.space(s.home())?);
    let o =
        shows("two cards expected", |o| o.selected == s.home() && o.cards.iter().filter(|c| c.0 != 0).count() == 2)?;
    carry(middle(o.card(steady_id(s.d.win)?)?), middle(o.card(gid)?), 60);
    if env::var_os("BENCH_SHOTS").is_some() {
        demo::shot("mission-join", Monitor::at_rect(s.a.start).full)?;
    }
    drop_here();
    ensure!(until(|| order_of(a).len() == 6 && order_of(a).contains(&s.e.win)), "not joined: {:?}", groups());
    let g = steady_group(a)?;
    ensure!(g.name == "Work" && g.frame.close_to(frame, 1), "{g:?}");
    let o = shows("closed, or two cards", |o| o.cards.len() == 1)?;
    ensure!(win::foreground().0 == o.win, "Mission Control lost the keyboard");

    // The way to the workspaces.
    keys(&[VK_CONTROL, u16::from(b'S')]);
    ensure!(until(|| dump().contains("title=Save a workspace") && seen().is_none()), "no page to save: {}", dump());
    order("workspace close");
    let o = opened()?;
    click_on(o.workspaces);
    ensure!(until(|| dump().lines().any(|l| l.starts_with("manager ")) && seen().is_none()), "no workspaces");
    order("workspace close");
    let o = opened()?;
    click_on(o.save);
    ensure!(until(|| dump().contains("title=Save a workspace") && seen().is_none()), "the button does not save");
    order("workspace close");
    s.end()
}

fn steady_id(w: Win) -> Result<u32, String> {
    group_with(w).map(|g| g.id).ok_or_else(|| "group lost".into())
}

/// The world changes while Mission Control is open: windows close, desktops come and go.
pub fn changes() -> Check {
    let Scene { desks, there, a, b, c, d, e, solo, far, _app } = scene("25")?;
    let home = desks.home();
    opened()?;
    let kept = || seen().is_some_and(|o| win::foreground().0 == o.win);
    // A tab, then a window alone, then a whole group on the other Space.
    let gone = b.win.0;
    drop(b);
    shows("the closed tab stays", |o| o.tabs.len() == 2 && o.tabs.iter().all(|t| t.0 != gone))?;
    drop(solo);
    shows("the closed window stays", |o| o.cards.len() == 1)?;
    let of = |o: &Seen, id: u128| o.spaces.iter().find(|x| x.0 == id).map(|x| x.2);
    shows("contents of the other Space", |o| of(o, there) == Some(2))?;
    drop(d);
    // The last tab of a group is an ordinary window again.
    ensure!(until(|| group_with(e.win).is_none()), "a group of one window");
    drop((e, far));
    let o = shows("closed windows of the other Space stay", |o| of(o, there) == Some(0))?;
    ensure!(kept(), "Mission Control lost the keyboard");

    // A desktop made elsewhere, looked at, then removed: back to the Space on screen.
    let extra = desks.add("26")?;
    ensure!(of(&o, extra).is_none(), "known before it exists");
    let o = shows("a new desktop is not shown", |o| of(o, extra).is_some())?;
    click_on(o.space(extra)?);
    shows("the new desktop is not selected", |o| o.selected == extra)?;
    ensure!(desks.sp.remove(extra, home), "desktop not removed");
    shows("a removed desktop stays selected", |o| o.selected == home && of(o, extra).is_none())?;

    // F2 renames the selected Space, and Mission Control has the keyboard again.
    click_on(now()?.space(there)?);
    shows("Space not selected", |o| o.selected == there)?;
    keys(&[VK_F2]);
    ensure!(until(|| field_text().starts_with(PREFIX)), "F2 edits another name: {:?}", field_text());
    keys(&[VK_END]);
    keys(&[b'B'.into()]);
    pause(60);
    keys(&[VK_RETURN]);
    let named = |id| Layout::read().and_then(|l| l.label(id)).unwrap_or_default();
    ensure!(until(|| named(there).eq_ignore_ascii_case(&format!("{PREFIX} 25b"))), "name: {}", named(there));
    ensure!(until(kept), "the name field did not give the keyboard back");

    // A Space made here is empty, not on screen, and goes away with Delete pressed twice.
    let ids = || -> Vec<u128> { Layout::read().iter().flat_map(Layout::desktops).map(|d| d.id).collect() };
    let known = ids();
    click_on(now()?.new);
    let o = shows("no new Space", |o| !known.contains(&o.selected))?;
    ensure!(Layout::read().is_some_and(|l| l.current() == home), "the new Space came on screen");
    keys(&[VK_DELETE]);
    pause(300);
    ensure!(ids().contains(&o.selected), "removed at the first press");
    keys(&[VK_DELETE]);
    ensure!(until(|| ids() == known), "the empty Space was not removed");

    // The Space on screen is never removed, nor one with something on it.
    click_on(shows("not back", |o| o.selected == home)?.space(home)?);
    if seen().is_none() {
        opened()?;
        keys(&[VK_UP]);
    }
    keys(&[VK_DELETE]);
    keys(&[VK_DELETE]);
    pause(400);
    ensure!(ids() == known, "the Space on screen was removed");
    keys(&[VK_ESCAPE]);
    ensure!(until(|| seen().is_none()), "still open");
    drop((_app, a, c));
    desks.restore()
}

fn with_fault<T>(fault: &str, run: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    for n in 1..=9 {
        let _ = fs::remove_file(state_dir().join(format!("fault-{n}")));
    }
    // SAFETY: only one thread of the bench is active at this moment; read by the next TabSpace.
    unsafe { env::set_var("TABSPACE_FAULT", fault) };
    let r = run();
    // SAFETY: idem.
    unsafe { env::remove_var("TABSPACE_FAULT") };
    r
}

/// Alpha, Beta and Gamma grouped, with the shortcuts of the test.
fn three() -> Result<Set, String> {
    trio_on(Monitor::at_point(10, 10), "")
}

/// The picture, the helper or TabSpace itself fails: every window stays within reach.
pub fn failures() -> Check {
    // Nothing can be drawn: the small navigator opens instead.
    let s = with_fault("no-overview", three)?;
    chord(F10);
    let navigator = || win::foreground().class() == "TabSpaceNavigator";
    ensure!(until(navigator), "no navigator without Mission Control: {}", win::foreground().class());
    ensure!(seen().is_none(), "Mission Control open without a picture");
    keys(&[VK_ESCAPE]);
    drop(s);

    // The helper dies at each call. Windows itself goes to the desktop of the chosen window.
    let desks = Desktops::enter()?;
    let there = desks.add("27")?;
    let s = with_fault("crash", three)?;
    let far = TestWindow::new("Faraway", (1000, 260, 640, 420), &[]);
    let near = [("Delta", 300), ("Epsilon", 340)].map(|(n, x)| TestWindow::new(n, (x, 300, 640, 420), &[]));
    order(&format!("group {} {}", near[0].win.0, near[1].win.0));
    pause(300);
    for w in [&near[0], &near[1], &far] {
        ensure!(desks.sp.move_window(w.win, there), "window not moved");
    }
    // Without the helper, TabSpace only knows that the group is no longer here.
    ensure!(until(|| group_with(near[0].win).is_some_and(|g| !g.shown)), "bar of a group that left");
    let (x, y) = group_with(s.a.win).ok_or("group lost")?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == s.a.win), "Alpha not active");
    opened()?;
    write("epsilon");
    shows("Epsilon is not found", |o| o.focus == near[1].win.0)?;
    keys(&[VK_RETURN]);
    ensure!(until(|| win::foreground() == near[1].win && seen().is_none()), "Epsilon out of reach without the helper");
    drop((s, far, near));
    desks.restore()?;

    // A single window travels: the move fails for good, then TabSpace dies in the middle of it.
    for fault in ["lone-crash:9", "lone-slow:1"] {
        let desks = Desktops::enter()?;
        let there = desks.add("28")?;
        let mut s = with_fault(fault, three)?;
        let o = opened()?;
        carry(middle(o.tab(s.b.win)?), middle(o.space(there)?), 60);
        drop_here();
        if fault.starts_with("lone-slow") {
            ensure!(until(|| s.b.win.cloaked()), "Beta did not leave");
            s.app.0.kill().map_err(|e| e.to_string())?;
            let back = |w: &TestWindow| !w.win.cloaked() && w.win.rect() == Some(w.start);
            ensure!(until_ms(5000, || [&s.a, &s.b, &s.c].iter().all(|w| back(w))), "windows not brought back");
            pause(1800);
            ensure!(!s.b.win.cloaked(), "Beta left after the recovery");
        } else {
            let whole = || group_with(s.b.win).is_some_and(|g| g.tabs.len() == 3 && !g.moving);
            pause(300);
            let t = Instant::now();
            ensure!(until_ms(12_000, whole), "after the failure: {:?}", groups());
            println!("    move given up after {} ms", t.elapsed().as_millis());
            ensure!(!s.b.win.cloaked(), "Beta on another desktop than its group");
            keys(&[VK_ESCAPE]);
            ensure!(until(|| one().is_ok_and(|g| g.aligned())), "not aligned: {:?}", groups());
        }
        drop(s);
        desks.restore()?;
    }
    Ok(())
}

/// Nobody answers about the desktops: Mission Control says so at each move, and takes the group as soon as they answer.
pub fn silent() -> Check {
    let desks = Desktops::enter()?;
    let there = desks.add("29")?;
    for (fault, says) in
        [("no-explorer", "Windows Explorer"), ("crash", "do not respond"), ("silent:1", "do not respond")]
    {
        let s = with_fault(fault, three)?;
        let gid = steady_group(s.a.win)?.id;
        opened()?;
        let drop_there = || -> Check {
            let o = now()?;
            carry(o.card(gid).map(|r| (r.l + 60, r.t + 20))?, middle(o.space(there)?), 60);
            drop_here();
            Ok(())
        };
        drop_there()?;
        shows(&format!("{fault}: nothing said"), |o| o.note.contains(says))?;
        ensure!(group_with(s.a.win).is_some_and(|g| g.space == desks.home() && !g.moving), "{fault}: {:?}", groups());
        // A key wipes it. The next move is refused aloud too, or done.
        keys(&[VK_RIGHT]);
        shows(&format!("{fault}: still said"), |o| o.note.is_empty())?;
        drop_there()?;
        if fault == "silent:1" {
            ensure!(until(|| group_with(s.a.win).is_some_and(|g| !g.moving && g.space == there)), "{:?}", groups());
            ensure!(now()?.note.is_empty(), "said though the group moved: {}", now()?.note);
        } else {
            shows(&format!("{fault}: the second move says nothing"), |o| o.note.contains(says))?;
        }
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open");
        drop(s);
    }
    desks.restore()
}

/// Handles of drawing and windows held by a process.
pub fn handles(pid: u32) -> (u32, u32) {
    // SAFETY: read rights on a process of the test; handle closed by `Handle`.
    unsafe {
        let h = win::Handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid));
        (GetGuiResources(h.0, GR_GDIOBJECTS), GetGuiResources(h.0, GR_USEROBJECTS))
    }
}

/// Opened and closed again and again, with a frozen application among the others: nothing is left behind.
pub fn lasting() -> Check {
    let s = scene("29")?;
    let pid = s._app.0.id();
    // SAFETY: message understood by our test windows only.
    unsafe { PostMessageW(s.solo.win.hwnd(), windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 7, 4000, 0) };
    for _ in 0..3 {
        opened()?;
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open");
    }
    let (before, start) = (handles(pid), usage(&[pid]));
    for i in 0..40 {
        chord(F10);
        ensure!(until(|| seen().is_some()), "not open at turn {i}");
        // Hurried keys: across the tabs, the cards and the Spaces, and a search.
        for k in [VK_RIGHT, VK_RIGHT, VK_UP, VK_RIGHT, VK_LEFT, VK_DOWN, VK_DOWN] {
            keys(&[k]);
        }
        if i % 4 == 0 {
            write("al");
            keys(&[VK_ESCAPE]);
        }
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open at turn {i}");
    }
    ensure!(until(|| win::foreground() == s.a.win), "the keyboard did not come back: {:?}", win::foreground());
    let (after, end) = (handles(pid), usage(&[pid]));
    println!("    40 times: drawing {} -> {}, windows {} -> {}", before.0, after.0, before.1, after.1);
    println!(
        "    private memory {:.1} -> {:.1} MB, processor {:.0} ms a time",
        start.1,
        end.1,
        (end.0 - start.0) / 40.0
    );
    // The count of windows moves by 4 or 5 on its own. One left at each turn would make 40.
    ensure!(after.0 <= before.0 + 4 && after.1 <= before.1 + 10, "handles left behind");
    let more = (end.1 - start.1) as i32;
    ensure!(more < 3, "memory left behind");
    let quiet = usage(&[pid]).0;
    pause(8000);
    let idle = (usage(&[pid]).0 - quiet) as u32;
    println!("    closed, for 8 s: {idle} ms of processor");
    ensure!(idle < 40, "something runs while Mission Control is closed");
    s.end()
}

/// Times seen on the screen, with more and more windows. Nothing is checked against a limit.
pub fn measure() -> Check {
    let desks = Desktops::enter()?;
    let mut wins: Vec<TestWindow> = Vec::new();
    let app = started_with(KEYS, &[])?;
    let pid = app.0.id();
    let mut far: Option<u128> = None;
    for (count, spaces) in [(10, 0), (25, 1), (50, 3)] {
        while desks.sp.count().unwrap_or(9) < desks.before_count() + spaces {
            far = Some(desks.add(&format!("3{}", desks.sp.count().unwrap_or(0)))?);
        }
        while wins.len() < count {
            let i = wins.len() as i32;
            let at = (80 + i % 10 * 60, 120 + i % 7 * 40, 640, 420);
            wins.push(TestWindow::new(&format!("Window {i}"), at, &[]));
            if i % 5 == 4 {
                let ids: Vec<String> = wins[wins.len() - 3..].iter().map(|w| w.win.0.to_string()).collect();
                order(&format!("group {}", ids.join(" ")));
                if let Some(d) = far.filter(|_| i % 10 == 9) {
                    pause(400);
                    order(&format!("space {} id {d:x}", ids[0]));
                    arrived(&desks, wins[i as usize].win, d)?;
                }
            }
        }
        pause(800);
        // The shortcut must not reach a window of the user.
        // With a single shadow, a tab that is not shown waits outside the screens, where no click reaches it.
        let here = |w: &Win| !w.cloaked() && w.visible_rect().is_some_and(Monitor::shows);
        let top = wins.iter().rev().map(|w| w.win).find(here).ok_or("no window here")?;
        raise(top);
        let v = top.visible_rect().ok_or("window lost")?;
        click((v.l + v.r) / 2, (v.t + v.b) / 2);
        ensure!(until(|| win::foreground() == top), "test window not in front");
        // Where the image of the first card must appear, and its color there.
        let o = opened()?;
        pause(400);
        let (room, card) = (o.room, o.cards.first().ok_or("no card")?.1);
        let (edge, image) = ((4, 540), ((card.l + card.r) / 2, card.t + card.h() * 3 / 5));
        let (ground, content) = (pixel(edge.0, edge.1), pixel(image.0, image.1));
        let close = || -> Check {
            keys(&[VK_ESCAPE]);
            pause(30);
            keys(&[VK_ESCAPE]);
            ensure!(until(|| seen().is_none()), "still open");
            Ok(())
        };
        keys(&[b'W'.into()]);
        pause(300);
        let found = pixel(room.l + 70, room.t + 1);
        close()?;
        // One look at the screen for each opening, later and later: DWM serves whoever reads the screen in a loop
        // first, and its other answers then take ten times longer.
        let (mut seen_at, mut full_at, mut image_at, mut hits_at) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut inside, mut cost) = (Vec::new(), 0.0);
        for wait in (10..=250).step_by(24) {
            pause(200);
            let was = pixel(edge.0, edge.1);
            pause(60);
            let cpu = usage(&[pid]).0;
            let t = Instant::now();
            chord(F10);
            pause(wait);
            let (e, i) = (pixel(edge.0, edge.1), pixel(image.0, image.1));
            let ms = t.elapsed().as_millis();
            seen_at.push((ms, e != was));
            full_at.push((ms, e == ground));
            image_at.push((ms, i == content));
            pause(300);
            cost += usage(&[pid]).0 - cpu;
            inside.push(now()?.opened);
            let t = Instant::now();
            keys(&[b'W'.into()]);
            pause(wait / 2);
            let shown = pixel(room.l + 70, room.t + 1) == found;
            hits_at.push((t.elapsed().as_millis(), shown));
            pause(100);
            close()?;
        }
        let turns = inside.len() as f64;
        // Between the last look that came too early and the first one from which everything was there.
        let from = |v: &[(u128, bool)]| {
            let early = v.iter().filter(|x| !x.1).map(|x| x.0).max().unwrap_or(0);
            let there = v.iter().filter(|x| x.1 && x.0 > early).map(|x| x.0).min();
            there.map_or_else(|| format!("later than {early} ms"), |t| format!("between {early} and {t} ms"))
        };
        let (_, private, _) = usage(&[pid]);
        chord(F10);
        ensure!(until(|| seen().is_some()), "not open");
        pause(400);
        let (cpu, open, _) = usage(&[pid]);
        pause(3000);
        let still = usage(&[pid]).0 - cpu;
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open");
        println!("    {count} windows, {} Spaces, {} images on screen", desks.before_count() + spaces, o.images);
        println!(
            "      from the key: seen {}, opaque {}, image in the first card {}",
            from(&seen_at),
            from(&full_at),
            from(&image_at)
        );
        println!("      inside TabSpace, keyboard included: {}", stats(&mut inside));
        println!("      from a letter to the results: {}", from(&hits_at));
        println!("      {:.0} ms of processor for one opening, {still:.0} ms in 3 s left open", cost / turns);
        println!("      private memory: {private:.1} MB closed, {open:.1} MB open");
    }
    drop((app, wins));
    desks.restore()
}

/// On the screen of the pointer or of the window in use, whole, and gone when the screens change.
pub fn screens() -> Check {
    let all = every_screen();
    let s = trio_on(all[0], "")?;
    for m in &all {
        move_to((m.work.l + m.work.r) / 2, m.work.b - 60);
        pause(100);
        let o = opened()?;
        ensure!(
            Win(o.win).rect() == Some(m.full),
            "not on the screen of the pointer: {:?}, {:?}",
            Win(o.win).rect(),
            m.full
        );
        let inside = |r: &Rect| r.l >= m.full.l && r.r <= m.full.r && r.t >= m.full.t && r.b <= m.full.b;
        let places: Vec<Rect> =
            o.cards.iter().map(|c| c.1).chain(o.spaces.iter().map(|x| x.1)).chain([o.new]).collect();
        ensure!(!places.is_empty() && places.iter().all(inside), "something is out of the screen: {places:?}");
        // A tab chosen from another screen is still the right one.
        let other = if win::foreground() == s.b.win { s.c.win } else { s.b.win };
        click_on(o.tab(other)?);
        ensure!(until(|| win::foreground() == other && seen().is_none()), "another window: {:?}", win::foreground());
    }
    opened()?;
    super::reliability::tell(windows_sys::Win32::UI::WindowsAndMessaging::WM_DISPLAYCHANGE, 32);
    ensure!(until(|| seen().is_none()), "still open after a change of screens");
    ensure!(until(|| one().is_ok_and(|g| g.aligned())), "not aligned: {:?}", groups());
    drop(s);
    let s = trio_on(all[0], "mission-control-screen = active-window\nanimations = no\n")?;
    let m = all[all.len() - 1];
    move_to((m.work.l + m.work.r) / 2, m.work.b - 60);
    pause(100);
    let o = opened()?;
    let on = Monitor::at_rect(s.a.win.visible_rect().ok_or("window lost")?).full;
    ensure!(Win(o.win).rect() == Some(on), "not on the screen of the window in use");
    println!("    {} screens", all.len());
    keys(&[VK_ESCAPE]);
    ensure!(until(|| seen().is_none()), "still open");
    Ok(())
}

/// The main screen first.
fn every_screen() -> Vec<Monitor> {
    let mut all: Vec<Monitor> = Monitor::all().into_iter().map(Monitor::at_rect).collect();
    all.sort_by_key(|m| (m.full.l, m.full.t) != (0, 0));
    all
}

fn trio_on(m: Monitor, more: &str) -> Result<Set, String> {
    let open = |n, x, y| TestWindow::new(n, (m.work.l + x, m.work.t + y, 640, 420), &[]);
    let (a, b, c) = (open("Alpha", 150, 220), open("Beta", 420, 300), open("Gamma", 90, 330));
    let app = started_with(&format!("{KEYS}{more}"), &[&a, &b, &c])?;
    let (x, y) = one()?.tab_point(0)?;
    click(x, y);
    ensure!(until(|| win::foreground() == a.win), "Alpha not active");
    Ok(Set { a, b, c, app })
}

/// Real applications opened on purpose (`BENCH_WINDOWS`, their numbers): is their live preview on the screen, here,
/// on another Space, then minimized?
pub fn real() -> Check {
    let wins: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|w| w.parse().ok().map(Win))
        .collect();
    ensure!(!wins.is_empty(), "BENCH_WINDOWS: numbers of windows opened for this test");
    let desks = Desktops::enter()?;
    let there = desks.add("36")?;
    let app = started_with(KEYS, &[])?;
    let home = desks.home();
    for (state, id) in [("here", home), ("on another Space", there), ("minimized", there)] {
        for w in &wins {
            match state {
                "minimized" => w.show_async(SW_MINIMIZE),
                _ => ensure!(desks.sp.move_window(*w, id), "window not moved"),
            }
        }
        pause(600);
        // By command: the bench never sends a key to an application it did not write.
        order("mission-control");
        let first = shows("not open", |_| true)?;
        // Windows gives the keyboard to a command only after a click.
        click(first.room.l - 10, first.room.b - 5);
        ensure!(until(|| win::foreground().0 == first.win), "Mission Control has no keyboard");
        // A second click on the selected Space would go there.
        if first.selected != id {
            click_on(first.space(id)?);
        }
        let o = shows("Space not selected", |o| o.selected == id)?;
        ensure!(o.cards.len() == wins.len(), "{} cards for {} windows", o.cards.len(), wins.len());
        pause(600);
        // Without a preview, the middle of a card is one color around an icon.
        let look = |r: Rect| -> Vec<u32> {
            let at = |i: i32| (r.l + r.w() * (2 + i % 7) / 10, r.t + r.h() * (3 + i / 7) / 9);
            (0..35).map(|i| pixel(at(i).0, at(i).1)).collect()
        };
        for (i, (_, r)) in o.cards.iter().enumerate() {
            let (a, b) = (look(*r), look(*r));
            let colors: std::collections::HashSet<u32> = a.iter().copied().collect();
            println!("    {state}, window {}: {} colors, moving: {}", i + 1, colors.len(), a != b);
        }
        println!("      {} images for {} windows", o.images, wins.len());
        shot(&format!("real-{}", state.replace(' ', "-")), Win(o.win).rect().ok_or("closed")?)?;
        keys(&[VK_ESCAPE]);
        ensure!(until(|| seen().is_none()), "still open");
    }
    drop(app);
    wins.iter().for_each(|w| w.show_async(SW_SHOWNOACTIVATE));
    desks.restore()
}

/// Real applications dragged in Mission Control: joined, one sent to another Space, then the group after it and back.
pub fn real_drag() -> Check {
    let wins: Vec<Win> = env::var("BENCH_WINDOWS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|w| w.parse().ok().map(Win))
        .collect();
    ensure!(wins.len() == 3, "BENCH_WINDOWS: numbers of three windows opened for this test");
    let desks = Desktops::enter()?;
    let there = desks.add("37")?;
    let app = started_with(KEYS, &[])?;
    let home = desks.home();
    let on = |id: u128| until(|| wins.iter().all(|w| desks.sp.desktop_of(*w) == id));
    order("mission-control");
    let o = shows("three windows not shown", |o| o.cards.iter().filter(|c| c.0 == 0).count() == 3)?;
    click(o.room.l - 10, o.room.b - 5);

    let alone = |o: &Seen| -> Vec<Rect> { o.cards.iter().filter(|c| c.0 == 0).map(|c| c.1).collect() };
    let cards = alone(&o);
    carry(middle(cards[0]), middle(cards[1]), 60);
    drop_here();
    let o = shows("two windows did not join", |o| o.cards.len() == 2 && alone(o).len() == 1)?;
    let gid = o.cards.iter().find(|c| c.0 != 0).ok_or("no group")?.0;
    carry(middle(alone(&o)[0]), middle(o.card(gid)?), 60);
    drop_here();
    let o = shows("the third did not join", |o| o.cards.len() == 1 && o.tabs.len() == 3)?;
    println!("    three applications joined");

    carry(middle(o.tab(wins[1])?), middle(o.space(there)?), 60);
    drop_here();
    ensure!(until(|| desks.sp.desktop_of(wins[1]) == there), "the tab did not reach the other Space");
    ensure!(until(|| group_with(wins[1]).is_none()), "it is still in the group");
    println!("    one tab sent to another Space");

    let o = shows("the group is not alone here", |o| o.cards.len() == 1 && o.tabs.len() == 2)?;
    carry(middle(o.card(gid)?), middle(o.space(there)?), 60);
    drop_here();
    ensure!(on(there), "the group did not reach the other Space");
    click_on(now()?.space(there)?);
    let o = shows("both cards not shown there", |o| o.selected == there && o.cards.len() == 2)?;
    carry(middle(o.card(gid)?), middle(o.space(home)?), 60);
    drop_here();
    ensure!(
        until(|| [wins[0], wins[2]].iter().all(|w| desks.sp.desktop_of(*w) == home)),
        "the group did not come back"
    );
    println!("    the group went there and came back");
    ensure!(Layout::read().is_some_and(|l| l.current() == home), "the user was taken elsewhere");
    drop(app);
    ensure!(wins.iter().all(|w| w.rect().is_some()), "a window is gone");
    desks.restore()
}
