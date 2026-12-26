//! Gardien : un second processus qui rend les fenêtres si TabSpace meurt. S'il meurt, on le relance.

use super::*;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::thread;
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

/// Argument qui lance ce même programme en gardien, suivi du numéro de processus à surveiller.
pub const ARG: &str = "--surveille";
pub(super) const GUARD: u32 = WM_APP + 3;
/// Au-delà, quelque chose tue le gardien à répétition : inutile d'insister.
const ATTEMPTS: usize = 5;

/// Nouvelle du gardien, transmise dans `wparam`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum News {
    Relaunched,
    GivenUp,
}

impl News {
    pub fn from_wparam(w: WPARAM) -> Self {
        if w == 0 { Self::Relaunched } else { Self::GivenUp }
    }
}

/// Lance le gardien et le remplace s'il disparaît. Le fil s'éteint avec le processus.
pub(super) fn keep(control: Win) {
    if std::env::var("TABSPACE_PANNE").as_deref() == Ok("sans-gardien") {
        return;
    }
    thread::spawn(move || {
        let me = std::process::id().to_string();
        let tell = |n: News| {
            // SAFETY: message sans pointeur ; sans effet si la fenêtre n'existe plus.
            unsafe { PostMessageW(control.hwnd(), GUARD, n as usize, 0) };
        };
        for turn in 0..ATTEMPTS {
            if turn > 0 {
                thread::sleep(Duration::from_millis(300));
            }
            let Ok(exe) = std::env::current_exe() else { break };
            let Ok(mut child) = Command::new(exe).args([ARG, &me]).creation_flags(CREATE_NO_WINDOW).spawn() else {
                break;
            };
            if turn > 0 {
                tell(News::Relaunched);
            }
            // Le gardien ne finit avant nous que s'il a été tué.
            let _ = child.wait();
        }
        tell(News::GivenUp);
    });
}

impl App {
    pub(super) fn on_guard(&self, news: News) {
        match news {
            News::Relaunched => self.diary.note("gardien disparu, relancé"),
            News::GivenUp => {
                self.diary
                    .note("gardien impossible à maintenir ; seul le prochain lancement pourra réparer un plantage");
                self.notify("La protection contre les plantages est inactive. Relancez TabSpace.");
            }
        }
    }
}
