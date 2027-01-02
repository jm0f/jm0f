//! What is looking ahead worth to the house bot?
//!
//! ```text
//! cargo run --release -p carranta-bot --example lookahead -- [options]
//!   --boards N     boards, each played from every seating (default 200)
//!   --seed N       first board (default 500000)
//!   --solo         one against three, instead of two against two
//!   --trio         three against one
//!   --judge FILE   a champion file doing the judging inside the search
//!   --against-judge FILE  the same search with another judge as the opponent
//!   --against-deep the lookahead house bot as the opponent
//!   --playouts P:N,..  the judged player plays its best P plans on N times
//!                  each, then the best of those again, before taking one
//!   --odds A,B     what the judge's score is worth in wins, for --playouts
//!   --offers N     offers followed through the turn
//!   --no-handover  judge a turn's position without handing the turn over
//!   --veil         hide opponents' cards from the player being measured
//!   --veil-against hide them from its opponents
//!   --no-trade     no offers between players
//!   --threads N    workers (default: every core)
//!   --against FILE a champion file, played deep, instead of the house bot
//!   --house        seat the plain house bot as the player being measured
//!   --depth N --beam N --setup N --sites A,B,C --flat-roll
//! ```
//!
//! A board is one observation however many seatings it is played in, so the
//! interval is over boards.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use carranta_bot::deep::{DeepHeuristic, Search};
use carranta_bot::net::Net;
use carranta_bot::policy_net::DeepNetPolicy;
use carranta_bot::{Heuristic, Policy, settle_market};
use carranta_core::Action;
use carranta_core::state::{OfferShapes, Phase, State, TradeMode};

/// The position with the other seats' cards replaced by what has been counted.
#[path = "../../carranta-llm/src/veil.rs"]
mod veil;
use veil::Veiled;
#[allow(dead_code)]
#[path = "../../carranta-llm/src/memory.rs"]
mod memory;
#[allow(dead_code)]
#[path = "../../carranta-llm/src/playouts.rs"]
mod playouts;
use playouts::{Playouts, Stages};

const PAIRS: &[[bool; 4]] = &[
    [true, true, false, false],
    [true, false, true, false],
    [true, false, false, true],
    [false, true, true, false],
    [false, true, false, true],
    [false, false, true, true],
];
const SOLO: &[[bool; 4]] = &[
    [true, false, false, false],
    [false, true, false, false],
    [false, false, true, false],
    [false, false, false, true],
];

const TRIO: &[[bool; 4]] = &[
    [false, true, true, true],
    [true, false, true, true],
    [true, true, false, true],
    [true, true, true, false],
];

/// A player that times its own decisions.
struct Timed(Box<dyn Policy>, Duration, Duration, u32);

impl Policy for Timed {
    fn choose(&mut self, s: &State, legal: &[Action]) -> Action {
        let t = Instant::now();
        let a = self.0.choose(s, legal);
        let took = t.elapsed();
        self.1 += took;
        self.2 = self.2.max(took);
        self.3 += 1;
        a
    }
    fn accepts(&mut self, s: &State, seat: usize, offer: usize) -> bool {
        self.0.accepts(s, seat, offer)
    }
}

fn seat<P: Policy + 'static>(p: P, hidden: bool) -> Box<dyn Policy> {
    if hidden {
        Box::new(Veiled(p))
    } else {
        Box::new(p)
    }
}

