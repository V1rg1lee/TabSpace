//! A few words beside a group or near the clock, said once: what to do with the first group, why groups came back at
//! startup. The [tour](super::tour) speaks in the same way.

use super::*;
use crate::model::text;
use crate::platform::gfx::mix;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::Shell::{NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect};
use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowTextW, WS_EX_TOPMOST};

const WIDTH: i32 = 340;
const PAD: i32 = 16;
const LINE: i32 = 19;
const BUTTON: i32 = 30;
/// Time to read it. Nothing else on the screen waits for an answer.
const SHOWN_MS: u32 = 45_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Answer {
    Understood,
    /// Takes back what TabSpace did by itself.
    DissolveAll,
    MakeGroup,
    Tour,
    /// The next tip of the tour.
    Next,
    /// Does what the tip of the tour is about.
    Show,
    /// The end of the tour.
    Stop,
}

/// What a tip says.
#[derive(Debug, Default)]
pub(super) struct Words {
    /// Name of the tip, for the tests and to know it again.
    pub topic: String,
    /// The group it is about. 0: none, it is said near the clock.
    pub gid: u32,
    /// Small line above the title.
    pub over: Option<String>,
    pub title: String,
    pub says: Vec<String>,
}

/// They would cover what the scenarios click: a test that wants them says so.
pub(super) fn wanted() -> bool {
    !isolation::is_test() || std::env::var_os("TABSPACE_TIPS").is_some()
}

/// Shown tip, removed from the screen with its value.
#[derive(Debug)]
pub(super) struct Bubble {
    pub win: Win,
    topic: String,
    gid: u32,
    over: Option<String>,
    title: String,
    /// Each one with its distance from the top.
    lines: Vec<(i32, String)>,
    buttons: Vec<(Answer, String, Rect)>,
    hot: Option<usize>,
    pressed: Option<usize>,
    canvas: Canvas,
}

impl Drop for Bubble {
    fn drop(&mut self) {
        // SAFETY: window created by `new`, destroyed only once.
        unsafe { DestroyWindow(self.win.hwnd()) };
    }
}

impl Bubble {
    fn new(words: &Words, dpi: u32, answers: &[(Answer, &str)]) -> Self {
        let Words { topic, gid, over, title, says } = words;
        let s = |v| scale(v, dpi);
        let (w, pad) = (s(WIDTH), s(PAD));
        let ruler = Canvas::new(1, 1, dpi);
        let mut y = pad + over.as_ref().map_or(0, |_| s(LINE)) + s(LINE) + s(6);
        let mut lines = Vec::new();
        for what in says {
            for l in manager::lines_of(what, |t| ruler.measure(t, Face::Text) <= w - 2 * pad) {
                lines.push((y, l));
                y += s(LINE);
            }
            y += s(6);
        }
        y += s(4);
        let mut r = w - pad;
        let mut buttons = Vec::new();
        for &(answer, label) in answers {
            let wide = (ruler.measure(label, Face::Text) + s(28)).min(w - 2 * pad);
            // Long words, in some languages: on the next line.
            if r < w - pad && r - wide < pad {
                r = w - pad;
                y += s(BUTTON) + s(8);
            }
            let at = Rect::new(r - wide, y, r, y + s(BUTTON));
            buttons.push((answer, label.to_owned(), text::Direction::current().place(Rect::new(0, 0, w, 0), at)));
            r -= wide + s(8);
        }
        let canvas = Canvas::new(w, y + s(BUTTON) + pad, dpi);
        let win = create_window("TabSpaceTip", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE);
        // Screen readers cannot read a drawing.
        let spoken = format!("{} {title} {}", over.as_deref().unwrap_or_default(), says.join(" "));
        // SAFETY: zero-terminated text, window of this thread.
        unsafe { SetWindowTextW(win.hwnd(), super::wide(spoken.trim_start()).as_ptr()) };
        let (topic, over, title) = (topic.clone(), over.clone(), title.clone());
        Self { win, topic, gid: *gid, over, title, lines, buttons, hot: None, pressed: None, canvas }
    }

    pub(super) fn is_about(&self, topic: &str, gid: u32) -> bool {
        self.topic == topic && self.gid == gid
    }

