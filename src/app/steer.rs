//! Moves the window of an application after the pointer, one request at a time.
//!
//! The application obeys when it reads its messages. The pointer can move several hundred times per second: with
//! one request per move, a busy application (a browser playing a video) falls further and further behind, works
//! through places where the pointer no longer is, and ends up not responding. Here a new request waits until the
//! application is done with the previous one, and always asks for the latest place.
//!
//! The window moves before its application has finished handling the move. Asking again at that moment would keep it
//! busy without a pause: an empty message sent behind each request tells when it is back to reading its messages.

use super::*;

/// Request in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Asked {
    /// Place of the window at that moment.
    from: (i32, i32),
    /// The application has read its messages since.
    answered: bool,
}

/// Answered but without effect after this long, the request is taken for refused.
const PATIENCE: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    /// Already there, or an answer is still due.
    Wait,
    Ask,
}

fn next(at: (i32, i32), goal: (i32, i32), asked: Option<(Asked, Duration)>) -> Next {
    let due = asked.is_some_and(|(a, since)| !a.answered || a.from == at && since < PATIENCE);
    if at == goal || due { Next::Wait } else { Next::Ask }
}

/// Window following the pointer.
#[derive(Debug)]
pub(super) struct Steer {
    pub win: Win,
    /// Wanted place of its visible top-left corner.
    goal: (i32, i32),
    asked: Option<(Asked, Instant)>,
    /// Tells the answer to the last request from older ones.
    serial: usize,
    /// From the corner of the window to its visible corner.
    inset: (i32, i32),
    watch: Option<watch::Watch>,
}

impl Steer {
    pub fn new(win: Win) -> Option<Self> {
        let v = win.visible_rect()?;
        let mut it = Self { win, goal: (v.l, v.t), asked: None, serial: 0, inset: (0, 0), watch: None };
        it.place()?;
        Some(it)
    }
    /// Reports the moves of the window even if it is in no group.
    pub fn watched(mut self, control: Win) -> Self {
        self.watch = Some(watch::Watch::start(self.win, control));
        self
    }
    pub fn seen(&self) {
        self.watch.iter().for_each(watch::Watch::seen);
    }

    /// Visible corner. Refreshes the inset, unless the window moved between the two reads.
    fn place(&mut self) -> Option<(i32, i32)> {
        let (before, v, after) = (self.win.rect()?, self.win.visible_rect()?, self.win.rect()?);
        if before == after {
            self.inset = (v.l - after.l, v.t - after.t);
        }
        Some((after.l + self.inset.0, after.t + self.inset.1))
    }

    /// Changes the wanted place. True if a request was sent.
    pub fn aim(&mut self, goal: (i32, i32)) -> bool {
        self.goal = goal;
        self.push()
    }
    /// Sends the latest place if the application is ready for it. True if a request was sent.
    pub fn push(&mut self) -> bool {
        let Some(at) = self.place().filter(|_| !self.win.hung()) else { return false };
        let ask = next(at, self.goal, self.asked.map(|(a, t)| (a, t.elapsed()))) == Next::Ask;
        if ask {
            self.ask(at);
        }
        ask
    }
    /// End of the movement: the last place is asked for even if an answer is still due.
    pub fn finish(&mut self, goal: (i32, i32)) {
        self.goal = goal;
        if let Some(at) = self.place().filter(|&at| !self.win.hung() && (at != goal || self.asked.is_some())) {
            self.ask(at);
        }
    }
    fn ask(&mut self, at: (i32, i32)) {
        self.win.move_to((self.goal.0 - self.inset.0, self.goal.1 - self.inset.1));
        self.serial += 1;
        self.win.send_echo(answered, self.serial);
        self.asked = Some((Asked { from: at, answered: false }, Instant::now()));
    }
    /// The application has read its messages after request `serial`.
    pub fn answered(&mut self, serial: usize) {
        if let Some((a, _)) = self.asked.as_mut().filter(|_| serial == self.serial) {
            a.answered = true;
        }
    }
    pub fn arrived(&mut self) -> bool {
        self.place().is_none_or(|at| at == self.goal)
    }
}

/// Called by Windows from our message loop.
unsafe extern "system" fn answered(h: HWND, _: u32, serial: usize, _: LRESULT) {
    dispatch(Event::Answered(Win::from_hwnd(h), serial));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_request_at_a_time_and_the_latest_place_wins() {
        let ms = Duration::from_millis;
        assert_eq!(next((0, 0), (5, 0), None), Next::Ask);
        // The application has not moved yet: whatever the pointer does, nothing piles up.
        let asked = |answered| Asked { from: (0, 0), answered };
        assert_eq!(next((0, 0), (90, 40), Some((asked(false), ms(9000)))), Next::Wait);
        // It moved but is still busy with it.
        assert_eq!(next((5, 0), (90, 40), Some((asked(false), ms(1)))), Next::Wait);
        // Done, even at a place already out of date: straight to the latest one.
        assert_eq!(next((5, 0), (90, 40), Some((asked(true), ms(1)))), Next::Ask);
        assert_eq!(next((90, 40), (90, 40), Some((asked(true), ms(1)))), Next::Wait);
        // Refused: ask again, but rarely.
        assert_eq!(next((0, 0), (90, 40), Some((asked(true), ms(1)))), Next::Wait);
        assert_eq!(next((0, 0), (90, 40), Some((asked(true), PATIENCE))), Next::Ask);
    }
}
