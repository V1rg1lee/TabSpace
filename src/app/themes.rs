//! Editing changes a private draft. Only an explicit save changes the installed palettes.

#![forbid(unsafe_code)]

use super::*;
use crate::model::bar_theme::{LIMIT, SavedTheme};
use manager::{Look, Sheet};
use pages::{Act, Page};
use preferences::Section;
use std::io::Read;

const HOME: Page = Page::Preferences(Section::Themes);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Action {
    Import,
    Export,
    Color(usize),
    Save,
    Delete(BarTheme),
}

#[derive(Debug)]
pub(super) enum Transfer {
    Imported(SavedTheme),
    Invalid,
    Failed,
    Done,
}

fn transfer(save: Option<SavedTheme>) -> space::Reply {
    // The isolated bench supplies the file instead of opening the user's recent folders.
    // Keep the extension check, file I/O, parser and editor identical to a normal import.
    let path = if isolation::is_test() {
        isolation::check()
            .ok()
            .map(|()| state_dir().join(if save.is_some() { "export.tabspace-theme" } else { "import.tabspace-theme" }))
    } else {
        files::theme(save.is_some())
    };
    let Some(path) = path else { return space::Reply::Theme(Transfer::Done) };
    let valid = path.extension().is_some_and(|s| s.eq_ignore_ascii_case("tabspace-theme"));
    let result = if let Some(theme) = save {
        if valid && std::fs::write(path, theme.file()).is_ok() { Transfer::Done } else { Transfer::Failed }
    } else {
        let read = || {
            let file = std::fs::File::open(path).ok()?;
            if !file.metadata().ok()?.is_file() {
                return None;
            }
            let mut text = String::new();
            file.take((LIMIT + 1) as u64).read_to_string(&mut text).ok()?;
            SavedTheme::from_file(&text)
        };
        if valid { read().map_or(Transfer::Invalid, Transfer::Imported) } else { Transfer::Invalid }
    };
    space::Reply::Theme(result)
}

pub(super) fn editor(set: &Settings, draft: &SavedTheme, s: &mut Sheet<'_>) {
    s.title = tr!("themes.editor").into();
    s.detail = tr!("themes.editor.help").into();
    s.preview_palette(set, Some(draft.palette));
    s.row("\u{e70f}", &bidi::name(&draft.name), tr!("common.click-to-change"), Some(Act::Name), vec![]);
    let labels = [
        tr!("themes.start"),
        tr!("themes.middle"),
        tr!("themes.end"),
        tr!("themes.active"),
        tr!("themes.hover"),
        tr!("themes.text"),
        tr!("themes.secondary"),
        tr!("themes.accent"),
    ];
    let min = labels.iter().map(|label| (s.measure)(label)).max().unwrap_or(0) + s.s(100);
    let columns = if s.width >= 2 * min + s.s(48) { 2 } else { 1 };
    for (row, pair) in labels.chunks(columns).enumerate() {
        let r = s.line(52);
        let half = (r.w() - s.s(8)) / 2;
        for (col, label) in pair.iter().enumerate() {
            let index = row * columns + col;
            let rect = match (columns, col) {
                (2, 0) => Rect { r: r.l + half, ..r },
                (2, 1) => Rect { l: r.r - half, ..r },
                _ => r,
            };
            s.swatch_at(rect, label, Some(Tint::Custom(draft.palette.0[index])), Act::Theme(Action::Color(index)));
        }
        s.gap(5);
    }
    s.foot(Look::Main, tr!("themes.apply"), Act::Theme(Action::Save));
    s.foot(Look::Button, tr!("common.cancel"), Act::Back);
}

impl App {
    fn current_palette(&self) -> SavedTheme {
        let th = self.theme;
        let palette = self
            .settings
            .palette
            .unwrap_or(BarTheme([th.bar, th.bar, th.bar, th.tab, th.hover, th.text, th.dim, th.accent]));
        let name = self.settings.themes().find(|&(_, p)| p == palette).map_or("TabSpace", |p| p.0).to_owned();
        SavedTheme { name, palette }
    }

