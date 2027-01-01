//! A seat played by a [`Brain`].

use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};

use carranta_bot::{Heuristic, Policy};
use carranta_core::Action;
use carranta_core::state::{Offer, State};
use serde_json::json;

use crate::brain::{Ask, Brain, Fault};
use crate::menu::{self, Decision};
use crate::veil::veil;

/// What a seat did with its calls.
#[derive(Clone, Debug, Default)]
pub struct Calls {
    /// Decisions with only one sensible move, answered without asking.
    pub forced: u32,
    pub answered: u32,
    /// Decisions the house bot made because no usable answer came back.
    pub missed: u32,
    pub tokens: u64,
    pub seconds: f64,
    pub last_miss: Option<String>,
    /// Set once the brain refuses all further work. The game is then no longer
    /// this player's, and the arena throws it away.
    pub stopped: Option<String>,
}

pub struct ModelPolicy {
    brain: Arc<dyn Brain>,
    fallback: Heuristic,
    transcript: Option<Arc<Mutex<File>>>,
    label: String,
    seed: u64,
    asked: u64,
    /// Offers already refused, with the hand they were refused on.
    ///
    /// The driver puts every live offer to every seat again after each move,
    /// and an offer nobody takes stays up for the rest of the turn. Asking the
    /// model the same question on the same cards buys nothing.
    refused: Vec<(u8, Offer, [u8; 5])>,
    pub calls: Calls,
}

impl ModelPolicy {
    pub fn new(
        brain: Arc<dyn Brain>,
        seed: u64,
        label: String,
        transcript: Option<Arc<Mutex<File>>>,
    ) -> Self {
        ModelPolicy {
            brain,
            fallback: Heuristic::new(seed),
            transcript,
            label,
            seed,
            asked: 0,
            refused: Vec::new(),
            calls: Calls::default(),
        }
    }

    fn ask(&mut self, ask: &Ask) -> Option<Vec<Vec<f64>>> {
        if self.calls.stopped.is_some() {
            return None;
        }
        self.asked += 1;
        let salt = self.seed.wrapping_mul(1_000_003).wrapping_add(self.asked);
        let began = std::time::Instant::now();
        let got = self.brain.answer(ask, salt);
        self.calls.seconds += began.elapsed().as_secs_f64();
        match got {
            Ok(r) => {
                self.calls.tokens += r.tokens;
                Some(r.weights)
            }
            Err(Fault::Miss(why)) => {
                self.calls.last_miss = Some(why);
                None
            }
            Err(Fault::Stop(why)) => {
                self.calls.stopped = Some(why);
                None
            }
        }
    }

    fn write(&self, ask: &Ask, weights: Option<&[Vec<f64>]>, did: &str) {
        let Some(t) = &self.transcript else { return };
        let questions: Vec<_> = ask
            .questions
            .iter()
            .enumerate()
            .map(|(i, q)| {
                json!({
                    "name": q.name,
                    "instructions": q.instructions,
                    "options": q.options,
                    "weights": weights.and_then(|w| w.get(i)),
                })
            })
            .collect();
        let line = json!({
            "game": self.label,
            "call": self.asked,
            "state": ask.state,
            "questions": questions,
            "did": did,
            "fallback": weights.is_none(),
        });
        // A transcript is evidence, not the experiment: losing a line of it is
        // not a reason to lose a paid-for game.
        let _ = writeln!(t.lock().unwrap(), "{line}");
    }
}

impl Policy for ModelPolicy {
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        let me = state.decider() as usize;
        let legal = &*carranta_bot::after_the_roll(state, legal);
        let menu = match menu::decide(&veil(state, me), me, legal) {
            Decision::Forced(a) => {
                self.calls.forced += 1;
                return a;
            }
            Decision::Ask(m) => m,
        };
        let weights = self.ask(&menu.ask);
        let picked = weights.as_ref().and_then(|w| menu.pick(w));
        let action = match picked {
            Some(a) => {
                self.calls.answered += 1;
                a
            }
            None => {
                self.calls.missed += 1;
                // The stand-in is held to the same rule about hidden cards.
                self.fallback.choose(&veil(state, me), legal)
            }
        };
        let weights = weights.filter(|_| picked.is_some());
        self.write(&menu.ask, weights.as_deref(), &format!("{action:?}"));
        action
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        let Some(&o) = state.live_offers().get(offer) else {
            return false;
        };
        if !state.may_accept(seat, &o) || !state.holds(seat, &o.want) {
            return false;
        }
        self.refused.retain(|(turn, _, _)| *turn == state.to_act);
        let known = (state.to_act, o, state.hand[seat]);
        if self.refused.contains(&known) {
            return false;
        }
        let v = veil(state, seat);
        let ask = menu::answer_offer(&v, seat, offer);
        let weights = self.ask(&ask);
        let said = weights
            .as_ref()
            .and_then(|w| menu::top(w.first()?))
            .map(|i| i == 0);
        let yes = match said {
            Some(yes) => {
                self.calls.answered += 1;
                yes
            }
            None => {
                self.calls.missed += 1;
                self.fallback.accepts(&v, seat, offer)
            }
        };
        self.write(
            &ask,
            weights.as_deref().filter(|_| said.is_some()),
            if yes { "take" } else { "refuse" },
        );
        if !yes {
            self.refused.push(known);
        }
        yes
    }
}
