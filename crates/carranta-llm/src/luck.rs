//! How much of a result was luck, so that it can be taken out.
//!
//! Every roll, steal and card drawn helps some seats and hurts others. What it
//! was worth is how good the position became, less how good it would have become
//! on average over everything that could have come up. That difference is zero
//! on average whoever plays and however good the judge is, so a result less the
//! luck in it measures the same thing, and the better the judge, the less it
//! swings. This is the chance part of AIVAT (Burch and others, 2018).
//!
//! AIVAT also corrects for players who draw their own moves by known odds. Ours
//! do not, and nothing is corrected for them here.
//!
//! The judge sees every card. It decides nothing, so it is no peeking, and any
//! judge will do as long as it goes by the position alone: never by what comes
//! up later, nor by who is being measured.

use std::sync::OnceLock;

use carranta_bot::features::{FEATURES, Pending, encode};
use carranta_bot::net::Net;
use carranta_core::Action;
use carranta_core::action::Resolved;
use carranta_core::counting::SCALE;
use carranta_core::state::RESOURCES;
use carranta_core::state::{DEV_DECK, Phase, State};

/// Everybody's chances of winning, adding up to one.
pub type Chances = [f64; 4];

/// What the judge reads of a seat: everything a network does, with the cards
/// face up, and then how many seats the turn is away and whether the dice have
/// been thrown.
pub const SIGHT: usize = FEATURES + 5;

/// The position with its cards face up: the count is what everybody holds.
fn open(s: &State) -> State {
    let mut open = *s;
    for (row, hand) in open.counting.expected.iter_mut().zip(s.hand) {
        *row = hand.map(|n| u32::from(n) * SCALE);
    }
    open
}

/// The position as the judge reads it, seat by seat.
pub fn sight(s: &State) -> [[f32; SIGHT]; 4] {
    let open = open(s);
    core::array::from_fn(|q| {
        let mut x = [0.0; SIGHT];
        for (x, f) in x.iter_mut().zip(encode(&open, q, Pending::default())) {
            *x = f as f32;
        }
        x[FEATURES + (q + 4 - s.to_act as usize) % 4] = 1.0;
        x[FEATURES + 4] = f32::from(u8::from(s.dice != [0, 0]));
        x
    })
}

/// A judge taught who goes on to win, from positions with every card face up.
///
/// It starts from what a player's network says of each seat and learns only
/// what to add: something for each thing it reads, and a small network for what
/// they mean together. It scores the four seats alike and the scores are
/// weighed against each other. Taught from nothing on three thousand games, a
/// network had learned them by heart before it knew more than the player's.
#[derive(Clone, Debug, PartialEq)]
pub struct Judge {
    /// What everything it reads adds by itself, the player's score last.
    pub lean: Vec<f32>,
    /// For every layer, a row of weights for each of its nodes, bias last. None
    /// at all if `lean` is the whole of it.
    pub layers: Vec<Vec<Vec<f32>>>,
}

fn bend(x: f32) -> f32 {
    x / (1.0 + x.abs())
}

impl Judge {
    /// What every node says, layer by layer; the score is the last.
    pub fn run(&self, x: &[f32]) -> Vec<Vec<f32>> {
        let mut out: Vec<Vec<f32>> = Vec::with_capacity(self.layers.len());
        for (i, layer) in self.layers.iter().enumerate() {
            let from = out.last().map_or(x, |v| &v[..]);
            let last = i + 1 == self.layers.len();
            let node = |w: &Vec<f32>| {
                let sum = w.iter().zip(from).map(|(w, x)| w * x).sum::<f32>() + w[from.len()];
                if last { sum } else { bend(sum) }
            };
            let layer = layer.iter().map(node).collect();
            out.push(layer);
        }
        out
    }

    /// A seat's score, `said` being the player's.
    pub fn score(&self, x: &[f32; SIGHT], said: f32) -> f32 {
        let lean: f32 = self.lean.iter().zip(x).map(|(w, x)| w * x).sum();
        let more = self.run(x).last().map_or(0.0, |o| o[0]);
        lean + self.lean[SIGHT] * said + more
    }

    /// One line for every node, a blank one after each layer.
    pub fn show(&self) -> String {
        let node = |w: &Vec<f32>| {
            let w: Vec<String> = w.iter().map(f32::to_string).collect();
            w.join(" ")
        };
        let mut blocks = vec![node(&self.lean)];
        for l in &self.layers {
            blocks.push(l.iter().map(node).collect::<Vec<_>>().join("\n"));
        }
        blocks.join("\n\n") + "\n"
    }

