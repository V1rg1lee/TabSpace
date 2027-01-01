//! Something carried by another program, such as a file, rests on a tab: its window comes up, so that the user can go
//! on and release it there. On the tab of a folder it can be released at once, and Windows files it: see
//! [`crate::platform::filing`].
//!
//! The bar accepts nothing else, and never knows what is carried. The keyboard stays with the program in use, which is in
//! the middle of its own gesture.

use super::*;
use crate::model::settings::CloseButton;
use crate::platform::dropping::{self, COPIED, Carried, MOVED};
use crate::platform::filing;

/// Time spent on a tab before it opens. Longer than for the pointer alone: the way to another place may cross a bar.
const REST_MS: u32 = 400;

/// What is under the thing carried: a hidden bar, or a tab.
pub(super) type Aim = (u32, Option<Win>);

fn meets(a: Rect, b: Rect) -> bool {
    a.l < b.r && b.l < a.r && a.t < b.b && b.t < a.b
}

/// Prepares what the bars need to hear. Without it, everything else works.
pub(super) fn prepare(diary: &Diary) {
    let hear = |c| {
        dispatch(Event::Carried(c));
        dropping::REFUSED
    };
    if !dropping::listen(hear) {
        diary.note("things carried over the tabs will not be heard");
    }
}

/// Destroys the bar of a group that ends.
pub(super) fn end_bar(bar: Win) {
    dropping::unwatch(bar);
    // SAFETY: bar of this thread, created by `form`. Each group gives its own here once, when it ends.
    unsafe { DestroyWindow(bar.hwnd()) };
}

impl App {
    pub(super) fn on_carried(&mut self, c: Carried) {
        let (x, y) = match c {
            Carried::Over(x, y) => (x, y),
            Carried::Offered => return self.say_offer(),
            Carried::Left | Carried::Dropped(..) => return self.aim_at(None),
        };
        // Windows only speaks for our bars. Of several there, the one that the others do not cover.
        let on = |gr: &&Group| gr.bar_shown && gr.bar.rect().is_some_and(|r| r.contains(x, y));
        let bars: Vec<Win> = self.groups.iter().filter(on).map(|gr| gr.bar).collect();
        let Some(bar) = bars.iter().find(|&&b| !win::above(b).any(|a| bars.contains(&a))) else {
            return self.aim_at(None);
        };
        let Some(g) = self.groups.iter().position(|gr| gr.bar == *bar) else { return };
        let gr = &self.groups[g];
        let Some(bar) = gr.bar.rect() else { return };
        let hit = gr.hit(x - bar.l, y - bar.t, CloseButton::Never);
        let aim = match hit {
            _ if gr.folded() => Some((gr.id, None)),
            Some(Hit::Tab(i)) => Some((gr.id, gr.tabs.items().get(i).copied())),
            _ => None,
        };
        self.aim_at(aim);
        // A window that does not answer may still be dropped on later, in its own way.
        if let Some(w) = aim.and_then(|a| a.1).filter(|w| self.settings.file_drops && filing::shows_folder(*w)) {
            dropping::on_folder(w);
        }
    }

    /// What a release on this tab would do, and where: nothing is copied or moved without having been said.
    fn say_offer(&mut self) {
        let Some(offer) = dropping::offer() else {
            self.hint = None;
            return;
        };
        let folder = bidi::name(&offer.folder);
        let text = match offer.effect {
            MOVED => tr!("drop.move", folder = folder),
            COPIED => tr!("drop.copy", folder = folder),
            _ => tr!("drop.other", folder = folder),
        };
        self.say(&text);
    }

    fn aim_at(&mut self, aim: Option<Aim>) {
        let before = mem::replace(&mut self.aim, aim);
        if before == aim {
            return;
        }
        for (gid, w) in [before, aim].into_iter().flatten() {
            let Some(g) = self.index(gid) else { continue };
            let lit = Some((gid, w)) == aim;
            let gr = &mut self.groups[g];
            gr.hover = w.filter(|_| lit).and_then(|w| gr.tabs.position(w)).map(Hit::Tab);
            gr.drawn = None;
            self.refresh(g);
        }
        if aim.is_some() {
            self.arm_shared(Shared::Rest, REST_MS);
        }
    }

    /// The thing carried has rested on the same place.
    pub(super) fn carried_rested(&mut self) {
        let Some((gid, w)) = self.aim else { return };
        let Some(g) = self.index(gid).filter(|&g| !self.is_busy(g)) else { return };
        match w {
            // Once out, its tabs are under the pointer: the next word of Windows says which one.
            None => {
                self.unfold(g);
                self.aim = None;
            }
            Some(w) if self.groups[g].tabs.position(w).is_some() => self.show_quietly(g, w),
            Some(_) => {}
        }
    }

    /// Shows a tab without giving it the keyboard.
    fn show_quietly(&mut self, g: usize, w: Win) {
        let gr = &mut self.groups[g];
        let before = gr.tabs.active();
        if before != w {
            // Among windows of the same kind: beside one that stays on top, it would stay on top too.
            let next = win::above(before).find(|a| a.visible() && a.topmost() == w.topmost() && *a != gr.bar);
            gr.activate(w);
            self.reshape(g);
            let gr = &self.groups[g];
            let frame = gr.slot(w);
            let out = gr.parked.is_some_and(|lead| lead != w) || self.reg.waits_out(w);
            self.reg.set_home(w, None);
            if out || !self.reg.rigid(w) && w.visible_rect() != Some(frame) {
                w.place(self.reg.sized(w, frame), ZOrder::Keep);
            }
            match next {
                Some(a) => w.stack_below(a),
                None => w.raise(),
            }
            // With a single shadow, the tab shown until now leaves once this one is in its place.
            self.arm(g, Timer::Verify, SETTLE_MS);
        } else if win::above(w)
            .any(|a| a.is_application() && !gr.shows(a) && a.visible_rect().is_some_and(|r| meets(r, gr.slot(w))))
        {
            // The bar was in sight, not all of the window.
            w.raise();
        }
        self.groups[g].drawn = None;
        self.refresh(g);
        self.save_session();
    }
}
