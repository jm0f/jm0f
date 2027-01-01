//! How strong is the planner, as the lobby seats it?
//!
//! ```text
//! cargo run --release -p carranta-llm --example planner -- \
//!     --against racer --boards 200 [--solo] [--seed N] [--threads N]
//! ```
//!
//! `--against` is `racer` (bot 1798 opening by the race, the default bot),
//! `house`, or a champion file played a ply deep, or without looking ahead with
//! `--flat`, as the exploiter gen-642 always has been. Two against two over all six
//! seatings of a board, or `--solo` from all four chairs against three. A board
//! is one observation, so the interval is over boards.
//!
//! `--race` has the planner open by the race to ten points, and plays the same
//! boards without it too, to say what that is worth. With `--against planner`
//! the two meet each other instead.
//!
//! `--playouts 6:6,3:12` measures the default bot, which opens by the race, when
//! it also plays its best plans on before taking one. `--against default` seats
//! the default bot itself; against anybody else the same boards are played by
//! the default bot too, and the difference is told. `--within MS` stops a move's
//! play-outs at that time, as the lobby does, and tells how often it had to.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::Duration;

use carranta_bot::deep::Search;
use carranta_bot::net::Net;
use carranta_bot::policy_net::{DeepNetPolicy, NetPolicy};
use carranta_bot::{Heuristic, Policy, settle_market};
use carranta_core::Action;
use carranta_core::state::{OfferShapes, Phase, State, TradeMode};
use carranta_llm::planner::Planner;
use carranta_llm::race_opening;

use carranta_llm::playouts::{Playouts, Stages};
use carranta_llm::veil::Veiled;

/// What the planner's score is worth in wins, as it was taught with.
const ODDS: [f64; 2] = [0.051719572257484685, -2.3354781023058813];

const PAIRS: [[bool; 4]; 6] = [
    [true, true, false, false],
    [true, false, true, false],
    [true, false, false, true],
    [false, true, true, false],
    [false, true, false, true],
    [false, false, true, true],
];

/// The same opening comes up in many of the games on a board.
type Known = Mutex<HashMap<(u8, [u64; 4], [u128; 4]), Action>>;

/// Adds up the decisions played on and those that ran out of time.
struct Counted<'a>(Veiled<Playouts>, &'a [AtomicU32; 2]);

impl Policy for Counted<'_> {
    fn choose(&mut self, s: &State, legal: &[Action]) -> Action {
        self.0.choose(s, legal)
    }

    fn accepts(&mut self, s: &State, seat: usize, offer: usize) -> bool {
        self.0.accepts(s, seat, offer)
    }
}

impl Drop for Counted<'_> {
    fn drop(&mut self) {
        let p = &self.0.0;
        self.1[0].fetch_add(p.counts[0], Ordering::Relaxed);
        self.1[1].fetch_add(p.cut, Ordering::Relaxed);
    }
}

/// Opens by the race and then plays as what it holds.
struct Racer<'a>(Box<dyn Policy + 'a>, &'a Known);

impl Policy for Racer<'_> {
    fn choose(&mut self, s: &State, legal: &[Action]) -> Action {
        let setup = matches!(
            s.phase,
            Phase::SetupSettlement { .. } | Phase::SetupRoad { .. }
        );
        if !setup || legal.len() < 2 {
            return self.0.choose(s, legal);
        }
        let key = (s.decider(), s.settlements, s.roads.map(u128::from));
        if let Some(&a) = self.1.lock().unwrap().get(&key) {
            return a;
        }
        let a = race_opening(s, s.decider() as usize, legal);
        self.1.lock().unwrap().insert(key, a);
        a
    }

    fn accepts(&mut self, s: &State, seat: usize, offer: usize) -> bool {
        self.0.accepts(s, seat, offer)
    }
}

fn load(path: &str) -> Net {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Net::parse(&text).expect("a network").0
}