    pub fn parse(text: &str) -> Option<Judge> {
        let node = |l: &str| -> Option<Vec<f32>> { l.split(' ').map(|w| w.parse().ok()).collect() };
        let mut blocks = text.split("\n\n");
        let lean = node(blocks.next()?.trim_end())?;
        let layer = |l: &str| l.lines().map(node).collect::<Option<Vec<_>>>();
        let layers = blocks.map(layer).collect::<Option<Vec<_>>>()?;
        let mut width = SIGHT;
        for l in &layers {
            if l.iter().any(|w| w.len() != width + 1) {
                return None;
            }
            width = l.len();
        }
        let fits = lean.len() == SIGHT + 1 && (layers.is_empty() || width == 1);
        fits.then_some(Judge { lean, layers })
    }
}

/// Scores weighed against each other.
pub fn weigh(score: [f32; 4]) -> Chances {
    let score = score.map(f64::from);
    let top = score.iter().copied().fold(f64::MIN, f64::max);
    let worth = score.map(|s| (s - top).exp());
    let sum: f64 = worth.iter().sum();
    worth.map(|w| w / sum)
}

/// A player's word for a seat, in the units its chances are worked out from.
pub fn says(net: &Net, odds: [f64; 2], x: &[f32; SIGHT]) -> f32 {
    let x: [f64; SIGHT] = x.map(f64::from);
    (odds[0] * net.eval(&x[..net.inputs()]) + odds[1]) as f32
}

/// The best judge there is, and the network it was taught to correct. Compiled
/// in, so that a game's luck reads the same whichever bots a server offers.
pub fn taught() -> &'static Luck {
    static TAUGHT: OnceLock<Luck> = OnceLock::new();
    TAUGHT.get_or_init(|| {
        let net = Net::parse(include_str!("../../../bots/planner-4.net"));
        let judge = Judge::parse(include_str!("../../../bots/luck-judge.txt"));
        let odds = [0.051719572257484685, -2.3354781023058813];
        Luck::judged(net.expect("a network").0, odds, judge.expect("a judge"))
    })
}

pub struct Luck {
    net: Net,
    /// What the network's score is worth in wins.
    odds: [f64; 2],
    judge: Option<Judge>,
}

impl Luck {
    pub fn new(net: Net, odds: [f64; 2]) -> Self {
        Luck {
            net,
            odds,
            judge: None,
        }
    }

    /// The same, corrected by a judge that was taught from that network.
    pub fn judged(net: Net, odds: [f64; 2], judge: Judge) -> Self {
        let judge = Some(judge);
        Luck { net, odds, judge }
    }

    /// What the position is worth to everybody, all cards face up.
    pub fn chances(&self, s: &State) -> Chances {
        let mut out = [0.0; 4];
        if let Phase::GameOver { winner } = s.phase {
            out[winner as usize] = 1.0;
            return out;
        }
        let seats = sight(s);
        let said = seats.each_ref().map(|x| says(&self.net, self.odds, x));
        if let Some(j) = &self.judge {
            return weigh(core::array::from_fn(|q| j.score(&seats[q], said[q])));
        }
        for (p, x) in out.iter_mut().zip(said).take(s.players as usize) {
            *p = 1.0 / (1.0 + (-f64::from(x)).exp());
        }
        let sum: f64 = out.iter().sum();
        out.map(|p| p / sum)
    }

    /// What `action` in `before` gave each seat by luck, `after` being what
    /// came of it. They add up to nothing. Moves without luck give none.
    pub fn of(&self, before: &State, action: Action, after: &State) -> Chances {
        let ways = outcomes(before, action);
        if ways.len() < 2 {
            return [0.0; 4];
        }
        let mut luck = self.chances(after);
        for (s, p) in &ways {
            for (l, c) in luck.iter_mut().zip(self.chances(s)) {
                *l -= p * c;
            }
        }
        luck
    }
}

