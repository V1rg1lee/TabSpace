//! Name of a group or of a tab, typed in its bar, of a Space, typed in the navigator, or of a workspace, typed in the manager.
//!
//! The text field is the one of Windows: selection, clipboard, input methods and screen readers work in it.

use super::*;
use crate::model::text::Direction;
use std::cell::Cell;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, FillRect, GetStockObject, HBRUSH, HDC, NULL_BRUSH, SetBkColor, SetTextColor,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ES_AUTOHSCROLL, ES_RIGHT, GetClientRect, GetWindowTextW, SendMessageW, WM_CTLCOLOREDIT, WM_SETFONT, WS_CHILD,
    WS_EX_RTLREADING, WS_EX_TOPMOST, WS_VISIBLE,
};

const WIDTH: i32 = 180;

/// Left edge of a native edit over a logical component. Keep the existing LTR anchor.
pub(super) fn field_left(bounds: Rect, pad: i32, dpi: u32, dir: Direction) -> i32 {
    match dir {
        Direction::Ltr => bounds.l + pad,
        Direction::Rtl => bounds.r - pad - scale(WIDTH, dpi),
    }
}

#[test]
fn edit_starts_at_the_padded_reading_edge() {
    let r = Rect::new(-601, 0, -201, 40);
    for dpi in [96, 120, 144, 192] {
        let pad = scale(8, dpi);
        assert_eq!(field_left(r, pad, dpi, Direction::Ltr), r.l + pad);
        assert_eq!(field_left(r, pad, dpi, Direction::Rtl) + scale(WIDTH, dpi), r.r - pad);
    }
}
/// EM_SETSEL and EM_LIMITTEXT.
const SELECT: u32 = 0x00b1;
const LIMIT: u32 = 0x00c5;

/// Colors of the open field: text, background, border.
#[derive(Debug, Clone, Copy)]
struct Paint {
    text: u32,
    back: u32,
    brush: HBRUSH,
    border: HBRUSH,
}

thread_local! {
    static PAINT: Cell<Option<Paint>> = const { Cell::new(None) };
    static FIELD: Cell<HWND> = const { Cell::new(ptr::null_mut()) };
}

/// What gets the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Named {
    Group(u32),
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
    _font: Canvas,
}

impl Rename {
    pub(super) fn has_keyboard(&self) -> bool {
        win::foreground() == self.frame
    }
}

impl Drop for Rename {
    fn drop(&mut self) {
        FIELD.set(ptr::null_mut());
        // SAFETY: window and brushes created by `rename`, freed only once, the window first.
        unsafe {
            DestroyWindow(self.frame.hwnd());
            if let Some(p) = PAINT.take() {
                DeleteObject(p.brush);
                DeleteObject(p.border);
            }
        }
    }
}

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
                FillRect(w as HDC, &r, p.border);
                let inner = RECT { left: 1, top: 1, right: r.right - 1, bottom: r.bottom - 1 };
                FillRect(w as HDC, &inner, p.brush);
                1
            }
            (WM_ERASEBKGND, None) => GetStockObject(NULL_BRUSH) as LRESULT & 1,
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

/// What a key pressed in the field decides: keep the name (Enter, Tab), or not (Escape).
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
        let gr = &self.groups[g];
        let Some(bar) = gr.bar.rect().filter(|_| gr.bar_shown) else { return };
        let (strip, dpi) = gr.strip();
        let first = gr.layout().name.unwrap_or(Rect { b: strip.b.min(strip.t + scale(36, dpi)), ..strip });
        let at = (bar.l + field_left(strip, scale(6, dpi), dpi, Direction::current()), bar.t + (first.t + first.b) / 2);
        self.open_field(Named::Group(gr.id), at, dpi, &gr.name.clone());
    }

    /// Opens the field over a tab.
    pub(super) fn rename_tab(&mut self, w: Win) {
        let Some(g) = self.group_of(w).filter(|&g| self.groups[g].bar_shown) else { return };
        self.unselect();
        self.unfold(g);
        let gr = &self.groups[g];
        let (Some(bar), Some(i), Some(m)) = (gr.bar.rect(), gr.tabs.position(w), self.reg.get(w)) else { return };
        let ((strip, dpi), text) = (gr.strip(), m.called().to_owned());
        // Scrolled away, it is renamed at the start of the bar.
        let r = gr.layout().tab(i).unwrap_or(Rect { b: strip.b.min(strip.t + scale(36, dpi)), ..strip });
        self.open_field(
            Named::Tab(w),
            (bar.l + field_left(r, 0, dpi, Direction::current()), bar.t + (r.t + r.b) / 2),
            dpi,
            &text,
        );
    }

    /// Opens the field on this text. `at`: middle of its left side.
    pub(super) fn open_field(&mut self, of: Named, at: (i32, i32), dpi: u32, text: &str) {
        self.end_rename(false);
        let (s, th) = (|v| scale(v, dpi), self.theme);
        let swap = |c: u32| (c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff);
        // SAFETY: calls without pointer.
        let (brush, border) = unsafe { (CreateSolidBrush(swap(th.tab)), CreateSolidBrush(swap(th.accent))) };
        PAINT.set(Some(Paint { text: swap(th.text), back: swap(th.tab), brush, border }));
        let frame = create_window("TabSpaceRename", WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
        let h = s(26);
        let (l, t) = (at.0, at.1 - h / 2);
        let rtl = Direction::current() == Direction::Rtl;
        let mut bounds = Rect::new(l, t, l + s(WIDTH), t + h);
        if rtl {
            let work = Monitor::at_point(bounds.r - 1, at.1).work;
            bounds = crate::model::geom::bring_into(bounds, work);
        }
        frame.place_own(bounds, ZOrder::Keep);
        let font = Canvas::new(1, 1, dpi);
        let style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32 | if rtl { ES_RIGHT as u32 } else { 0 };
        let (class, text) = (wide("EDIT"), wide(text));
        // SAFETY: strings alive during the calls, windows of this thread.
        let field = unsafe {
            let field = CreateWindowExW(
                if rtl { WS_EX_RTLREADING } else { 0 },
                class.as_ptr(),
                text.as_ptr(),
                style,
                s(8),
                s(5),
                bounds.w() - s(16),
                h - s(9),
                frame.hwnd(),
                ptr::null_mut(),
                GetModuleHandleW(ptr::null()),
                ptr::null(),
            );
            SendMessageW(field, WM_SETFONT, font.font(Face::Strong) as usize, 0);
            SendMessageW(field, LIMIT, 40, 0);
            SendMessageW(field, SELECT, 0, -1);
            ShowWindow(frame.hwnd(), SW_SHOWNOACTIVATE);
            Win::from_hwnd(field)
        };
        FIELD.set(field.hwnd());
        frame.activate();
        // SAFETY: window of this thread.
        unsafe { SetFocus(field.hwnd()) };
        self.rename = Some(Rename { of, frame, field, _font: font });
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
                if keep {
                    self.set_name(g, &name);
                }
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
