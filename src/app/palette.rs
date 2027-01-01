//! Command palette: a few letters find a command, a tab, a window, a group, a Space or a workspace.
//!
//! Made when it is asked for and destroyed when it loses the keyboard: closed, it costs nothing. It knows nothing about
//! doing things: a line holds a command of [`crate::model::command`], and `run` decides.

use super::*;
use crate::model::command::{ALL, Category, Command, GroupRef, Takes, flat};
use crate::model::recent::Recent;
use crate::model::search::{self, Entry};
use crate::model::text;
use crate::platform::identity;
use overview::shown_name;
use run::{Context, Outcome};
use windows_sys::Win32::UI::Accessibility::NotifyWinEvent;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_BACK, VK_CONTROL, VK_END, VK_ESCAPE, VK_HOME, VK_NEXT, VK_PRIOR, VK_RETURN, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{OBJID_CLIENT, SetWindowTextW, WA_INACTIVE, WS_EX_TOPMOST};

const WIDTH: i32 = 640;
const FIELD: i32 = 56;
const ROW: i32 = 46;
const FOOT: i32 = 34;
/// Most lines in view.
const LINES: i32 = 9;
/// The key P, which has no name in Windows.
const VK_P: u16 = b'P' as u16;
/// Longest text that can be typed.
const LONGEST: usize = 80;

/// Something that a command can be given.
#[derive(Debug, Clone)]
pub(super) struct Offer {
    pub title: String,
    pub detail: String,
    pub arg: Arg,
    /// Window whose icon stands for it, unless there is a sign.
    pub win: Option<Win>,
    pub sign: Option<Sign>,
}

impl Offer {
    pub(super) const fn new(title: String, arg: Arg) -> Self {
        Self { title, detail: String::new(), arg, win: None, sign: None }
    }
}

/// What a line does.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Goal {
    Run(Call),
    /// Asks what to give to the command.
    Choose(Id),
    /// This very window, wherever it is.
    Window(win::Identity),
}

/// What a line is about. A first character keeps only some of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Command,
    /// Tabs, windows and groups: `@`.
    Window,
    /// Spaces and workspaces: `#`.
    Place,
}

#[derive(Debug, Clone)]
struct Line {
    kind: Kind,
    title: String,
    detail: String,
    symbol: &'static str,
    win: Option<Win>,
    /// Picture that the user gave to the group.
    sign: Option<Sign>,
    keys: String,
    goal: Goal,
    /// Why it cannot be done now.
    why: Option<String>,
    pinned: bool,
}

#[derive(Debug)]
pub(super) struct Palette {
    win: Win,
    /// Window that had the keyboard before.
    from: Win,
    ctx: Context,
    /// Command that waits for what it is given, and what was typed before it was chosen.
    step: Option<(Id, String)>,
    query: String,
    lines: Vec<Line>,
    /// The same, made ready to be searched.
    entries: Vec<Entry>,
    /// Lines found, best first.
    found: Vec<usize>,
    at: usize,
    first: usize,
    shown: usize,
    /// See `Navigator::pointer`.
    pointer: (i32, i32),
    canvas: Canvas,
    /// Time to open, for the measurements.
    opened_in: f64,
    /// Time of the last search and of its drawing.
    searched_in: f64,
}

