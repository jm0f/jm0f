//! Working a move out on a thread of its own.
//!
//! The server moves its bots while holding one lock over every table, so a bot
//! that takes long enough to be felt must not do its thinking there.
//! [`Aside::ready`] starts it elsewhere and answers whether it is done.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use carranta_core::Action;
use carranta_core::state::State;

/// Moves worked out at once over all tables. The others wait their turn, so
/// that many new tables cannot take every processor from the ones in play.
const AT_ONCE: usize = 2;

static WORKING: AtomicUsize = AtomicUsize::new(0);

enum Answer {
    Coming(Receiver<Action>),
    Found(Action),
}

/// What came of the move for one position.
#[derive(Default)]
pub(crate) struct Aside(Option<(State, Answer)>);

impl Aside {
    /// Whether the move for `state` is known. Starts `work` if nobody has, and
    /// waits no longer than `patience` for it.
    pub fn ready(
        &mut self,
        state: &State,
        patience: Duration,
        work: impl FnOnce() -> Action + Send + 'static,
    ) -> bool {
        if !matches!(&self.0, Some((s, _)) if s == state) {
            self.0 = start(work).map(|rx| (*state, Answer::Coming(rx)));
        }
        match &self.0 {
            // Enough are being worked out already.
            None => false,
            Some((_, Answer::Found(_))) => true,
            Some((_, Answer::Coming(rx))) => match rx.recv_timeout(patience) {
                Ok(a) => {
                    self.0 = Some((*state, Answer::Found(a)));
                    true
                }
                Err(RecvTimeoutError::Timeout) => false,
                // The thread is gone without an answer: the caller works it out.
                Err(RecvTimeoutError::Disconnected) => true,
            },
        }
    }

    /// The move, if it was worked out for this very position.
    pub fn take(&mut self, state: &State) -> Option<Action> {
        match self.0.take() {
            Some((s, Answer::Found(a))) if s == *state => Some(a),
            _ => None,
        }
    }
}

/// Start `work` on a thread of its own, or nothing when enough are going.
fn start(work: impl FnOnce() -> Action + Send + 'static) -> Option<Receiver<Action>> {
    if WORKING.fetch_add(1, Ordering::SeqCst) >= AT_ONCE {
        WORKING.fetch_sub(1, Ordering::SeqCst);
        return None;
    }
    /// Gives the place back however the work ends, a panic included.
    struct Place;
    impl Drop for Place {
        fn drop(&mut self) {
            WORKING.fetch_sub(1, Ordering::SeqCst);
        }
    }
    let place = Place;
    let (tx, rx) = channel();
    let started = std::thread::Builder::new().spawn(move || {
        let a = work();
        drop(place);
        // Nobody listening means the table moved on, which is fine.
        let _ = tx.send(a);
    });
    started.is_ok().then_some(rx)
}
