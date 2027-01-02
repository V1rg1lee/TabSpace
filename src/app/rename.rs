//! Name of a group or of a tab, typed in its bar, of a Space, typed in the navigator, or of a workspace, typed in the manager.
//!
//! The text field is the one of Windows: selection, clipboard, input methods and screen readers work in it.

use super::*;
use crate::model::text::Direction;
use std::cell::Cell;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    CreateRoundRectRgn, CreateSolidBrush, DeleteObject, FillRect, HBRUSH, HDC, SetBkColor, SetTextColor, SetWindowRgn,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ES_AUTOHSCROLL, ES_CENTER, ES_RIGHT, GetClientRect, GetWindowTextW, MoveWindow, SendMessageW, WM_COMMAND,
    WM_CTLCOLOREDIT, WM_SETFONT, WS_CHILD, WS_EX_RTLREADING, WS_EX_TOPMOST, WS_VISIBLE,
};

/// Physical screen bounds of the label. Only standalone commands need their own surface.
#[derive(Clone, Copy, Debug)]
pub(super) struct Label {
    pub bounds: Rect,
    pub back: u32,
    pub ink: u32,
    pub face: Face,
    pub centered: bool,
    pub standalone: bool,
}

impl Label {
    pub fn new(bounds: Rect, back: u32, ink: u32) -> Self {
        Self { bounds, back, ink, face: Face::Strong, centered: false, standalone: false }
    }

    fn fit(self, dpi: u32, work: Rect) -> Rect {
        let r = self.bounds;
        let h = r.h().clamp(scale(18, dpi), scale(if self.standalone { 36 } else { 28 }, dpi));
        let top = r.t + (r.h() - h) / 2;
        bring_into(Rect::new(r.l, top, r.r.max(r.l + 1), top + h), work)
    }
}

fn reserved_width(strip: Rect, dpi: u32, picture: bool, measured: i32) -> i32 {
    // Match Group::name_width, including its limit. Leave room for an empty caret.
    (measured.max(scale(6, dpi)) + scale(20, dpi) + if picture { scale(20, dpi) } else { 0 }).min(strip.w() / 4)
}

fn group_slot(gr: &Group, theme: Theme) -> Option<Label> {
    let bar = gr.bar.rect()?;
    let (strip, dpi) = gr.strip();
    let cell = bar::bar_cell(gr.layout().name?, gr.stance, dpi);
    let room = bar::group_label(cell, gr.look.picture.is_some(), dpi, Direction::current());
    let ink = gr.look.tint.map_or(theme.text, |t| theme.name_ink(t));
    let mut bounds = room;
    if room.w() < scale(8, dpi) || strip.w() < scale(60, dpi) {
        bounds = cell;
    }
    Some(Label::new(bounds.offset(bar.l, bar.t), theme.bar, ink))
}

#[test]
fn edit_starts_at_the_padded_reading_edge() {
    let r = Rect::new(-601, 0, -201, 40);
    for dpi in [96, 120, 144, 192] {
        for picture in [false, true] {
            let pad = scale(10, dpi) + if picture { scale(20, dpi) } else { 0 };
            let a = bar::group_label(r, picture, dpi, Direction::Ltr);
            let b = bar::group_label(r, picture, dpi, Direction::Rtl);
            assert_eq!(a.l, r.l + pad);
            assert_eq!(b.r, r.r - pad);
            assert_eq!(Direction::Rtl.place(r, a), b);
        }
    }
}

#[test]
fn typing_reflows_tabs_from_the_reading_edge_and_caps_long_names() {
    use crate::model::bar::Contents;
    for dpi in [96, 120, 144, 192] {
        let s = |n| scale(n, dpi);
        let strip = Rect::new(-s(940), 0, -s(100), s(36));
        for dir in [Direction::Ltr, Direction::Rtl] {
            let layout = |pixels| {
                let w = reserved_width(strip, dpi, true, s(pixels));
                let parts = Contents {
                    count: 3,
                    pinned: 0,
                    active: 0,
                    first: 0,
                    name: Some(w),
                    vertical: false,
                    size: BarSize::Normal,
                    pieces: &[],
                    heads: &[],
                }
                .layout_for(strip, dpi, dir);
                let name = bar::group_label(parts.name.unwrap(), true, dpi, dir);
                let first = parts.tab(0).unwrap();
                assert!(name.r <= first.l || name.l >= first.r);
                (name, first)
            };
            let (empty, a) = layout(0);
            let (typed, b) = layout(100);
            assert!(empty.w() > 0 && typed.w() > empty.w());
            assert_eq!(dir.start(empty), dir.start(typed));
            let growth = typed.w() - empty.w();
            assert_eq!(dir.start(b) - dir.start(a), if dir == Direction::Rtl { -growth } else { growth });
            assert_eq!(layout(500), layout(900));
            assert!(layout(900).0.w() <= strip.w() / 4);
        }
    }
}