    fn draw(&mut self, th: Theme) {
        let c = &mut self.canvas;
        let (dpi, all) = (c.dpi, Rect::new(0, 0, c.w, c.h));
        let s = |v| scale(v, dpi);
        let inside = Rect::new(1, 1, all.r - 1, all.b - 1);
        let (pad, round) = (s(PAD), s(8));
        c.fill(all, 0, 0, th.accent);
        c.fill(inside, round, round, th.tab);
        let line = |y| Rect::new(pad, y, all.r - pad, y + s(LINE));
        let mut top = pad;
        if let Some(over) = &self.over {
            c.text(over, line(top), Face::Text, Align::Start, th.dim);
            top += s(LINE);
        }
        c.text(&self.title, line(top), Face::Strong, Align::Start, th.text);
        for (y, l) in &self.lines {
            c.text(l, line(*y), Face::Text, Align::Start, th.text);
        }
        for (i, (_, label, r)) in self.buttons.iter().enumerate() {
            let main = i == 0;
            let (back, ink) = if main { (th.accent, th.on_accent) } else { (th.hover, th.text) };
            let back = if self.hot == Some(i) { mix(back, ink, 30) } else { back };
            c.fill(*r, s(5), s(5), back);
            c.text(label, *r, Face::Text, Align::ReadingCenter, ink);
        }
        c.present(self.win, None, all, round, round);
    }

    /// Beside the bar, on the side of the windows.
    fn place(&self, strip: Rect, side: Side) {
        let (w, h, gap) = (self.canvas.w, self.canvas.h, scale(10, self.canvas.dpi));
        let start = if text::Direction::current() == text::Direction::Rtl { strip.r - gap - w } else { strip.l + gap };
        let (x, y) = match side {
            Side::Top => (start, strip.b + gap),
            Side::Bottom => (start, strip.t - gap - h),
            Side::Left => (strip.r + gap, strip.t + gap),
            Side::Right => (strip.l - gap - w, strip.t + gap),
        };
        let r = bring_into(Rect::new(x, y, x + w, y + h), Monitor::at_rect(strip).work);
        self.win.place_own(r, ZOrder::Front);
    }

    /// Near the clock, where the icon is.
    fn place_near(&self, icon: Option<Rect>) {
        let (w, h, gap) = (self.canvas.w, self.canvas.h, scale(12, self.canvas.dpi));
        let work = Monitor::at_rect(icon.unwrap_or(Rect::new(0, 0, 1, 1))).work;
        let inside = Rect::new(work.l + gap, work.t + gap, work.r - gap, work.b - gap);
        let (x, y) = icon.map_or((work.r, work.b), |i| ((i.l + i.r - w) / 2, (i.t + i.b - h) / 2));
        self.win.place_own(bring_into(Rect::new(x, y, x + w, y + h), inside), ZOrder::Front);
    }

    pub(super) fn dump(&self, out: &mut String) {
        let at = self.win.rect().unwrap_or_default();
        for (answer, _, r) in &self.buttons {
            let r = r.offset(at.l, at.t);
            let _ = writeln!(out, "tip {} {} {answer:?} {},{},{},{}", self.win.0, self.topic, r.l, r.t, r.r, r.b);
        }
    }
}

impl App {
    /// Says something beside the last group, unless it was said before.
    pub(super) fn tell(&mut self, tip: Tip) {
        if !wanted() || self.settings.has_seen(tip) || self.overview.is_some() || self.tour.is_some() {
            return;
        }
        let Some(g) = (0..self.groups.len()).rev().find(|&g| self.groups[g].bar_shown) else { return };
        let gid = self.groups[g].id;
        let understood = (Answer::Understood, tr!("tips.understood"));
        let (title, says, answers) = match tip {
            Tip::Windows | Tip::Welcome => return,
            Tip::Group => (
                tr!("tips.group.title").into(),
                vec![tr!("tips.group.detach"), tr!("tips.group.menu"), tr!("tips.group.maximize")],
                vec![understood],
            ),
            Tip::Restored => (
                ui_trn!("tips.restored.title", self.groups.len()),
                vec![tr!("tips.restored.why"), tr!("tips.restored.settings")],
                vec![understood, (Answer::DissolveAll, tr!("tips.restored.undo"))],
            ),
        };
        let says = says.into_iter().map(str::to_owned).collect();
        self.say_beside(g, &Words { topic: format!("{tip:?}"), gid, over: None, title, says }, &answers);
        self.settings.see(tip);
        self.save_settings();
    }