impl Drop for Palette {
    fn drop(&mut self) {
        // SAFETY: window created by `open_palette`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

/// Symbol of a category.
pub(super) const fn symbol(c: Category) -> &'static str {
    match c {
        Category::Tabs => "\u{e737}",
        Category::Groups => "\u{e8a9}",
        Category::Layout => "\u{e89f}",
        Category::Spaces => "\u{e7c4}",
        Category::Workspaces => "\u{e8f1}",
        Category::Navigation => "\u{e773}",
        Category::Windows => "\u{e7fb}",
        Category::Appearance => "\u{e790}",
        Category::Settings => "\u{e713}",
        Category::Application => "\u{ecaa}",
    }
}

struct ResultRow {
    mark: Rect,
    label: Rect,
    shortcut: Option<Rect>,
    pin: Option<Rect>,
}

impl ResultRow {
    fn new(r: Rect, dpi: u32, dir: text::Direction, keys: Option<i32>, pinned: bool) -> Self {
        let s = |v| scale(v, dpi);
        let mid = (r.t + r.b) / 2;
        let mark = Rect::new(r.l + s(10), mid - s(12), r.l + s(34), mid + s(12));
        let end = r.r - s(12);
        let shortcut = keys.map(|w| Rect::new(end - w - s(16), mid - s(11), end, mid + s(11)));
        let end = shortcut.map_or(end, |k| k.l - s(10));
        let pin = pinned.then(|| Rect::new(end - s(16), mid - s(10), end, mid + s(10)));
        let end = pin.map_or(end, |p| p.l - s(8));
        let place = |part| dir.place(r, part);
        Self {
            mark: place(mark),
            label: place(Rect { l: mark.r + s(10), r: end, ..r }),
            shortcut: shortcut.map(place),
            pin: pin.map(place),
        }
    }
}

#[test]
fn palette_keeps_shortcuts_and_pins_clear_of_the_result_label() {
    use text::Direction::*;
    let row = Rect::new(8, 53, 723, 113);
    for dpi in [96, 120, 144, 192] {
        let a = ResultRow::new(row, dpi, Ltr, Some(105), true);
        let b = ResultRow::new(row, dpi, Rtl, Some(105), true);
        assert_eq!(b.label, Rtl.place(row, a.label));
        assert!(b.shortcut.unwrap().r < b.pin.unwrap().l && b.pin.unwrap().r < b.label.l);
        assert!(b.label.r < b.mark.l && b.label.w() > 0);
        let plain = ResultRow::new(row, dpi, Rtl, None, false);
        assert!(plain.label.w() > b.label.w());
    }
}

impl Palette {
    /// What was typed, without the character that chooses what to look for.
    fn wanted(&self) -> (Option<Kind>, &str) {
        let kinds = [('>', Kind::Command), ('@', Kind::Window), ('#', Kind::Place)];
        let first = self.query.chars().next();
        match kinds.iter().find(|k| self.step.is_none() && Some(k.0) == first) {
            Some(k) => (Some(k.1), &self.query[1..]),
            None => (None, &self.query),
        }
    }

    fn look(&mut self) {
        let (kind, text) = self.wanted();
        let fits = |i: &usize| kind.is_none_or(|k| self.lines[*i].kind == k);
        self.found = if text.trim().is_empty() {
            // Nothing typed: the commands. The rest is there as soon as something is asked.
            let only = kind.or(self.step.is_none().then_some(Kind::Command));
            (0..self.lines.len()).filter(|&i| only.is_none_or(|k| self.lines[i].kind == k)).collect()
        } else {
            search::find(text, &self.entries).into_iter().filter(fits).collect()
        };
        (self.at, self.first) = (0, 0);
    }

    fn set_lines(&mut self, lines: Vec<(Line, String)>) {
        self.entries = lines.iter().map(|(l, others)| Entry::new(&l.title, others)).collect();
        self.lines = lines.into_iter().map(|l| l.0).collect();
        self.look();
    }

    fn line(&self) -> Option<&Line> {
        self.found.get(self.at).map(|&i| &self.lines[i])
    }

    const fn s(&self, v: i32) -> i32 {
        scale(v, self.canvas.dpi)
    }
    fn place(&self, row: usize) -> Rect {
        let t = self.s(FIELD) + self.s(ROW) * row as i32;
        Rect::new(self.s(8), t, self.canvas.w - self.s(8), t + self.s(ROW))
    }
    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        let rows = self.found.len().saturating_sub(self.first).min(self.shown);
        (0..rows).find(|&r| self.place(r).contains(x, y)).map(|r| self.first + r)
    }