    pub(super) fn theme_buttons(&self, s: &mut Sheet<'_>) {
        let mut draft = self.current_palette();
        draft.name = tr!("themes.custom").into();
        for n in 2.. {
            if !self.settings.themes().any(|(name, _)| name == draft.name) {
                break;
            }
            draft.name = format!("{} {n}", tr!("themes.custom"));
        }
        if let Some(item) = self.settings.saved_themes.iter().find(|t| Some(t.palette) == self.settings.palette) {
            s.row(
                "\u{e74d}",
                tr!("themes.remove"),
                &bidi::name(&item.name),
                Some(Act::Show(Page::RemoveTheme(item.clone()))),
                vec![],
            );
        }
        s.foot(Look::Main, tr!("themes.create"), Act::Show(Page::ThemeEditor(draft)));
        s.foot(Look::Button, tr!("workspaces.export"), Act::Theme(Action::Export));
        s.foot(Look::Button, tr!("workspaces.import"), Act::Theme(Action::Import));
    }

    pub(super) fn theme_action(&mut self, action: Action, page: Page) {
        match action {
            Action::Import => self.ask(|| transfer(None)),
            Action::Export => {
                let theme = self.current_palette();
                self.ask(move || transfer(Some(theme)));
            }
            Action::Color(index) => {
                if let Some(m) = &mut self.manager
                    && matches!(m.page, Page::ThemeEditor(_))
                {
                    m.color_request = Some(super::manager::ColorRequest::Theme(index));
                }
            }
            Action::Save => {
                let Page::ThemeEditor(theme) = page else { return };
                let p = theme.palette;
                let installed = self.settings.themes().any(|(_, v)| v == p);
                if !installed
                    && (!SavedTheme::valid_name(&theme.name)
                        || self.settings.themes().any(|(name, _)| name.to_lowercase() == theme.name.to_lowercase()))
                {
                    self.notify(tr!("themes.bad-name"));
                    return;
                }
                self.set(move |s| {
                    if !installed {
                        s.add_theme(theme);
                    }
                    s.palette = Some(p);
                });
                self.turn_to(HOME);
            }
            Action::Delete(p) => {
                if !matches!(page, Page::RemoveTheme(t) if t.palette == p) {
                    return;
                }
                self.set(|s| {
                    s.saved_themes.retain(|t| t.palette != p);
                    if s.palette == Some(p) {
                        s.palette = None;
                    }
                });
                self.turn_to(HOME);
            }
        }
    }

    pub(super) fn theme_transfer(&mut self, result: Transfer) {
        match result {
            Transfer::Done => {}
            Transfer::Invalid => self.notify(tr!("themes.invalid")),
            Transfer::Failed => self.notify(tr!("themes.failed")),
            Transfer::Imported(t) => {
                if self.manager.as_ref().is_some_and(|m| m.page == HOME) {
                    self.turn_to(Page::ThemeEditor(t));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_opens_in_editor_with_all_color_controls() {
        let t = SavedTheme::from_file(include_str!("../../docs/Blue-Hour.tabspace-theme")).unwrap();
        assert_eq!(t.palette.0[7], 0x78ebff);
        let set = Settings::default();
        let mut sheet = Sheet::new(700, 96, &|s| s.len() as i32 * 8);
        editor(&set, &t, &mut sheet);
        for i in 0..8 {
            assert!(sheet.items.iter().any(|item| item.act == Some(Act::Theme(Action::Color(i)))));
        }
        assert!(sheet.items.iter().any(|item| item.act == Some(Act::Back)));
        assert!(sheet.items.iter().any(|item| item.act == Some(Act::Theme(Action::Save))));
        let colors: Vec<_> =
            sheet.items.iter().filter(|i| matches!(i.act, Some(Act::Theme(Action::Color(_))))).collect();
        assert_eq!(colors[0].r.t, colors[1].r.t);
        assert!(colors[0].r.r < colors[1].r.l);
        let mut narrow = Sheet::new(340, 96, &|s| s.len() as i32 * 8);
        editor(&set, &t, &mut narrow);
        let small: Vec<_> =
            narrow.items.iter().filter(|i| matches!(i.act, Some(Act::Theme(Action::Color(_))))).collect();
        assert!(small.windows(2).all(|p| p[0].r.b <= p[1].r.t));
        assert_eq!(set.palette, None);
    }
}
