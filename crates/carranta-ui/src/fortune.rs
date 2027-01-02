//! What luck did to each seat's chances in a finished game.
//!
//! Every roll, steal and card drawn is set against everything else that could
//! have come up, by [`carranta_llm::luck`]. What one seat gains the others lose,
//! so each figure adds up to nothing across the table.
//!
//! The judge behind it sees every card, which is why a game still being played
//! has none of this, and it has only ever learned from tables of four.

use carranta_core::action::{Action, Resolved};
use carranta_core::state::{DevCard, MAX_PLAYERS, Resource};
use carranta_llm::luck::{Chances, taught};

use crate::game::{Session, Step};
use crate::store::Saved;

/// What came up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chance {
    Rolled(u8),
    Stole { card: Resource, from: u8 },
    Drew(DevCard),
}

/// One thing that came up, and what it was worth to everybody.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub turn: u32,
    /// Whose roll, robbery or purchase it was.
    pub by: u8,
    pub what: Chance,
    /// In chances of winning, which run from nought to one.
    pub worth: Chances,
}

/// Every moment of luck in a game, in order.
#[derive(Clone, Debug, Default)]
pub struct Fortune {
    pub moments: Vec<Moment>,
}

impl Fortune {
    /// A seat's luck from the dice, from steals and from cards drawn.
    pub fn split(&self, seat: usize) -> [f64; 3] {
        let mut out = [0.0; 3];
        for m in &self.moments {
            let kind = match m.what {
                Chance::Rolled(_) => 0,
                Chance::Stole { .. } => 1,
                Chance::Drew(_) => 2,
            };
            out[kind] += m.worth[seat];
        }
        out
    }

    /// What helped a seat most, if anything did.
    pub fn best(&self, seat: usize) -> Option<&Moment> {
        (self.moments.iter())
            .filter(|m| m.worth[seat] > 0.0)
            .max_by(|a, b| a.worth[seat].total_cmp(&b.worth[seat]))
    }

    /// What hurt a seat most, if anything did.
    pub fn worst(&self, seat: usize) -> Option<&Moment> {
        (self.moments.iter())
            .filter(|m| m.worth[seat] < 0.0)
            .min_by(|a, b| a.worth[seat].total_cmp(&b.worth[seat]))
    }
}