    pub(super) fn say_beside(&mut self, g: usize, words: &Words, answers: &[(Answer, &str)]) {
        self.tip = Some(Bubble::new(words, self.groups[g].monitor().dpi, answers));
        self.draw_tip();
        self.follow_tip(g);
        self.show_tip();
    }

    pub(super) fn say_near_clock(&mut self, words: &Words, answers: &[(Answer, &str)]) {
        let at = self.icon_place().unwrap_or(Rect::new(0, 0, 1, 1));
        self.tip = Some(Bubble::new(words, Monitor::at_rect(at).dpi, answers));
        self.draw_tip();
        self.mind_clock_tip();
        self.show_tip();
    }

    /// The screens changed: the corner of the clock is elsewhere.
    pub(super) fn mind_clock_tip(&self) {
        if let Some(t) = self.tip.as_ref().filter(|t| t.gid == 0) {
            t.place_near(self.icon_place());
        }
    }

    fn icon_place(&self) -> Option<Rect> {
        let id = NOTIFYICONIDENTIFIER {
            cbSize: mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: self.control.hwnd(),
            uID: 1,
            ..Default::default()
        };
        let mut r = RECT::default();
        // SAFETY: complete structure, `r` is valid for writing.
        let found = unsafe { Shell_NotifyIconGetRect(&id, &mut r) } == 0;
        found.then(|| Rect::new(r.left, r.top, r.right, r.bottom))
    }

    fn show_tip(&mut self) {
        if let Some(t) = &self.tip {
            // SAFETY: window of this thread.
            unsafe { ShowWindow(t.win.hwnd(), SW_SHOWNOACTIVATE) };
        }
        self.arm_shared(Shared::Tip, SHOWN_MS);
    }

    fn draw_tip(&mut self) {
        let theme = self.theme;
        if let Some(t) = &mut self.tip {
            t.draw(theme);
        }
    }

    /// The bar of group `g` moved: what is said about it goes along.
    pub(super) fn follow_tip(&self, g: usize) {
        let gr = &self.groups[g];
        if let Some(t) = self.tip.as_ref().filter(|t| t.gid == gr.id)
            && let Some(bar) = gr.bar.rect()
        {
            t.place(gr.strip().0.offset(bar.l, bar.t), gr.stance.side);
        }
    }

    /// Nothing is said about a group that is not on the screen.
    pub(super) fn mind_tip(&mut self) {
        let groups = &self.groups;
        if self.tip.take_if(|t| t.gid != 0 && !groups.iter().any(|g| g.id == t.gid && g.bar_shown)).is_some() {
            self.diary.note("tip removed with its group");
        }
    }

    pub(super) fn on_tip(&mut self, m: u32, x: i32, y: i32) -> Option<Menu> {
        let t = self.tip.as_mut()?;
        let hit = t.buttons.iter().position(|b| b.2.contains(x, y));
        match m {
            WM_MOUSEMOVE | WM_MOUSELEAVE => {
                let hot = if m == WM_MOUSELEAVE { None } else { hit };
                if m == WM_MOUSEMOVE {
                    bar::track_leave(t.win);
                }
                if t.hot != hot {
                    t.hot = hot;
                    self.draw_tip();
                }
            }
            WM_LBUTTONDOWN => t.pressed = hit,
            WM_LBUTTONUP => {
                let i = hit.filter(|_| hit == t.pressed.take())?;
                let answer = t.buttons[i].0;
                if self.tour.is_some() {
                    return self.answer_tour(answer);
                }
                self.tip = None;
                match answer {
                    Answer::DissolveAll => self.dissolve_all(),
                    Answer::Tour => self.start_tour(),
                    Answer::MakeGroup => {
                        let ran = self.run(&Id::NewGroup.into(), &self.context(), run::Source::Menu);
                        return self.after(ran);
                    }
                    Answer::Understood | Answer::Next | Answer::Show | Answer::Stop => {}
                }
            }
            _ => {}
        }
        None
    }
}
