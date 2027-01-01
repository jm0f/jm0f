//! A network that judges where a whole turn could lead, and the search that
//! brings it there.
//!
//! [`DeepHeuristic`] follows this seat's own moves up to three deep and plays
//! the setup out to its end; the network says what each ending is worth. It was
//! fitted to what became of such plans when they were played on, so it is not a
//! champion like the others: on its own, a ply deep, it has never been measured.
//!
//! It is only ever shown the position its chair may know ([`veil`]), which is
//! how it was measured too.
//!
//! The slowest moves take tens of milliseconds, so they are worked out aside.
//! Another network or another [`Search`] makes a different player, and needs a
//! version of its own.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use carranta_bot::Policy;
use carranta_bot::deep::{DeepHeuristic, Search};
use carranta_bot::net::Net;
use carranta_core::Action;
use carranta_core::state::State;

use crate::aside::Aside;
use crate::veil::veil;

/// Long enough for most moves, and about what a champion takes.
const PATIENCE: Duration = Duration::from_millis(2);

/// The search it was fitted in and measured with.
fn search() -> Search {
    Search {
        // The hand-set worth of a site means nothing in a network's units.
        sites: [0; 3],
        // Offers are the slow part, and eight do as well as all of them.
        offers: 8,
        ..Search::default()
    }
}

pub struct Planner {
    bot: Arc<Mutex<DeepHeuristic>>,
    aside: Aside,
}

fn hold(bot: &Mutex<DeepHeuristic>) -> MutexGuard<'_, DeepHeuristic> {
    bot.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Planner {
    pub fn new(net: Net, seed: u64) -> Self {
        Planner {
            bot: Arc::new(Mutex::new(DeepHeuristic::with_net(net, seed, search()))),
            aside: Aside::default(),
        }
    }

    /// Whether [`Policy::choose`] can answer at once. Starts working the move
    /// out if nobody has.
    pub fn ready_move(&mut self, state: &State, legal: &[Action]) -> bool {
        if legal.len() < 2 {
            return true;
        }
        let (bot, legal) = (self.bot.clone(), legal.to_vec());
        let seen = veil(state, state.decider() as usize);
        self.aside
            .ready(state, PATIENCE, move || hold(&bot).choose(&seen, &legal))
    }
}

impl Policy for Planner {
    /// Works the move out on the spot when `ready_move` was not asked first,
    /// which is a table being played out with nobody at it.
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        self.aside.take(state).unwrap_or_else(|| {
            hold(&self.bot).choose(&veil(state, state.decider() as usize), legal)
        })
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        hold(&self.bot).accepts(&veil(state, seat), seat, offer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Market;
    use crate::veil::Veiled;
    use carranta_bot::features::FEATURES;
    use carranta_core::state::Phase;
    use std::time::Instant;

    fn net() -> Net {
        let out = Net::output_id(FEATURES);
        let links: Vec<(u32, u32, f64)> = (0..=FEATURES as u32)
            .map(|i| (i, out, (f64::from(i % 5) - 2.0) / 10.0))
            .collect();
        Net::assemble(FEATURES, &links).expect("acyclic")
    }

    #[test]
    fn worked_out_aside_it_plays_what_was_measured() {
        let mut s = Market::Live.open(3);
        let mut planner = Planner::new(net(), 7);
        let mut measured = Veiled(DeepHeuristic::with_net(net(), 7, search()));
        let mut legal = Vec::new();
        for _ in 0..60 {
            if matches!(s.phase, Phase::GameOver { .. }) {
                break;
            }
            s.legal_into(&mut legal);
            let began = Instant::now();
            while !planner.ready_move(&s, &legal) {
                assert!(began.elapsed() < Duration::from_secs(30));
            }
            let a = planner.choose(&s, &legal);
            assert_eq!(a, measured.choose(&s, &legal));
            s.apply(a).unwrap();
        }
    }

    #[test]
    fn what_other_players_hold_changes_nothing() {
        // Two hands swapped for others of the same size: nobody can tell.
        let mut s = Market::Live.open(5);
        let mut bot = Planner::new(net(), 7);
        let (mut legal, mut looked) = (Vec::new(), 0);
        for _ in 0..120 {
            if matches!(s.phase, Phase::GameOver { .. }) {
                break;
            }
            s.legal_into(&mut legal);
            let me = s.decider() as usize;
            let mut other = s;
            for q in (0..4).filter(|&q| q != me) {
                other.hand[q].rotate_left(1);
            }
            let a = Planner::new(net(), 7).choose(&s, &legal);
            assert_eq!(a, Planner::new(net(), 7).choose(&other, &legal));
            looked += usize::from(other.hand != s.hand);
            s.apply(bot.choose(&s, &legal)).unwrap();
        }
        assert!(looked > 20);
    }
}