fn main() {
    let (mut boards, mut seed, mut threads, mut solo) = (200usize, 15_000_000u64, 2usize, false);
    let (mut against, mut flat, mut race) = (String::from("racer"), false, false);
    let (mut stages, mut within) = (Stages::new(), None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().expect("a value");
        match a.as_str() {
            "--solo" => solo = true,
            "--flat" => flat = true,
            "--race" => race = true,
            "--against" => against = v(),
            "--within" => within = Some(Duration::from_millis(v().parse().unwrap())),
            "--playouts" => {
                let part = |s: &str| {
                    let (plans, times) = s.split_once(':').expect("PLANS:TIMES");
                    (plans.parse().unwrap(), times.parse().unwrap())
                };
                stages = v().split(',').map(part).collect();
            }
            "--boards" => boards = v().parse().unwrap(),
            "--seed" => seed = v().parse().unwrap(),
            "--threads" => threads = v().parse().unwrap(),
            other => panic!("unknown option {other}"),
        }
    }
    let planner = load("bots/planner-4.net");
    let (on, default) = (!stages.is_empty(), against == "default");
    assert!(
        !(on && race),
        "the play-outs player always opens by the race"
    );
    // The planner's own search, as the lobby seats it.
    let search = Search {
        sites: [0; 3],
        offers: 8,
        ..Search::default()
    };
    let field = match against.as_str() {
        "house" | "planner" | "default" => None,
        "racer" => Some(load("bots/trained-1798.net")),
        file => Some(load(file)),
    };
    let next = AtomicUsize::new(0);
    let shares = Mutex::new(Vec::new());
    let counts = [AtomicU32::new(0), AtomicU32::new(0)];
    let board = |board: u64, new: bool, known: &Known| {
        let mut won = 0;
        let n = if solo { 4 } else { 6 };
        for k in 0..n {
            let mine = if solo {
                core::array::from_fn(|s| s == k)
            } else {
                PAIRS[k]
            };
            let mut seats: Vec<Box<dyn Policy + '_>> = (0..4)
                .map(|s| {
                    let own = board.wrapping_mul(31).wrapping_add(s as u64 + 1);
                    match &field {
                        _ if mine[s] && on && new => {
                            let net = planner.clone();
                            let mut p = Playouts::new(net, own, search, ODDS, stages.clone());
                            if let Some(limit) = within {
                                p = p.within(limit);
                            }
                            let p = Counted(Veiled(p), &counts);
                            Box::new(Racer(Box::new(p), known)) as Box<dyn Policy + '_>
                        }
                        // The default bot, as what is measured, as what that is
                        // measured against, or across the table.
                        _ if (mine[s] && (on || race && new)) || (!mine[s] && default) => {
                            let p = Planner::new(planner.clone(), own);
                            Box::new(Racer(Box::new(p), known)) as Box<dyn Policy + '_>
                        }
                        _ if mine[s] || against == "planner" => {
                            Box::new(Planner::new(planner.clone(), own))
                        }
                        None => Box::new(Heuristic::new(own)),
                        Some(n) if against == "racer" => {
                            let bot = DeepNetPolicy::new(n.clone(), own);
                            Box::new(Racer(Box::new(bot), known))
                        }
                        Some(n) if flat => Box::new(NetPolicy::new(n.clone(), own)),
                        Some(n) => Box::new(DeepNetPolicy::new(n.clone(), own)),
                    }
                })
                .collect();
            let winner = play(board, &mut seats).expect("games finish");
            won += usize::from(mine[winner as usize]);
        }
        won as f64 / n as f64
    };
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= boards {
                        break;
                    }
                    let (known, b) = (Known::default(), seed + i as u64);
                    let share = board(b, true, &known);
                    let twice = (race && against != "planner") || (on && !default);
                    let plain = twice.then(|| board(b, false, &known));
                    shares.lock().unwrap().push((share, plain));
                }
            });
        }
    });
    let shares = shares.into_inner().unwrap();
    let told = |what: &str, xs: Vec<f64>| {
        let n = xs.len() as f64;
        let mean = xs.iter().sum::<f64>() / n;
        let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
        let half = 1.96 * (var / n).sqrt();
        println!(
            "{what}: {:.1}% [{:.1}, {:.1}]",
            100.0 * mean,
            100.0 * (mean - half),
            100.0 * (mean + half)
        );
    };
    println!(
        "against {against}{}, {boards} boards, {} games each way, {}% is even",
        if solo { ", alone" } else { "" },
        boards * if solo { 4 } else { 6 },
        if solo { 25 } else { 50 },
    );
    let (name, other) = match (on, race) {
        (true, _) => ("with play-outs", "without"),
        (_, true) => ("race opening", "its own opening"),
        _ => ("planner", ""),
    };
    told(name, shares.iter().map(|x| x.0).collect());
    if shares.iter().any(|x| x.1.is_some()) {
        told(other, shares.iter().filter_map(|x| x.1).collect());
        let gain = shares.iter().filter_map(|x| Some(x.0 - x.1?));
        told("difference", gain.collect());
    }
    if let Some(limit) = within {
        let [all, cut] = counts.map(|c| c.into_inner());
        println!("{cut} of {all} decisions played on ran out of {limit:?}");
    }
}

fn play(board: u64, seats: &mut [Box<dyn Policy + '_>]) -> Option<u8> {
    let mut state = State::new(4, board)
        .with_trade_mode(TradeMode::Full)
        .with_offer_shapes(OfferShapes::Mixed {
            give: Some(2),
            want: 2,
        })
        .with_ask_allowance(3);
    let mut legal = Vec::new();
    for _ in 0..20_000 {
        if let Phase::GameOver { winner } = state.phase {
            return Some(winner);
        }
        state.legal_into(&mut legal);
        let a = seats[state.decider() as usize].choose(&state, &legal);
        state.apply(a).expect("a bot chose an illegal move");
        let mut all: Vec<&mut dyn Policy> = seats
            .iter_mut()
            .map(|p| &mut **p as &mut dyn Policy)
            .collect();
        settle_market(&mut state, &mut all);
    }
    None
}