    fn draw(&mut self, th: Theme, reg: &Registry) {
        let dir = text::Direction::current();
        let dpi = self.canvas.dpi;
        let s = |v| scale(v, dpi);
        let whole = Rect::new(0, 0, self.canvas.w, self.canvas.h);
        let place = |part| dir.place(whole, part);
        let places: Vec<Rect> = (0..self.shown).map(|r| self.place(r)).collect();
        let c = &mut self.canvas;
        c.fill(whole, 0, 0, th.line);
        c.fill(Rect::new(1, 1, whole.r - 1, whole.b - 1), s(10), s(10), th.bar);

        // What is typed.
        let mut left = s(20);
        let mark = Rect::new(left, 0, left + s(20), s(FIELD));
        c.text("\u{e721}", place(mark), Face::Symbol, Align::Center, th.dim);
        left += s(30);
        if let Some((id, _)) = &self.step {
            let title = id.get().title();
            let w = (c.measure(title, Face::Strong) + s(20)).min(whole.r / 2);
            let chip = Rect::new(left, s(14), left + w, s(FIELD - 14));
            c.fill(place(chip), s(6), s(6), th.accent);
            c.text(
                title,
                place(Rect::new(chip.l + s(10), chip.t, chip.r - s(6), chip.b)),
                Face::Strong,
                Align::Start,
                th.on_accent,
            );
            left = chip.r + s(10);
        }
        let room = Rect::new(left, 0, whole.r - s(20), s(FIELD));
        if self.query.is_empty() {
            let ask = match &self.step {
                Some((id, _)) => text::of("choose.which", id.get().takes.kind()),
                None => tr!("palette.search"),
            };
            let prompt = place(Rect { l: room.l + s(4), ..room });
            c.text(ask, prompt, Face::Text, Align::Start, th.dim);
        }
        let x = c.query(&self.query, place(room), th.text, s(1));
        c.fill(Rect::new(x, s(18), x + s(1).max(1), s(FIELD - 18)), 0, 0, th.accent);
        c.fill(Rect::new(1, s(FIELD) - 1, whole.r - 1, s(FIELD)), 0, 0, th.line);

        if self.found.is_empty() {
            let text =
                if self.lines.is_empty() { tr!("palette.nothing-to-choose") } else { tr!("common.nothing-matches") };
            let r = Rect::new(s(20), s(FIELD), whole.r - s(20), s(FIELD + ROW));
            c.text(text, r, Face::Text, Align::Start, th.dim);
        }
        for (r, (i, &l)) in places.iter().zip(self.found.iter().enumerate().skip(self.first)) {
            let line = &self.lines[l];
            let place = |part| dir.place(*r, part);
            if i == self.at {
                c.fill(Rect::new(r.l, r.t + s(2), r.r, r.b - s(2)), s(6), s(6), th.tab);
                c.fill(place(Rect::new(r.l, r.t + s(13), r.l + s(3), r.b - s(13))), 0, 0, th.accent);
            }
            let mid = (r.t + r.b) / 2;
            let keys = (!line.keys.is_empty()).then(|| c.measure(&bidi::technical(&line.keys), Face::Text));
            let ResultRow { mark, label, shortcut, pin } = ResultRow::new(*r, dpi, dir, keys, line.pinned);
            match line.win.and_then(|w| reg.get(w)).and_then(|m| m.icon.as_ref()) {
                _ if line.sign.is_some() => {
                    if let Some(sign) = &line.sign {
                        sign.draw(c, reg, mark, s(16), th.text);
                    }
                }
                Some(icon) => c.icon(Some(icon), mark.l + s(4), mid - s(8), s(16)),
                None => {
                    let ink = if line.why.is_some() { th.dim } else { th.accent };
                    c.text(line.symbol, mark, Face::Symbol, Align::Center, ink);
                }
            }
            if let Some(chip) = shortcut {
                c.fill(chip, s(4), s(4), th.line);
                c.text(&bidi::technical(&line.keys), chip, Face::Text, Align::Center, th.text);
            }
            if let Some(pin) = pin {
                c.text("\u{e718}", pin, Face::Symbol, Align::Center, th.dim);
            }
            let ink = if line.why.is_some() { th.dim } else { th.text };
            // Keep the search entry and command target in their original form.
            let title = if matches!(&line.goal, Goal::Run(Call { arg: Some(Arg::Place(_)), .. }))
                && let Some((number, name)) = line.title.split_once("  ")
            {
                std::borrow::Cow::Owned(format!("{}  {}", bidi::technical(number), bidi::name(name)))
            } else {
                bidi::name(&line.title)
            };
            let detail = line.why.as_ref().unwrap_or(&line.detail);
            if detail.is_empty() {
                c.text(&title, label, Face::Strong, Align::Start, ink);
                continue;
            }
            c.text(&title, Rect { t: r.t + s(4), b: mid + s(1), ..label }, Face::Strong, Align::Start, ink);
            c.text(detail, Rect { t: mid, b: r.b - s(4), ..label }, Face::Text, Align::Start, th.dim);
        }

        let foot = Rect::new(1, whole.b - s(FOOT), whole.r - 1, whole.b - 1);
        c.fill(Rect::new(1, foot.t, whole.r - 1, foot.t + 1), 0, 0, th.line);
        let help = if self.step.is_some() { tr!("palette.help.choose") } else { tr!("palette.help") };
        c.text(help, place(Rect::new(s(20), foot.t, foot.r - s(20), foot.b)), Face::Text, Align::Start, th.dim);
        c.present(self.win, None, whole, s(10), s(10));
        self.tell();
    }