#[test]
fn edit_in_a_compact_bar_stays_inside_its_tab_on_each_side() {
    for dpi in [96, 120, 144, 192] {
        let s = |n| scale(n, dpi);
        for side in [Side::Top, Side::Bottom, Side::Left, Side::Right] {
            for w in [40, 110, 220] {
                let tab = Rect::new(-s(w), s(50), 0, s(78));
                let cell = bar::bar_cell(tab, Stance { side, size: BarSize::Compact, ..Default::default() }, dpi);
                for dir in [Direction::Ltr, Direction::Rtl] {
                    let room = bar::tab_label(cell, tab, dpi, dir, true);
                    let edit = Label::new(room, 0, 0).fit(dpi, tab);
                    assert!(cell.covers(edit) && edit.w() > 0);
                    if w > 40 {
                        assert!(edit.w() <= cell.w() - s(60));
                    }
                }
            }
        }
    }
}

/// EM_SETSEL and EM_LIMITTEXT.
const SELECT: u32 = 0x00b1;
const LIMIT: u32 = 0x00c5;

/// Colors of the open field: text and background.
#[derive(Debug, Clone, Copy)]
struct Paint {
    text: u32,
    back: u32,
    brush: HBRUSH,
}

thread_local! {
    static PAINT: Cell<Option<Paint>> = const { Cell::new(None) };
    static FIELD: Cell<HWND> = const { Cell::new(ptr::null_mut()) };
}

/// What gets the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Named {
    Group(u32),
    /// Stack of a group, by their numbers.
    Stack(u32, u32),
    Tab(Win),
    Space(u128),
    /// Space of a screen.
    Local(u32),
    /// What the workspace manager asked for.
    Workspace,
}

/// Open field, closed with its value.
#[derive(Debug)]
pub(super) struct Rename {
    of: Named,
    frame: Win,
    field: Win,
    /// Holds the font of the field.
    font: Canvas,
    // Keep the navigator visible behind the field while it has the keyboard.
    pub(super) navigator: Option<Navigator>,
}

impl Rename {
    pub(super) fn has_keyboard(&self) -> bool {
        win::foreground() == self.frame
    }
}

impl Drop for Rename {
    fn drop(&mut self) {
        FIELD.set(ptr::null_mut());
        // SAFETY: window and brush created by `rename`, freed only once, the window first.
        unsafe {
            DestroyWindow(self.frame.hwnd());
            if let Some(p) = PAINT.take() {
                DeleteObject(p.brush);
            }
        }
    }
}

