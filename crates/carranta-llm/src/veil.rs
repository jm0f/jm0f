//! What one seat may know, as a [`State`] the engine's helpers still work on.
//!
//! `carranta_record::fog` answers the same question with a type that cannot
//! hold a secret, which is right for a browser. Describing a move needs the
//! engine's own helpers (where a road may go, what a hand affords), and those
//! want a `State`. So this keeps the type and overwrites the secrets: once a
//! position has been through [`veil`], there is nothing left in it to leak.
//!
//! Opponents' hands become the table's shared card count (E-33) rounded to
//! whole cards, so they are an estimate that anybody paying attention has.

use carranta_bot::Policy;
use carranta_core::Action;
use carranta_core::counting::SCALE;
use carranta_core::rng::Rng;
use carranta_core::state::{DEV_DECK_SIZE, DevCard, State};

/// The position as `me` may know it.
pub fn veil(state: &State, me: usize) -> State {
    let mut s = *state;
    s.rng = Rng::new(0);
    s.dev_deck = [DevCard::Militia; DEV_DECK_SIZE];
    for q in 0..s.players as usize {
        if q == me {
            continue;
        }
        s.hand[q] = estimate(state, q);
        // Only the number of cards is public. Which slot they are parked in
        // carries no meaning, except that it must not be the victory point one.
        let held = state.dev_count(q) as u8;
        let fresh = state.dev_fresh[q].iter().sum();
        s.dev_held[q] = [held, 0, 0, 0, 0];
        s.dev_fresh[q] = [fresh, 0, 0, 0, 0];
    }
    s
}

/// The counted hand in whole cards, adding up to the public hand size.
fn estimate(state: &State, q: usize) -> [u8; 5] {
    let size = state.hand_size(q) as u8;
    let row = state.counting.expected[q];
    let mut hand: [u8; 5] = core::array::from_fn(|r| (row[r] / SCALE) as u8);
    // Largest remainder first, so the rounding favours the likeliest card.
    let mut order = [0usize, 1, 2, 3, 4];
    order.sort_by_key(|&r| core::cmp::Reverse(row[r] % SCALE));
    let mut k = 0;
    while hand.iter().sum::<u8>() < size {
        hand[order[k % 5]] += 1;
        k += 1;
    }
    while hand.iter().sum::<u8>() > size {
        let big = (0..5).max_by_key(|&r| hand[r]).unwrap_or(0);
        hand[big] -= 1;
    }
    // Making an offer says in public that you hold what you are giving.
    let mut floor = [0u8; 5];
    for o in state.live_offers().iter().filter(|o| o.from as usize == q) {
        for (f, &g) in floor.iter_mut().zip(&o.give) {
            *f = (*f).max(g);
        }
    }
    for r in 0..5 {
        while hand[r] < floor[r] {
            let Some(from) = (0..5)
                .filter(|&k| hand[k] > floor[k])
                .max_by_key(|&k| hand[k] - floor[k])
            else {
                return hand;
            };
            hand[from] -= 1;
            hand[r] += 1;
        }
    }
    hand
}

/// A policy that decides from the veiled position.
///
/// The bots in this repository look at opponents' real hands when they judge
/// whether an offer would be taken. This is the same bot without that, which is
/// the fair opponent for a player that was never shown them, and the difference
/// between the two is what the looking is worth.
pub struct Veiled<P>(pub P);

impl<P: Policy> Policy for Veiled<P> {
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        self.0.choose(&veil(state, state.decider() as usize), legal)
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        self.0.accepts(&veil(state, seat), seat, offer)
    }
}