/// Everything `action` could lead to, by what has happened so far, and how
/// likely each is.
pub fn outcomes(before: &State, action: Action) -> Vec<(State, f64)> {
    let told = |r: Resolved| {
        let mut n = *before;
        let got = n.apply_scripted(action, r).expect("it was legal");
        debug_assert_eq!(got, r);
        n
    };
    match action {
        // Only the sum matters to the position, and any pair that makes it will do.
        Action::Roll => (2..=12u8)
            .map(|sum| {
                let a = sum.saturating_sub(6).max(1);
                let ways = 6 - sum.abs_diff(7);
                (told(Resolved::Dice(a, sum - a)), f64::from(ways) / 36.0)
            })
            .collect(),
        Action::MoveRobber {
            victim: Some(v), ..
        } => {
            let hand = before.hand[v as usize];
            let size: u8 = hand.iter().sum();
            (RESOURCES.into_iter())
                .filter(|&r| hand[r as usize] > 0)
                .map(|r| {
                    let p = f64::from(hand[r as usize]) / f64::from(size);
                    (told(Resolved::Steal(Some(r))), p)
                })
                .collect()
        }
        // The deck was put in order before the game, but nobody has seen the
        // rest of it: each card left is as likely to be next.
        Action::BuyDev => {
            let next = before.dev_drawn as usize;
            let left = &before.dev_deck[next..];
            (DEV_DECK.iter())
                .filter_map(|&(kind, _)| {
                    let at = left.iter().position(|c| *c == kind)?;
                    let many = left.iter().filter(|c| **c == kind).count();
                    let mut n = *before;
                    n.dev_deck.swap(next, next + at);
                    n.apply(action).expect("it was legal");
                    Some((n, many as f64 / left.len() as f64))
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use carranta_bot::{Heuristic, Policy};
    use carranta_core::rng::{Rng, Stream};
    use std::collections::HashMap;

    fn luck() -> Luck {
        let text = include_str!("../../../bots/planner-4.net");
        Luck::new(Net::parse(text).unwrap().0, [0.0517, -2.3355])
    }

    fn game(seed: u64, mut see: impl FnMut(&State, Action, &State)) {
        let mut s = State::new(4, seed);
        let mut bots: Vec<_> = (0..4).map(|q| Heuristic::new(seed * 7 + q)).collect();
        let mut legal = Vec::new();
        while !matches!(s.phase, Phase::GameOver { .. }) {
            s.legal_into(&mut legal);
            let before = s;
            let a = bots[s.decider() as usize].choose(&s, &legal);
            s.apply(a).unwrap();
            see(&before, a, &s);
        }
    }

    type Seen = ([[u8; 5]; 4], [[u8; 5]; 4], String);

    fn seen(s: &State) -> Seen {
        (s.hand, s.dev_held, format!("{:?}", s.phase))
    }

    #[test]
    fn the_engine_draws_each_outcome_as_often_as_told() {
        let (mut rolls, mut steals, mut buys) = (0, 0, 0);
        game(3, |before, a, after| {
            let ways = outcomes(before, a);
            if ways.len() < 2 {
                return;
            }
            let count = match a {
                Action::Roll => &mut rolls,
                Action::BuyDev => &mut buys,
                _ => &mut steals,
            };
            *count += 1;
            assert!((ways.iter().map(|w| w.1).sum::<f64>() - 1.0).abs() < 1e-12);
            assert!(ways.iter().any(|w| seen(&w.0) == seen(after)), "{a:?}");
            if *count > 6 {
                return;
            }
            let mut told: HashMap<Seen, f64> = HashMap::new();
            for (s, p) in &ways {
                *told.entry(seen(s)).or_insert(0.0) += p;
            }
            let n = 20_000;
            let mut drawn: HashMap<Seen, f64> = HashMap::new();
            for k in 0..n {
                let mut s = *before;
                s.rng = Rng::new(k);
                let next = s.dev_drawn as usize;
                Rng::new(k ^ 0xABCD).shuffle(Stream::DevDeck, &mut s.dev_deck[next..]);
                s.apply(a).unwrap();
                *drawn.entry(seen(&s)).or_insert(0.0) += 1.0 / n as f64;
            }
            for (s, p) in &drawn {
                let t = told.get(s).copied().unwrap_or(0.0);
                assert!((p - t).abs() < 0.02, "{a:?}: drawn {p}, told {t}");
            }
        });
        assert!(
            rolls > 6 && steals > 2 && buys > 2,
            "{rolls} {steals} {buys}"
        );
    }

    #[test]
    fn a_judge_reads_back_as_it_was_written() {
        let mut rng = Rng::new(4);
        let mut row = |n: usize| -> Vec<f32> {
            (0..n)
                .map(|_| rng.below(Stream::Dice, 2001) as f32 / 1000.0 - 1.0)
                .collect()
        };
        let first = (0..3).map(|_| row(SIGHT + 1)).collect();
        let judge = Judge {
            lean: row(SIGHT + 1),
            layers: vec![first, vec![row(4)]],
        };
        assert_eq!(Judge::parse(&judge.show()).unwrap(), judge);
        let plain = Judge {
            lean: row(SIGHT + 1),
            layers: Vec::new(),
        };
        assert_eq!(Judge::parse(&plain.show()).unwrap(), plain);
        assert!(Judge::parse("1 2 3\n").is_none(), "too narrow");
        let s = State::new(4, 1);
        let text = include_str!("../../../bots/planner-4.net");
        let net = Net::parse(text).unwrap().0;
        let c = Luck::judged(net, [0.0517, -2.3355], judge).chances(&s);
        assert!((c.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn luck_adds_up_to_nothing_over_what_could_happen() {
        let luck = luck();
        let mut looked = 0;
        game(5, |before, a, _| {
            let ways = outcomes(before, a);
            if ways.len() < 2 {
                return;
            }
            looked += 1;
            let mut sum = [0.0; 4];
            for (s, p) in &ways {
                let l = luck.of(before, a, s);
                assert!(
                    l.iter().sum::<f64>().abs() < 1e-9,
                    "one's gain is another's loss"
                );
                for q in 0..4 {
                    sum[q] += p * l[q];
                }
            }
            assert!(sum.iter().all(|x| x.abs() < 1e-9), "{a:?}: {sum:?}");
        });
        assert!(looked > 30);
    }
}