fn main() {
    let (mut boards, mut seed, mut seatings) = (200usize, 500_000u64, PAIRS);
    let (mut search, mut plain, mut net) = (Search::default(), false, None);
    let (mut hide, mut hide_against, mut mode) = (false, false, TradeMode::Full);
    let (mut judge, mut against_deep): (Option<Net>, bool) = (None, false);
    let mut rival: Option<Net> = None;
    let (mut stages, mut odds): (Stages, _) = (Vec::new(), [0.0; 2]);
    let mut threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().expect("the option needs a value");
        match flag.as_str() {
            "--boards" => boards = value().parse().unwrap(),
            "--seed" => seed = value().parse().unwrap(),
            "--solo" => seatings = SOLO,
            "--trio" => seatings = TRIO,
            "--veil" => hide = true,
            "--veil-against" => hide_against = true,
            "--no-trade" => mode = TradeMode::Disabled,
            "--threads" => threads = value().parse().unwrap(),
            "--house" => plain = true,
            "--against" => {
                let text = std::fs::read_to_string(value()).expect("cannot read the champion");
                net = Some(Net::parse(&text).expect("not a champion file").0);
            }
            "--judge" => {
                let text = std::fs::read_to_string(value()).expect("cannot read the judge");
                judge = Some(Net::parse(&text).expect("not a champion file").0);
                // The written worth of a site has no place in its units, and
                // the offers are the slow part.
                search.sites = [0; 3];
                search.offers = 8;
            }
            "--against-judge" => {
                let text = std::fs::read_to_string(value()).expect("cannot read the judge");
                rival = Some(Net::parse(&text).expect("not a champion file").0);
            }
            "--against-deep" => against_deep = true,
            "--playouts" => {
                let part = |s: &str| {
                    let (plans, times) = s.split_once(':').expect("PLANS:TIMES");
                    (plans.parse().unwrap(), times.parse().unwrap())
                };
                stages = value().split(',').map(part).collect();
            }
            "--odds" => {
                let v: Vec<f64> = value().split(',').map(|n| n.parse().unwrap()).collect();
                odds = v.try_into().expect("two numbers");
            }
            "--offers" => search.offers = value().parse().unwrap(),
            "--no-handover" => search.handover = false,
            "--depth" => search.depth = value().parse::<u8>().unwrap().max(1),
            "--beam" => search.beam = value().parse().unwrap(),
            "--setup" => search.setup_beam = value().parse().unwrap(),
            "--flat-roll" => search.dice = false,
            "--sites" => {
                let v: Vec<i32> = value().split(',').map(|n| n.parse().unwrap()).collect();
                search.sites = v.try_into().expect("three numbers");
            }
            other => panic!("unknown option {other}"),
        }
    }

    if !stages.is_empty() {
        assert!(
            hide && judge.is_some(),
            "--playouts needs --judge and --veil"
        );
        assert!(odds[0] > 0.0, "--playouts needs --odds");
    }

    let next = AtomicUsize::new(0);
    let play = |board: u64, seats: &[bool; 4]| {
        let mut ps: Vec<Timed> = (0..4)
            .map(|i| {
                // Off the board's own stream, or the ties would track the dice.
                let s = (board * 31 + i as u64) ^ 0x9E37_79B9_7F4A_7C15;
                let p: Box<dyn Policy> = match (seats[i], plain, &net) {
                    (true, false, _) if !stages.is_empty() => {
                        let net = judge.clone().unwrap();
                        let p = Playouts::new(net, s, search, odds, stages.clone());
                        seat(p, true)
                    }
                    (true, false, _) if judge.is_some() => seat(
                        DeepHeuristic::with_net(judge.clone().unwrap(), s, search),
                        hide,
                    ),
                    (false, ..) if rival.is_some() => seat(
                        DeepHeuristic::with_net(rival.clone().unwrap(), s, search),
                        hide_against,
                    ),
                    (false, ..) if against_deep => seat(DeepHeuristic::new(s), hide_against),
                    (true, false, _) => seat(DeepHeuristic::with_search(s, search), hide),
                    (false, _, Some(n)) => seat(DeepNetPolicy::new(n.clone(), s), hide_against),
                    (mine, ..) => seat(Heuristic::new(s), if mine { hide } else { hide_against }),
                };
                Timed(p, Duration::ZERO, Duration::ZERO, 0)
            })
            .collect();
        let mut state = State::new(4, board).with_trade_mode(mode);
        if net.is_some() || judge.is_some() {
            // The market a champion is seated in.
            state = state.with_ask_allowance(3);
            state.offer_shapes = OfferShapes::Mixed {
                give: Some(2),
                want: 2,
            };
        }
        let (mut legal, mut winner) = (Vec::new(), None);
        for _ in 0..20_000 {
            if let Phase::GameOver { winner: w } = state.phase {
                winner = Some(seats[w as usize]);
                break;
            }
            state.legal_into(&mut legal);
            let a = ps[state.decider() as usize].choose(&state, &legal);
            state.apply(a).expect("a bot chose an illegal move");
            let mut all: Vec<&mut dyn Policy> =
                ps.iter_mut().map(|p| p as &mut dyn Policy).collect();
            settle_market(&mut state, &mut all);
        }
        let mine = ps.iter().zip(seats).filter(|(_, m)| **m);
        let cost = mine.fold((Duration::ZERO, Duration::ZERO, 0), |c, (p, _)| {
            (c.0 + p.1, c.1.max(p.2), c.2 + p.3)
        });
        (winner, cost)
    };
    let worker = || {
        let mut out = Vec::new();
        loop {
            let b = next.fetch_add(1, Ordering::Relaxed);
            if b >= boards {
                return out;
            }
            let games: Vec<_> = (seatings.iter())
                .map(|s| play(seed + b as u64, s))
                .collect();
            out.push(games);
        }
    };
    let results: Vec<_> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|_| s.spawn(worker)).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });

    let n = results.len() as f64;
    let even = seatings[0].iter().filter(|m| **m).count() as f64 / 4.0;
    let (mut unfinished, mut took, mut worst, mut moves) =
        (0, Duration::ZERO, Duration::ZERO, 0u32);
    let shares: Vec<f64> = (results.iter())
        .map(|games| {
            let mut won = 0.0;
            for (w, c) in games {
                unfinished += u32::from(w.is_none());
                won += w.map_or(even, |mine| f64::from(u8::from(mine)));
                took += c.0;
                worst = worst.max(c.1);
                moves += c.2;
            }
            won / games.len() as f64
        })
        .collect();
    let mean = shares.iter().sum::<f64>() / n;
    let var = shares.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let half = 1.96 * (var / n).sqrt();
    println!(
        "{:.1}% [{:.1}, {:.1}] of {} games ({:.0}% is even), {unfinished} unfinished; \
         {:.0} us a move, worst {:.1} ms",
        100.0 * mean,
        100.0 * (mean - half),
        100.0 * (mean + half),
        results.len() * seatings.len(),
        100.0 * even,
        took.as_secs_f64() * 1e6 / f64::from(moves.max(1)),
        worst.as_secs_f64() * 1e3,
    );
}