/// `None` unless somebody has won, at a table of four.
pub fn fortune_of(saved: &Saved) -> Option<Fortune> {
    if saved.winner.is_none() || usize::from(saved.seats) != MAX_PLAYERS {
        return None;
    }
    let luck = taught();
    let mut state = Session::opening(saved.seats, saved.seed, saved.mode, saved.rules);
    let (mut out, mut turn) = (Fortune::default(), 1);
    for step in &saved.moves {
        let Step::Move(action) = *step else { continue };
        let before = state;
        let by = before.to_act;
        let came = state.apply_recorded(action).ok()?;
        let what = match (action, came) {
            (Action::Roll, Resolved::Dice(a, b)) => Some(Chance::Rolled(a + b)),
            (
                Action::MoveRobber {
                    victim: Some(from), ..
                },
                Resolved::Steal(Some(card)),
            ) => Some(Chance::Stole { card, from }),
            (Action::BuyDev, _) => Some(Chance::Drew(before.dev_deck[before.dev_drawn as usize])),
            (Action::EndTurn, _) => {
                turn += 1;
                None
            }
            _ => None,
        };
        if let Some(what) = what {
            out.moments.push(Moment {
                turn,
                by,
                what,
                worth: luck.of(&before, action, &state),
            });
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Chair, Setup, game_id};
    use carranta_core::state::{RULES_VERSION, TradeMode};

    /// A whole game between the house bots, as the server writes it down.
    fn finished(seats: u8) -> Saved {
        use carranta_bot::{Heuristic, Policy};
        use carranta_core::state::{Phase, State};
        let seed = 11;
        let mut s: State = Session::opening(seats, seed, TradeMode::Disabled, RULES_VERSION);
        let mut bots: Vec<_> = (0..seats).map(|q| Heuristic::new(u64::from(q))).collect();
        let (mut legal, mut moves) = (Vec::new(), Vec::new());
        let winner = loop {
            if let Phase::GameOver { winner } = s.phase {
                break winner;
            }
            s.legal_into(&mut legal);
            let a = bots[s.decider() as usize].choose(&s, &legal);
            s.apply(a).unwrap();
            moves.push(Step::Move(a));
        };
        Saved {
            id: game_id(seed),
            seats,
            seed,
            mode: TradeMode::Disabled,
            rules: RULES_VERSION,
            name: String::new(),
            by: String::new(),
            dealt: 1,
            winner: Some(winner),
            setup: Setup {
                chairs: vec![Chair::bot(); seats as usize],
                ..Default::default()
            },
            moves,
            times: Vec::new(),
        }
    }

    #[test]
    fn what_one_gains_the_others_lose() {
        let f = fortune_of(&finished(4)).expect("a finished game");
        for m in &f.moments {
            assert!(m.worth.iter().sum::<f64>().abs() < 1e-9, "{m:?}");
        }
        for kind in 0..3 {
            let sum: f64 = (0..4).map(|s| f.split(s)[kind]).sum();
            assert!(sum.abs() < 1e-9);
        }
        for s in 0..4 {
            let (best, worst) = (f.best(s).unwrap(), f.worst(s).unwrap());
            assert!(best.worth[s] > 0.0 && worst.worth[s] < 0.0);
        }
    }

    #[test]
    fn every_roll_and_card_is_told_as_it_happened() {
        let g = finished(4);
        let f = fortune_of(&g).unwrap();
        let count = |a: Action| g.moves.iter().filter(|m| **m == Step::Move(a)).count();
        let told = |w: fn(&Chance) -> bool| f.moments.iter().filter(|m| w(&m.what)).count();
        assert_eq!(
            told(|w| matches!(w, Chance::Rolled(_))),
            count(Action::Roll)
        );
        assert_eq!(
            told(|w| matches!(w, Chance::Drew(_))),
            count(Action::BuyDev)
        );
        assert!(told(|w| matches!(w, Chance::Stole { .. })) > 0);
        let ends = count(Action::EndTurn) as u32;
        assert_eq!(f.moments.last().unwrap().turn, ends + 1);

        // What was drawn is what the engine dealt.
        let mut s = Session::opening(g.seats, g.seed, g.mode, g.rules);
        let mut drawn = Vec::new();
        for m in &g.moves {
            let Step::Move(a) = *m else { continue };
            let (by, had) = (s.to_act as usize, s.dev_held);
            s.apply(a).unwrap();
            if a == Action::BuyDev {
                let now = s.dev_held[by];
                drawn.push((0..5).find(|&c| now[c] > had[by][c]).unwrap());
            }
        }
        let said: Vec<usize> = (f.moments.iter())
            .filter_map(|m| match m.what {
                Chance::Drew(c) => Some(c as usize),
                _ => None,
            })
            .collect();
        assert_eq!(said, drawn);
    }

    #[test]
    fn a_game_still_going_or_of_three_has_none() {
        let mut g = finished(4);
        g.winner = None;
        assert!(fortune_of(&g).is_none(), "it would give away hidden cards");
        assert!(fortune_of(&finished(3)).is_none());
    }

    #[test]
    fn the_report_tells_it() {
        let g = finished(4);
        let study = crate::analysis::study(&g, std::slice::from_ref(&g)).unwrap();
        let who = crate::home::Who {
            offered: false,
            signed_in: false,
            name: String::new(),
        };
        let html = crate::report::page(&g, &study, &who);
        let card = (html.split("<div class=\"pane paneLuck\">").nth(1).unwrap())
            .split("</section>")
            .next()
            .unwrap();
        assert!(card.contains(">luckiest moment<") && card.contains(" rolled a"));
        assert!(!card.contains("class=\"note\""));
    }
}