/// # Safety
/// Called by Windows only, with the parameters of a message for a window of this class.
pub(super) unsafe extern "system" fn frame_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: contexts and arguments come from Windows; the brushes live as long as the window.
    unsafe {
        match (m, PAINT.get()) {
            (WM_CTLCOLOREDIT, Some(p)) => {
                SetTextColor(w as HDC, p.text);
                SetBkColor(w as HDC, p.back);
                p.brush as LRESULT
            }
            (WM_ERASEBKGND, Some(p)) => {
                let mut r = RECT::default();
                GetClientRect(h, &mut r);
                FillRect(w as HDC, &r, p.brush);
                1
            }
            // EN_CHANGE comes after native typing, paste, cut, deletion and undo.
            (WM_COMMAND, _) if w >> 16 == 0x0300 && l != 0 && l as HWND == FIELD.get() => {
                dispatch(Event::NameChanged(Win::from_hwnd(l as HWND)));
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

/// What a key pressed in the field decides: keep the name (Enter), or not (Escape).
pub(super) fn verdict(m: &MSG) -> Option<bool> {
    if m.message != WM_KEYDOWN || m.hwnd.is_null() || m.hwnd != FIELD.get() {
        return None;
    }
    match m.wParam as u16 {
        VK_RETURN => Some(true),
        VK_ESCAPE => Some(false),
        _ => None,
    }
}

impl App {
    /// Opens the field over the name of a group.
    pub(super) fn rename(&mut self, g: usize) {
        self.unselect();
        self.unfold(g);
        self.end_rename(false);
        let gr = &self.groups[g];
        if !gr.bar_shown || gr.bar.rect().is_none() {
            return;
        }
        let (strip, dpi) = gr.strip();
        let Some(c) = &gr.canvas else { return };
        let (id, name) = (gr.id, gr.name.clone());
        let w = reserved_width(strip, dpi, gr.look.picture.is_some(), c.measure(&bidi::name(&name), Face::Strong));
        self.groups[g].editing_width = Some(w);
        self.render(g);
        if let Some(label) = group_slot(&self.groups[g], self.bar_theme(g)) {
            self.open_field(Named::Group(id), label, dpi, &name);
        }
        if self.rename.is_none() {
            self.groups[g].editing_width = None;
            self.render(g);
        }
    }

    /// Reflow the strip without changing the saved name or the native selection.
    pub(super) fn fit_group_name(&mut self, field: Win) {
        let Some(edit) = self.rename.as_ref().filter(|e| e.field == field) else { return };
        let Named::Group(id) = edit.of else { return };
        let Some(g) = self.index(id) else { return };
        let gr = &self.groups[g];
        if gr.editing_width.is_none() || gr.stance.side.vertical() {
            return;
        }
        let (strip, dpi) = gr.strip();
        let mut buf = [0u16; 64];
        // SAFETY: the field is still owned by this editor and the length is in UTF-16 units.
        let n = unsafe { GetWindowTextW(field.hwnd(), buf.as_mut_ptr(), buf.len() as i32) };
        let text = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        let measured = edit.font.measure(&bidi::name(&text), Face::Strong);
        let w = reserved_width(strip, dpi, gr.look.picture.is_some(), measured);
        if gr.editing_width == Some(w) {
            return;
        }
        let frame = edit.frame;
        let line = edit.font.line_height(Face::Strong);
        self.groups[g].editing_width = Some(w);
        self.render(g);
        if let Some(label) = group_slot(&self.groups[g], self.bar_theme(g)) {
            let r = label.fit(dpi, Monitor::at_rect(label.bounds).work);
            frame.place_own(r, ZOrder::Keep);
            // SAFETY: resize our child without replacing its text, caret or IME context.
            unsafe {
                MoveWindow(field.hwnd(), 0, (r.h() - line) / 2, r.w(), line, 1);
                // EM_SCROLLCARET after widening a field that had already scrolled.
                SendMessageW(field.hwnd(), 0x00b7, 0, 0);
            }
        }
    }

    /// Opens the field over a tab.
    pub(super) fn rename_tab(&mut self, w: Win) {
        let Some(g) = self.group_of(w).filter(|&g| self.groups[g].bar_shown) else { return };
        self.unselect();
        self.unfold(g);
        self.end_rename(false);
        let gr = &mut self.groups[g];
        let Some(index) = gr.tabs.position(w) else { return };
        let layout = gr.layout();
        if layout.tab(index).is_none() && index >= layout.fixed && layout.scrolled() > 0 && gr.tabs.stacks().is_empty()
        {
            gr.first = crate::model::bar::reveal(gr.first, layout.scrolled(), index - layout.fixed);
        }
        gr.hover = None;
        self.render(g);
        let gr = &self.groups[g];
        let (Some(bar), Some(i), Some(m)) = (gr.bar.rect(), gr.tabs.position(w), self.reg.get(w)) else { return };
        let (dpi, text) = (gr.strip().1, m.called().to_owned());
        let Some(r) = gr.layout().tab(i) else { return };
        let s = |n| scale(n, dpi);
        let cell = bar::bar_cell(r, gr.stance, dpi);
        let active = gr.tabs.active_index() == i;
        let seen = gr.split.is_some() && gr.shows(w);
        let th = self.bar_theme(g);
        let back = if active {
            th.tab
        } else if seen {
            gfx::mix(th.bar, th.tab, 130)
        } else {
            th.bar
        };
        let dir = Direction::current();
        let cross = gr.tabs.is_pinned(w)
            || (r.w() > s(80) && active && self.settings.close_button == crate::model::settings::CloseButton::Active);
        let room = bar::tab_label(cell, r, dpi, dir, cross);
        let bounds = room.offset(bar.l, bar.t);
        let mut label = Label::new(bounds, back, if active || seen { th.text } else { th.dim });
        if m.name.is_empty() {
            label.face = Face::Text;
        }
        self.open_field(Named::Tab(w), label, dpi, &text);
    }

    pub(super) fn open_field(&mut self, of: Named, label: Label, dpi: u32, text: &str) {
        self.end_rename(false);
        let s = |v| scale(v, dpi);
        let swap = |c: u32| (c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff);
        let back = swap(label.back);
        // SAFETY: call without pointer.
        let brush = unsafe { CreateSolidBrush(back) };
        PAINT.set(Some(Paint { text: swap(label.ink), back, brush }));
        let frame = create_window("TabSpaceRename", WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        let rtl = Direction::current() == Direction::Rtl;
        let bounds = label.fit(dpi, Monitor::at_rect(label.bounds).work);
        frame.place_own(bounds, ZOrder::Keep);
        let font = Canvas::new(1, 1, dpi);
        let line = font.line_height(label.face).min(bounds.h());
        let inset = if label.standalone { s(12) } else { 0 };
        let align = if label.centered {
            ES_CENTER
        } else if rtl {
            ES_RIGHT
        } else {
            0
        };
        let style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32 | align as u32;
        let (class, text) = (wide("EDIT"), wide(text));
        // SAFETY: strings alive during the calls, windows of this thread.
        let field = unsafe {
            if label.standalone {
                let region = CreateRoundRectRgn(0, 0, bounds.w() + 1, bounds.h() + 1, s(16), s(16));
                if !region.is_null() && SetWindowRgn(frame.hwnd(), region, 0) == 0 {
                    DeleteObject(region);
                }
            }
            let field = CreateWindowExW(
                if rtl { WS_EX_RTLREADING } else { 0 },
                class.as_ptr(),
                text.as_ptr(),
                style,
                inset,
                (bounds.h() - line) / 2,
                (bounds.w() - 2 * inset).max(1),
                line,
                frame.hwnd(),
                ptr::null_mut(),
                GetModuleHandleW(ptr::null()),
                ptr::null(),
            );
            if field.is_null() {
                DestroyWindow(frame.hwnd());
                PAINT.take();
                DeleteObject(brush);
                return;
            }
            SendMessageW(field, WM_SETFONT, font.font(label.face) as usize, 0);
            // EM_SETMARGINS: both edges coincide with the drawn label.
            SendMessageW(field, 0x00d3, 3, 0);
            SendMessageW(field, LIMIT, 40, 0);
            SendMessageW(field, SELECT, 0, -1);
            ShowWindow(frame.hwnd(), SW_SHOWNOACTIVATE);
            Win::from_hwnd(field)
        };
        FIELD.set(field.hwnd());
        frame.activate();
        // SAFETY: window of this thread.
        unsafe { SetFocus(field.hwnd()) };
        self.rename = Some(Rename { of, frame, field, font, navigator: None });
    }

    /// Closes the field, if it is open, and gives the keyboard back to the application.
    pub(super) fn end_rename(&mut self, keep: bool) {
        let Some(r) = self.rename.take() else { return };
        let mut text = [0u16; 64];
        // SAFETY: the length given is that of the buffer.
        let n = unsafe { GetWindowTextW(r.field.hwnd(), text.as_mut_ptr(), text.len() as i32) };
        let had_keyboard = r.has_keyboard();
        let (of, name) = (r.of, String::from_utf16_lossy(&text[..n.max(0) as usize]));
        drop(r);
        match of {
            Named::Group(gid) => {
                let Some(g) = self.index(gid) else { return };
                let editing = self.groups[g].editing_width.take().is_some();
                if keep {
                    self.set_name(g, &name);
                } else if editing {
                    self.render(g);
                }
                if had_keyboard && self.overview.is_none() {
                    self.groups[g].tabs.active().activate();
                }
            }
            Named::Stack(gid, id) => {
                let Some(g) = self.index(gid) else { return };
                self.groups[g].editing_stack = None;
                if keep {
                    self.name_stack(g, id, &name);
                }
                self.render(g);
                if had_keyboard && self.overview.is_none() {
                    self.groups[g].tabs.active().activate();
                }
            }
            Named::Tab(w) => {
                if keep {
                    self.name_tab(w, &name);
                }
                if let Some(g) = self.group_of(w).filter(|_| had_keyboard && self.overview.is_none()) {
                    self.groups[g].tabs.active().activate();
                }
            }
            Named::Space(id) if keep => {
                let name = session::clean_name(&name);
                let same = self.layout.iter().flat_map(Layout::desktops).any(|d| d.id == id && d.name == name);
                if !same {
                    self.ask(move || space::Reply::Renamed(Helper::rename(id, &name)));
                }
            }
            Named::Space(_) => {}
            Named::Local(id) => {
                if keep {
                    self.name_local(id, &name);
                }
                if had_keyboard && self.overview.is_none() {
                    self.refocus();
                }
            }
            Named::Workspace => return self.workspace_named(&name, keep),
        }
        self.back_to_overview(had_keyboard);
    }

    /// Gives a tab a name of its own. Empty, or the title itself: the tab shows the title of its window again.
    pub(super) fn name_tab(&mut self, w: Win, name: &str) {
        let Some(m) = self.reg.get(w) else { return };
        let mut marks = m.marks();
        marks.name = session::clean_name(name);
        if marks.name == session::clean_name(&m.title) {
            marks.name.clear();
        }
        if self.reg.mark(w, &marks) {
            if let Some(g) = self.group_of(w) {
                self.render(g);
            }
            self.save_session();
        }
    }

    pub(super) fn set_name(&mut self, g: usize, name: &str) {
        self.groups[g].name = session::clean_name(name);
        self.render(g);
        self.save_session();
    }
}
