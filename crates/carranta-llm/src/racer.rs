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

use std::time::Duration;

use carranta_bot::Policy;
use carranta_bot::net::Net;
use carranta_bot::policy_net::DeepNetPolicy;
use carranta_core::Action;
use carranta_core::state::State;

use crate::aside::Aside;
use crate::race::race_opening;
use crate::reach::setting_up;

pub struct Racer {
    bot: DeepNetPolicy,
    opening: Aside,
}

impl Racer {
    pub fn new(net: Net, seed: u64) -> Self {
        Racer {
            bot: DeepNetPolicy::new(net, seed),
            opening: Aside::default(),
        }
    }

    /// Whether [`Policy::choose`] can answer at once. Starts working the opening
    /// out if nobody has. Never waits.
    pub fn ready_move(&mut self, state: &State, legal: &[Action]) -> bool {
        if !setting_up(state) || legal.len() < 2 {
            return true;
        }
        let (s, moves) = (*state, legal.to_vec());
        self.opening.ready(state, Duration::ZERO, move || {
            race_opening(&s, s.decider() as usize, &moves)
        })
    }
}

impl Policy for Racer {
    /// Works the opening out on the spot when `ready_move` was not asked first,
    /// which is a table being played out with nobody at it.
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        if !setting_up(state) || legal.len() < 2 {
            return self.bot.choose(state, legal);
        }
        self.opening
            .take(state)
            .unwrap_or_else(|| race_opening(state, state.decider() as usize, legal))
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
    use std::time::Instant;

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
