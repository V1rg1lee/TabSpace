//! Choice of the language of TabSpace.

#![forbid(unsafe_code)]

use super::*;
use crate::model::text::{self, Report};
use locales::{self, ENGLISH, SYSTEM};
use manager::{Look, Sheet};
use pages::Act;

/// What the page shows about a language, read when it opens and not at each drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Offered {
    pub(super) code: String,
    /// In the language itself.
    pub(super) name: String,
    detail: String,
    usable: bool,
}

/// How far a translation is, for who chooses it.
fn state(r: &Report, complete: bool) -> String {
    let mut parts = Vec::new();
    if !r.missing.is_empty() {
        parts.push(ui_tr!("language.incomplete", percent = r.percent()));
    } else if !complete {
        parts.push(tr!("language.draft").to_owned());
    }
    if !r.wrong.is_empty() {
        parts.push(ui_trn!("language.problems", r.wrong.len()));
    }
    text::list(&parts)
}

/// The languages that can be chosen: English, the one of Windows, then the files.
pub(super) fn offered() -> Vec<Offered> {
    let files = locales::all();
    let now = locales::meant(SYSTEM);
    let name = files.iter().find(|f| f.code == now).and_then(|f| f.read.as_ref().ok()).map(|r| r.0.head.name.clone());
    let system = ui_tr!("language.system.detail", name = name.unwrap_or_else(|| text::english().head.name.clone()));
    let mut all = vec![
        Offered { code: ENGLISH.into(), name: text::english().head.name.clone(), detail: String::new(), usable: true },
        Offered { code: SYSTEM.into(), name: tr!("language.system").into(), detail: system, usable: true },
    ];
    all.extend(files.into_iter().map(|f| match f.read {
        Ok((c, r)) => Offered { code: f.code, detail: state(&r, c.head.complete), name: c.head.name, usable: true },
        Err(why) => Offered {
            name: f.code.clone(),
            code: f.code,
            detail: ui_tr!("language.unusable", why = why),
            usable: false,
        },
    }));
    all
}

impl App {
    pub(super) fn language_page(&self, s: &mut Sheet<'_>) {
        s.title = tr!("language.title").into();
        s.detail = tr!("language.detail").into();
        s.gap(6);
        for l in &self.languages {
            if l.usable {
                s.toggle(self.settings.language == l.code, &l.name, &l.detail, Act::Language(l.code.clone()));
            } else {
                s.report(false, &format!("{} \u{b7} {}", l.name, l.detail));
            }
        }
        s.gap(4);
        s.note(tr!("language.folder"));
        s.foot(Look::Button, tr!("language.reload"), Act::Language(self.settings.language.clone()));
    }

    /// Reads the language of the settings again. What is on screen follows when it is drawn next.
    pub(super) fn change_language(&mut self) {
        if let Err(why) = locales::apply(&self.settings.language) {
            self.diary.note(&format!("the interface stays in English: {why}"));
        }
        self.languages = offered();
        self.tray(NIM_MODIFY);
        self.mind_taskbar();
    }

    pub(super) fn choose_language(&mut self, choice: String) {
        if self.settings.language == choice {
            // The file may have changed.
            self.change_language();
            (0..self.groups.len()).for_each(|g| self.render(g));
        } else {
            self.set(|s| s.language = choice);
        }
        self.refresh_manager();
    }
}