    /// Says to a screen reader which line is chosen: the name of the window carries it.
    fn tell(&self) {
        let what = self.line().map_or_else(
            || tr!("common.nothing-found").to_owned(),
            |l| {
                let more = l.why.as_ref().map_or_else(|| l.detail.clone(), |w| tr!("palette.unavailable", why = w));
                format!("{}. {more} {}", bidi::name(&l.title), bidi::technical(&l.keys))
            },
        );
        let name = wide(&tr!("palette.spoken", choice = what.trim_end()));
        // SAFETY: text alive during the call; window of this thread.
        unsafe {
            SetWindowTextW(self.win.hwnd(), name.as_ptr());
            NotifyWinEvent(EVENT_OBJECT_NAMECHANGE, self.win.hwnd(), OBJID_CLIENT, 0);
        }
    }

    /// What it shows, for the tests.
    pub fn dump(&self, out: &mut String) {
        let step = self.step.as_ref().map_or("none", |s| s.0.get().name);
        let r = self.win.rect().unwrap_or_default();
        let _ = writeln!(
            out,
            "palette {} rect={},{},{},{} lines={} found={} step={step} opened={:.2} searched={:.2} query={}",
            self.win.0,
            r.l,
            r.t,
            r.r,
            r.b,
            self.lines.len(),
            self.found.len(),
            self.opened_in,
            self.searched_in,
            self.query
        );
        for (row, (i, &l)) in self.found.iter().enumerate().skip(self.first).take(self.shown).enumerate() {
            let (l, p) = (&self.lines[l], self.place(row).offset(r.l, r.t));
            let mark = if i == self.at { "*" } else { "-" };
            let can = if l.why.is_some() { "off" } else { "on" };
            let detail = l.why.as_ref().unwrap_or(&l.detail);
            let _ =
                writeln!(out, "entry {mark} {can} {},{},{},{} {} | {} | {detail}", p.l, p.t, p.r, p.b, l.title, l.keys);
        }
    }
}

impl App {
    /// Screen where something should be shown: the one of the window in use, else of the pointer.
    pub(super) fn screen_in_use(&self) -> Monitor {
        let front = root_owner(win::foreground());
        let at = front.visible_rect().filter(|r| r.w() > 0 && front != win::shell());
        at.map_or_else(
            || {
                let (x, y) = win::cursor();
                Monitor::at_point(x, y)
            },
            Monitor::at_rect,
        )
    }

