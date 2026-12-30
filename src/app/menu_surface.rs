//! Popup rows use the same canvas and typography as the settings window.
//! Windows owns tracking, dismissal, submenu placement and keyboard navigation.
use super::*;
use crate::model::text::Direction;
use menu::{Choice, Item};
use windows_sys::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, HBRUSH};
use windows_sys::Win32::UI::{
    Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU},
    WindowsAndMessaging::{
        HMENU, MENUINFO, MENUITEMINFOW, MFT_OWNERDRAW, MIIM_DATA, MIIM_FTYPE, MIM_BACKGROUND, SetMenuInfo,
        SetMenuItemInfoW, WM_DRAWITEM, WM_MEASUREITEM,
    },
};

fn parts(label: &str) -> (String, String) {
    let (title, keys) = label.split_once('\t').unwrap_or((label, ""));
    (title.replace("&&", "&"), keys.to_owned())
}

// The tray can have over 25 actions. Keep the final commands within reach
// on short displays, allowing Windows to scroll if even compact rows do not fit.
fn fit_height(dpi: u32, available: Option<i32>, rows: i32, lines: i32) -> i32 {
    let s = |v| scale(v, dpi);
    let Some(h) = available else { return s(34) };
    ((h - s(20) - lines * s(9)) / rows.max(1)).clamp(s(24), s(34))
}

#[test]
fn tray_density_preserves_room_for_separators_and_scales_with_dpi() {
    for dpi in [96, 144, 192] {
        let s = |v| scale(v, dpi);
        let h = fit_height(dpi, Some(s(720)), 25, 3);
        assert!(25 * h + 3 * s(9) + s(20) <= s(720));
        assert_eq!(fit_height(dpi, Some(s(450)), 25, 3), s(24));
        assert_eq!(fit_height(dpi, Some(s(720)), 6, 0), s(34));
        assert_eq!(fit_height(dpi, None, 25, 3), s(34));
    }
}

struct Row {
    title: String,
    keys: String,
    glyph: &'static str,
    image: Option<icon::Icon>,
    tint: Option<Tint>,
    checked: bool,
    disabled: bool,
    line: bool,
    height: i32,
}

pub(super) struct Surface {
    canvas: Canvas,
    theme: Theme,
    brush: HBRUSH,
    rows: Vec<Row>,
    direction: Direction,
    available: Option<i32>,
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: all menus borrowing the background have been destroyed.
        unsafe {
            DeleteObject(self.brush);
        }
    }
}

