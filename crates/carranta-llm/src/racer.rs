//! A trained bot that opens by the race to ten points.
//!
//! Its four setup moves are [`race_opening`]'s and everything after them is the
//! network's. Over 400 boards that took bot 1798 from 70.5% to 81.8% of games
//! won alone against three house bots, and it beat itself as it was in 53.6%.
//!
//! An opening move can take half a second to work out, and the server moves its
//! bots while holding one lock over every table. So [`Racer::ready_move`] has it
//! worked out on a thread of its own and never waits, as
//! [`RemoteSeat`](crate::live::RemoteSeat) does for a model. Nothing stands in:
//! the answer always comes, and it is the same whenever it is asked for.
//!
//! A change to what [`race_opening`] picks makes a different player, and needs a
//! name of its own.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use carranta_bot::Policy;
use carranta_bot::net::Net;
use carranta_bot::policy_net::DeepNetPolicy;
use carranta_core::Action;
use carranta_core::state::State;

use crate::race::race_opening;
use crate::reach::setting_up;

/// Openings worked out at once over all tables. The others wait their turn, so
/// that many new tables cannot take every processor from the ones in play.
const AT_ONCE: usize = 2;

static WORKING: AtomicUsize = AtomicUsize::new(0);

/// What came of the opening for one position.
enum Opening {
    Coming(Receiver<Action>),
    Found(Action),
}

pub struct Racer {
    bot: DeepNetPolicy,
    opening: Option<(State, Opening)>,
}

impl Racer {
    pub fn new(net: Net, seed: u64) -> Self {
        Racer {
            bot: DeepNetPolicy::new(net, seed),
            opening: None,
        }
    }

    /// Whether [`Policy::choose`] can answer at once. Starts working the opening
    /// out if nobody has. Never waits.
    pub fn ready_move(&mut self, state: &State, legal: &[Action]) -> bool {
        if !setting_up(state) || legal.len() < 2 {
            return true;
        }
        match &self.opening {
            Some((s, Opening::Found(_))) if s == state => true,
            Some((s, Opening::Coming(rx))) if s == state => match rx.try_recv() {
                Ok(a) => {
                    self.opening = Some((*state, Opening::Found(a)));
                    true
                }
                Err(TryRecvError::Empty) => false,
                // The thread is gone without an answer: `choose` works it out.
                Err(TryRecvError::Disconnected) => true,
            },
            _ => {
                self.opening = start(state, legal).map(|rx| (*state, Opening::Coming(rx)));
                false
            }
        }
    }
}

/// Work an opening out on a thread of its own, or nothing when enough are.
fn start(state: &State, legal: &[Action]) -> Option<Receiver<Action>> {
    if WORKING.fetch_add(1, Ordering::SeqCst) >= AT_ONCE {
        WORKING.fetch_sub(1, Ordering::SeqCst);
        return None;
    }
    let (tx, rx) = channel();
    let (s, moves) = (*state, legal.to_vec());
    let started = std::thread::Builder::new().spawn(move || {
        let a = race_opening(&s, s.decider() as usize, &moves);
        WORKING.fetch_sub(1, Ordering::SeqCst);
        // Nobody listening means the table moved on, which is fine.
        let _ = tx.send(a);
    });
    if started.is_err() {
        WORKING.fetch_sub(1, Ordering::SeqCst);
        return None;
    }
    Some(rx)
}

impl Policy for Racer {
    /// Works the opening out on the spot when `ready_move` was not asked first,
    /// which is a table being played out with nobody at it.
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        if !setting_up(state) || legal.len() < 2 {
            return self.bot.choose(state, legal);
        }
        match self.opening.take() {
            Some((s, Opening::Found(a))) if s == *state => a,
            _ => race_opening(state, state.decider() as usize, legal),
        }
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        self.bot.accepts(state, seat, offer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Market;
    use carranta_bot::features::FEATURES;
    use carranta_bot::policy_net::DeepNetPolicy;
    use std::time::{Duration, Instant};

    fn net() -> Net {
        let out = Net::output_id(FEATURES);
        let links: Vec<(u32, u32, f64)> = (0..=FEATURES as u32)
            .map(|i| (i, out, (f64::from(i % 5) - 2.0) / 10.0))
            .collect();
        Net::assemble(FEATURES, &links).expect("acyclic")
    }

    #[test]
    fn it_opens_by_the_race_without_waiting_and_then_plays_as_the_network() {
        let mut s = Market::Live.open(3);
        let mut racer = Racer::new(net(), 7);
        let mut network = DeepNetPolicy::new(net(), 7);
        let (mut legal, mut opened) = (Vec::new(), 0);
        for _ in 0..40 {
            s.legal_into(&mut legal);
            let me = s.decider() as usize;
            if setting_up(&s) {
                // A few will do, and unoptimized the rest are slow.
                legal.truncate(3);
                let began = Instant::now();
                while !racer.ready_move(&s, &legal) {
                    assert!(began.elapsed() < Duration::from_secs(30));
                    std::thread::sleep(Duration::from_millis(1));
                }
                let a = racer.choose(&s, &legal);
                assert_eq!(a, race_opening(&s, me, &legal));
                // The same when nobody asked first.
                assert_eq!(a, racer.choose(&s, &legal));
                opened += 1;
                s.apply(a).unwrap();
            } else {
                assert!(racer.ready_move(&s, &legal), "only openings take time");
                let a = racer.choose(&s, &legal);
                assert_eq!(a, network.choose(&s, &legal));
                s.apply(a).unwrap();
            }
        }
        assert_eq!(opened, 16);
    }
}