    /// Opens the palette, or closes it if it is there. `step`: a command that waits for what it is given.
    pub(super) fn open_palette(&mut self, step: Option<Id>, ctx: Option<Context>) {
        if self.palette.is_some() && step.is_none() {
            return self.close_palette();
        }
        let start = Instant::now();
        self.palette = None;
        self.close_picker();
        self.navigator = None;
        self.end_rename(true);
        self.close_overview();
        self.layout = Layout::read();
        let (ctx, from) = (ctx.unwrap_or_else(|| self.context()), root_owner(win::foreground()));
        let m = self.screen_in_use();
        let s = |v| scale(v, m.dpi);
        let shown = ((m.work.h() - s(FIELD + FOOT + 80)) / s(ROW)).clamp(1, LINES);
        let (w, h) = (s(WIDTH).min(m.work.w()), s(FIELD + FOOT) + s(ROW) * shown);
        let (l, t) = (m.work.l + (m.work.w() - w) / 2, m.work.t + (m.work.h() - h) / 3);
        let win = create_window("TabSpacePalette", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        win.place_own(Rect::new(l, t, l + w, t + h), ZOrder::Keep);
        let lines = match step {
            Some(id) => self.choice_lines(id, &ctx),
            None => self.palette_lines(&ctx),
        };
        let mut p = Palette {
            win,
            from,
            ctx,
            step: step.map(|id| (id, String::new())),
            query: String::new(),
            lines: Vec::new(),
            entries: Vec::new(),
            found: Vec::new(),
            at: 0,
            first: 0,
            shown: shown as usize,
            pointer: win::cursor(),
            canvas: Canvas::new(w, h, m.dpi),
            opened_in: 0.0,
            searched_in: 0.0,
        };
        p.set_lines(lines);
        p.draw(self.theme, &self.reg);
        // SAFETY: window of this thread.
        unsafe { ShowWindow(win.hwnd(), SW_SHOWNOACTIVATE) };
        win.activate();
        p.opened_in = start.elapsed().as_secs_f64() * 1000.0;
        self.palette = Some(p);
    }

    /// Closes it: the window in use before gets the keyboard back, before anything is done to it.
    pub(super) fn close_palette(&mut self) {
        let Some(p) = self.palette.take() else { return };
        let had_keyboard = win::foreground() == p.win;
        if had_keyboard && p.from.exists() && p.from.visible() && !p.from.cloaked() && !p.from.minimized() {
            p.from.activate();
        }
        drop(p);
        if had_keyboard {
            self.refocus();
        }
    }

    /// Everything that can be found, in the order of the list. The text says what else finds a line.
    fn palette_lines(&self, ctx: &Context) -> Vec<(Line, String)> {
        let first = if self.settings.recent { self.recent.first() } else { Vec::new() };
        let place = |c: &Command| first.iter().position(|id| *id == c.id).unwrap_or(first.len());
        let mut commands: Vec<(Line, String)> = Vec::with_capacity(ALL.len());
        let mut order: Vec<&Command> = ALL.iter().filter(|c| c.id != Id::Palette).collect();
        order.sort_by_key(|c| place(c));
        for c in order {
            let line = Line {
                kind: Kind::Command,
                title: c.title().into(),
                detail: format!("{} \u{b7} {}", c.category.title(), c.about()),
                symbol: symbol(c.category),
                win: None,
                sign: None,
                keys: self.settings.keys_of(&c.id.into()).map_or_else(String::new, |k| k.to_string()),
                goal: if c.takes == Takes::Nothing { Goal::Run(c.id.into()) } else { Goal::Choose(c.id) },
                why: self.can(c.id, ctx).err(),
                pinned: self.recent.is_pinned(c.id),
            };
            commands.push((line, format!("{} {} {}", c.words(), c.category.title(), c.name)));
        }
        // What cannot be done now stays in the list, after the rest: it says why. What was used keeps its place.
        commands.sort_by_key(|(l, _)| match l.goal {
            Goal::Run(Call { id, .. }) | Goal::Choose(id) => l.why.is_some() && !first.contains(&id),
            Goal::Window(_) => false,
        });
        let mut out = commands;
        let simple = |kind, symbol, title: String, detail: String, goal| Line {
            kind,
            title,
            detail,
            symbol,
            win: None,
            sign: None,
            keys: String::new(),
            goal,
            why: None,
            pinned: false,
        };
        let keyed = |mut l: Line| {
            if let Goal::Run(call) = &l.goal {
                l.keys = self.settings.keys_of(call).map_or_else(String::new, |k| k.to_string());
            }
            l
        };
        let group = Category::Groups;
        for o in self.offers(Id::ActivateGroup, ctx) {
            let mut l = simple(
                Kind::Window,
                symbol(group),
                o.title,
                tr!("palette.group", content = o.detail),
                Goal::Run(Call::with(Id::ActivateGroup, o.arg)),
            );
            (l.win, l.sign) = (o.win, o.sign);
            out.push((keyed(l), format!("group {}", tr!("palette.words.group"))));
        }
        for (g, w) in (0..self.groups.len()).flat_map(|g| self.groups[g].tabs.items().iter().map(move |w| (g, *w))) {
            let (Some(m), Some(id)) = (self.reg.get(w), win::Identity::of(w)) else { continue };
            let (app, name) = (shown_name(stem(&m.exe)), if m.name.is_empty() { &m.title } else { &m.name });
            let stack = self.groups[g].tabs.stack_of(w).map(|s| self.stack_label(g, s));
            let mut detail = ui_tr!("palette.tab", application = app, group = self.label(g));
            if let Some(stack) = &stack {
                detail = text::list(&[detail, tr!("stacks.spoken", stack = stack)]);
            }
            let mut l = simple(Kind::Window, symbol(Category::Tabs), name.clone(), detail, Goal::Window(id));
            l.win = Some(w);
            out.push((
                l,
                format!(
                    "tab {} {app} {} {} {}",
                    tr!("palette.words.tab"),
                    m.title,
                    self.label(g),
                    stack.unwrap_or_default()
                ),
            ));
        }
        for w in win::applications() {
            if self.reg.get(w).is_some() || !isolation::may_touch(w) {
                continue;
            }
            let Some(exe) = win::process_path(w.owner_ids().0).filter(|e| !self.settings.excludes(e)) else { continue };
            let Some(id) = win::Identity::of(w) else { continue };
            let app = shown_name(stem(&exe));
            let l = simple(
                Kind::Window,
                symbol(Category::Windows),
                w.title(),
                ui_tr!("palette.window", application = app),
                Goal::Window(id),
            );
            out.push((l, format!("window {} {app}", tr!("palette.words.window"))));
        }
        for o in self.offers(Id::SwitchSpace, ctx) {
            let goal = Goal::Run(Call::with(Id::SwitchSpace, o.arg));
            let l =
                simple(Kind::Place, symbol(Category::Spaces), o.title, tr!("palette.space", content = o.detail), goal);
            out.push((keyed(l), format!("space desktop {}", tr!("palette.words.space"))));
        }
        for o in self.offers(Id::SwitchScreenSpace, ctx) {
            let goal = Goal::Run(Call::with(Id::SwitchScreenSpace, o.arg));
            let detail = tr!("palette.screen-space", content = o.detail);
            out.push((
                keyed(simple(Kind::Place, symbol(Category::Spaces), o.title, detail, goal)),
                format!("space monitor {}", tr!("palette.words.screen-space")),
            ));
        }
        for o in self.offers(Id::PreviewWorkspace, ctx) {
            let goal = Goal::Run(Call::with(Id::PreviewWorkspace, o.arg));
            let detail = tr!("palette.workspace").into();
            let l = simple(Kind::Place, symbol(Category::Workspaces), o.title, detail, goal);
            out.push((keyed(l), format!("workspace profile {}", tr!("palette.words.workspace"))));
        }
        out
    }

    /// What this command can be given now.
    pub(super) fn offers(&self, id: Id, ctx: &Context) -> Vec<Offer> {
        let here = ctx.group().and_then(|gid| self.index(gid));
        let group = |g: usize| {
            let gr = &self.groups[g];
            let n = gr.tabs.len();
            Offer {
                title: self.label(g),
                detail: ui_trn!("count.tabs", n) + &self.where_is(gr.space),
                arg: Arg::Group(GroupRef { key: gr.key, name: gr.name.clone() }),
                win: Some(gr.tabs.active()),
                sign: self.sign_of(g),
            }
        };
        let named = |w: Win| {
            self.reg.get(w).map_or_else(String::new, |m| if m.name.is_empty() { &m.title } else { &m.name }.clone())
        };
        match id.get().takes {
            Takes::Nothing => Vec::new(),
            Takes::Place => {
                let tabs = here.map_or(&[][..], |g| self.groups[g].tabs.items());
                // A visible tab cannot be shown once more.
                let fits = |w: Win| id != Id::AddPane || here.is_some_and(|g| !self.groups[g].shows(w));
                let offer = |(i, &w): (usize, &Win)| Offer {
                    title: format!("{}  {}", i + 1, named(w)),
                    detail: String::new(),
                    arg: Arg::Place(i as u8 + 1),
                    win: Some(w),
                    sign: None,
                };
                tabs.iter().enumerate().take(99).filter(|t| fits(*t.1)).map(offer).collect()
            }
            Takes::Tab => {
                let all = (0..self.groups.len()).flat_map(|g| self.groups[g].tabs.items().iter().map(move |w| (g, *w)));
                all.filter_map(|(g, w)| {
                    let gr = &self.groups[g];
                    let group = GroupRef { key: gr.key, name: gr.name.clone() };
                    let name = self.reg.get(w).map_or_else(String::new, |m| flat(&m.name));
                    let arg = Arg::Tab { group, app: identity::app_of(w)?.key()?, name };
                    Some(Offer { title: named(w), detail: self.label(g), arg, win: Some(w), sign: None })
                })
                .collect()
            }
            Takes::Group => (0..self.groups.len()).map(group).collect(),
            Takes::OtherGroup => {
                let other = |&g: &usize| here.is_some_and(|h| h != g && self.same_space(h, g));
                (0..self.groups.len()).filter(other).map(group).collect()
            }
            Takes::Space => {
                // Where the group is already is no place to move it.
                let not = here.filter(|_| id != Id::SwitchSpace).map_or_else(|| self.here(), |g| self.groups[g].space);
                let all = self.layout.iter().flat_map(Layout::desktops).filter(|d| d.id != not);
                all.map(|d| {
                    let n = self.groups.iter().filter(|g| g.space == d.id).count();
                    let detail = ui_trn!("count.groups", n);
                    let arg = Arg::Space { id: d.id, name: d.name.clone() };
                    Offer { title: self.space_label(d.id), detail, arg, win: None, sign: None }
                })
                .collect()
            }
            Takes::ScreenSpace => self.local_offers(id, ctx.group()),
            Takes::Workspace => {
                let all = profiles::shelf().0.into_iter();
                all.map(|s| Offer {
                    title: s.profile.name,
                    detail: String::new(),
                    arg: Arg::Workspace(s.stem),
                    win: None,
                    sign: None,
                })
                .collect()
            }
            Takes::Application => {
                let Some(g) = here else { return Vec::new() };
                let (mine, others) = self.known_apps(g);
                let offer = |a: crate::model::app_id::App| {
                    Some(Offer {
                        title: shown_name(&a.id.label()),
                        detail: String::new(),
                        arg: Arg::Application(a.id.key()?),
                        win: None,
                        sign: None,
                    })
                };
                mine.into_iter().chain(others).filter_map(offer).collect()
            }
            Takes::Word(all) => {
                let offer = |w: &(&str, &str)| Offer {
                    title: text::text(w.1).into(),
                    detail: String::new(),
                    arg: Arg::Word(w.0.into()),
                    win: None,
                    sign: None,
                };
                all.iter().map(offer).collect()
            }
        }
    }

    /// Space of a group, in a few words, unless it is the present one.
    fn where_is(&self, id: u128) -> String {
        if id == 0 || id == self.here() {
            String::new()
        } else {
            format!(" \u{b7} {}", bidi::name(&self.space_label(id)))
        }
    }

    fn choice_lines(&self, id: Id, ctx: &Context) -> Vec<(Line, String)> {
        let line = |o: Offer| {
            // A tab is this very window, not another one of the same application.
            let window = o.win.filter(|_| id == Id::ActivateTab).and_then(win::Identity::of);
            Line {
                kind: Kind::Command,
                title: o.title,
                detail: o.detail,
                symbol: symbol(id.get().category),
                win: o.win,
                sign: o.sign,
                keys: String::new(),
                goal: window.map_or_else(|| Goal::Run(Call::with(id, o.arg)), Goal::Window),
                why: None,
                pinned: false,
            }
        };
        self.offers(id, ctx).into_iter().map(|o| (line(o), String::new())).collect()
    }

    pub(super) fn on_palette(&mut self, m: u32, w: usize, x: i32, y: i32) -> Option<Menu> {
        let start = Instant::now();
        let p = self.palette.as_mut()?;
        let before = (p.at, p.first);
        let last = p.found.len().saturating_sub(1);
        let mut typed = None;
        match m {
            WM_MOUSEMOVE if mem::replace(&mut p.pointer, win::cursor()) != win::cursor() => {
                p.at = p.row_at(x, y).unwrap_or(p.at);
            }
            WM_LBUTTONUP => {
                p.at = p.row_at(x, y)?;
                return self.accept_palette();
            }
            WM_MOUSEWHEEL => {
                let most = p.found.len().saturating_sub(p.shown);
                let up = (w >> 16) as i16 > 0;
                p.first = if up { p.first.saturating_sub(2) } else { (p.first + 2).min(most) };
            }
            WM_ACTIVATE if w as u32 & 0xffff == WA_INACTIVE => {
                // The user went somewhere else: the keyboard is already there.
                self.palette = None;
                return None;
            }
            WM_CHAR => {
                let c = char::from_u32(w as u32)?;
                typed = search::append(&p.query, c, LONGEST, text::Direction::current());
            }
            WM_KEYDOWN => {
                // SAFETY: call without pointer.
                let ctrl = unsafe { GetKeyState(i32::from(VK_CONTROL)) } < 0;
                match w as u16 {
                    VK_RETURN => return self.accept_palette(),
                    VK_ESCAPE if p.step.is_none() => {
                        self.close_palette();
                        return None;
                    }
                    VK_ESCAPE => return self.step_back(),
                    VK_BACK if p.query.is_empty() && p.step.is_some() => return self.step_back(),
                    VK_BACK if ctrl => typed = Some(String::new()),
                    VK_BACK => typed = search::backspace(&p.query, text::Direction::current()),
                    VK_P if ctrl => return self.pin_line(),
                    VK_DOWN => p.at = if p.at >= last { 0 } else { p.at + 1 },
                    VK_UP => p.at = p.at.checked_sub(1).unwrap_or(last),
                    VK_NEXT => p.at = (p.at + p.shown).min(last),
                    VK_PRIOR => p.at = p.at.saturating_sub(p.shown),
                    VK_HOME => p.at = 0,
                    VK_END => p.at = last,
                    _ => {}
                }
                p.first = crate::model::bar::reveal(p.first, p.shown, p.at);
            }
            _ => {}
        }
        let found = typed.is_some();
        if let Some(q) = typed {
            p.query = q;
            p.look();
        }
        if found || (p.at, p.first) != before {
            p.draw(self.theme, &self.reg);
        }
        if found {
            p.searched_in = start.elapsed().as_secs_f64() * 1000.0;
        }
        None
    }

    /// From the choice of a target back to the commands, as they were.
    fn step_back(&mut self) -> Option<Menu> {
        let p = self.palette.as_ref()?;
        let lines = self.palette_lines(&p.ctx);
        let p = self.palette.as_mut()?;
        p.query = p.step.take().map(|s| s.1).unwrap_or_default();
        p.set_lines(lines);
        p.draw(self.theme, &self.reg);
        None
    }

    /// Pins the command of the line, or not any more.
    fn pin_line(&mut self) -> Option<Menu> {
        let p = self.palette.as_mut()?;
        let at = *p.found.get(p.at)?;
        let line = &mut p.lines[at];
        let id = match &line.goal {
            Goal::Run(Call { id, arg: None }) | Goal::Choose(id) if line.kind == Kind::Command => *id,
            _ => return None,
        };
        line.pinned = !line.pinned;
        self.recent.pin(id, line.pinned);
        p.draw(self.theme, &self.reg);
        self.save_recent();
        None
    }

    /// Does what the line says.
    fn accept_palette(&mut self) -> Option<Menu> {
        let p = self.palette.as_ref()?;
        let line = p.line()?.clone();
        // It stays, with its reason in view.
        if line.why.is_some() {
            return None;
        }
        if let Goal::Choose(id) = line.goal {
            let lines = self.choice_lines(id, &p.ctx);
            let p = self.palette.as_mut()?;
            p.step = Some((id, mem::take(&mut p.query)));
            p.set_lines(lines);
            p.draw(self.theme, &self.reg);
            return None;
        }
        let ctx = p.ctx.clone();
        let command = if line.kind == Kind::Command { p.step.as_ref().map(|s| s.0) } else { None };
        self.close_palette();
        let ran = match line.goal {
            Goal::Window(id) if !id.verified() => Err(tr!("windows.gone").to_owned()),
            Goal::Window(id) => self.go_to_window(id.win),
            Goal::Run(call) => {
                let id = command.or(call.arg.is_none().then_some(call.id));
                let ran = self.run(&call, &ctx, Source::Palette);
                self.remember(id.filter(|_| ran.is_ok()));
                ran
            }
            Goal::Choose(_) => Ok(Outcome::Done),
        };
        self.after(ran)
    }

    /// Keeps the name of a command that ran from the palette, if the user lets it.
    fn remember(&mut self, id: Option<Id>) {
        if let Some(id) = id.filter(|id| self.settings.recent && *id != Id::ForgetRecent) {
            self.recent.ran(id);
            self.save_recent();
        }
    }

    pub(super) fn forget_recent(&mut self) {
        self.recent.forget();
        self.save_recent();
    }

    fn save_recent(&self) {
        let path = state_dir().join(RECENT);
        let text = self.recent.to_text();
        let done =
            if text.is_empty() && path.exists() { fs::remove_file(&path) } else { persist::replace(&path, &text) };
        if let Err(e) = done {
            self.diary.note(&format!("recent commands not written: {e}"));
        }
    }
}

const RECENT: &str = "commands.txt";

/// The commands used before.
pub(super) fn read_recent() -> Recent {
    fs::read_to_string(state_dir().join(RECENT)).map(|t| Recent::parse(&t)).unwrap_or_default()
}