impl Surface {
    pub fn new(theme: Theme, dpi: u32, available: Option<i32>) -> Option<Self> {
        if theme.high_contrast {
            return None;
        }
        let canvas = Canvas::try_new(scale(640, dpi), scale(36, dpi), dpi)?;
        // SAFETY: valid COLORREF, owned until Drop.
        let brush = unsafe { CreateSolidBrush(gfx::bgr(theme.tab)) };
        if brush.is_null() {
            return None;
        }
        Some(Self { canvas, theme, brush, available, rows: Vec::new(), direction: Direction::current() })
    }
    pub fn row_height(&self, items: &[Item]) -> i32 {
        let lines = items.iter().filter(|item| matches!(item, Item::Line)).count();
        fit_height(self.canvas.dpi, self.available, (items.len() - lines) as i32, lines as i32)
    }
    pub fn background(&self, menu: HMENU) {
        let info = MENUINFO {
            cbSize: mem::size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND,
            hbrBack: self.brush,
            ..Default::default()
        };
        // SAFETY: live menu, persistent brush and initialized structure.
        unsafe {
            SetMenuInfo(menu, &info);
        }
    }
    pub fn attach(&mut self, m: HMENU, pos: usize, item: &Item, label: &str, height: i32) {
        let (title, keys) = parts(label);
        let image = menu::image(item, scale(16, self.canvas.dpi));
        let tint = match item {
            Item::Option(Choice::Tint(_, t), ..) => *t,
            _ => None,
        };
        self.rows.push(Row {
            height,
            title,
            keys,
            image,
            tint,
            glyph: menu::glyph(item).unwrap_or_default(),
            checked: matches!(item, Item::Option(_, _, true)),
            disabled: matches!(item, Item::Off(_) | Item::Say(_)),
            line: matches!(item, Item::Line),
        });
        let info = MENUITEMINFOW {
            cbSize: mem::size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_FTYPE | MIIM_DATA,
            fType: MFT_OWNERDRAW,
            dwItemData: self.rows.len(),
            ..Default::default()
        };
        // SAFETY: item data is a one-based index. Keep the original label, state and command.
        unsafe {
            SetMenuItemInfoW(m, pos as u32, 1, &info);
        }
    }
    fn measure(&self, data: &mut MEASUREITEMSTRUCT) -> Option<()> {
        let row = self.rows.get(data.itemData.checked_sub(1)?)?;
        let c = &self.canvas;
        let s = |v| scale(v, c.dpi);
        let keys = if row.keys.is_empty() { 0 } else { c.measure(&row.keys, Face::Text) + s(20) };
        data.itemWidth = (s(78) + c.measure(&row.title, Face::Text) + keys).clamp(s(154), s(570)) as u32;
        data.itemHeight = if row.line { s(9) } else { row.height } as u32;
        Some(())
    }
    fn draw(&mut self, data: &DRAWITEMSTRUCT) -> Option<()> {
        let row = self.rows.get(data.itemData.checked_sub(1)?)?;
        let bounds = data.rcItem;
        let w = bounds.right - bounds.left;
        let h = bounds.bottom - bounds.top;
        let c = &mut self.canvas;
        let dpi = c.dpi;
        let s = |v| scale(v, dpi);
        if w <= 0 || h <= 0 || w > s(640) || h > s(36) {
            return None;
        }
        c.resize(w, h);
        let r = Rect::new(0, 0, w, h);
        let place = |l, t, right, b| self.direction.place(r, Rect::new(l, t, right, b));
        let th = self.theme;
        c.fill(r, 0, 0, th.tab);
        if row.line {
            c.fill(Rect::new(s(12), h / 2, w - s(12), h / 2 + s(1)), 0, 0, th.line);
        } else {
            let selected = data.itemState & ODS_SELECTED != 0 && !row.disabled;
            if selected {
                c.fill(Rect::new(s(4), s(1), w - s(4), h - s(1)), s(6), s(6), th.hover);
                c.fill(place(s(4), s(10), s(7), h - s(10)), s(1), s(1), th.accent);
            }
            let ink = if row.disabled { th.dim } else { th.text };
            if row.checked {
                c.text("\u{e73e}", place(s(9), 0, s(26), h), Face::Symbol, Align::Center, th.accent);
            }
            let size = s(16);
            let y = (h - size) / 2;
            let icon = place(s(29), y, s(29) + size, y + size);
            if let Some(image) = &row.image {
                c.icon(Some(image), icon.l, y, size);
            } else if let Some(tint) = row.tint {
                c.fill(icon, size / 2, size / 2, th.line);
                c.fill(
                    Rect::new(icon.l + 1, y + 1, icon.r - 1, y + size - 1),
                    size / 2,
                    size / 2,
                    tint.rgb(th.is_dark()),
                );
            } else if !row.glyph.is_empty() {
                c.text(row.glyph, place(s(25), 0, s(49), h), Face::Symbol, Align::Center, ink);
            }
            let mut end = w - s(26);
            if !row.keys.is_empty() {
                let width = (c.measure(&row.keys, Face::Text) + s(4)).min(w / 2);
                c.text(&row.keys, place(end - width, 0, end, h), Face::Text, Align::ReadingCenter, th.dim);
                end -= width + s(12);
            }
            c.text(&row.title, place(s(54), 0, end, h), Face::Text, Align::Start, ink);
        }
        c.copy_into(data.hDC, bounds.left, bounds.top);
        Some(())
    }
}

// Only the UI thread enters TrackPopupMenu, with the controller borrow released.
thread_local! {static ACTIVE:std::cell::RefCell<Option<Surface>>=const{std::cell::RefCell::new(None)};}
pub(super) fn install(surface: Option<Surface>) {
    ACTIVE.with(|s| s.replace(surface));
}

/// # Safety
/// Called only with the original window procedure message and parameters.
pub(super) unsafe fn handle(msg: u32, l: LPARAM) -> bool {
    if l == 0 || !matches!(msg, WM_MEASUREITEM | WM_DRAWITEM) {
        return false;
    }
    ACTIVE.with(|cell| {
        let Ok(mut active) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(surface) = active.as_mut() else {
            return false;
        };
        if msg == WM_MEASUREITEM {
            // SAFETY: Windows lends the owner a writable struct for this synchronous message.
            let data = unsafe { &mut *(l as *mut MEASUREITEMSTRUCT) };
            data.CtlType == ODT_MENU && surface.measure(data).is_some()
        } else {
            // SAFETY: Windows supplies the struct and DC for the duration of WM_DRAWITEM.
            let data = unsafe { &*(l as *const DRAWITEMSTRUCT) };
            data.CtlType == ODT_MENU && surface.draw(data).is_some()
        }
    })
}

#[test]
fn menu_text_preserves_literal_ampersands_and_isolated_keys() {
    assert_eq!(parts("A && B\tCtrl+B"), ("A & B".into(), "Ctrl+B".into()));
    assert_eq!(parts("فتح\t\u{202a}Ctrl+1\u{202c}").1, "\u{202a}Ctrl+1\u{202c}");
}
