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

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use carranta_bot::net::Net;
use carranta_bot::policy_net::{DeepNetPolicy, NetPolicy};
use carranta_bot::{Heuristic, Policy, settle_market};
use carranta_core::Action;
use carranta_core::state::{OfferShapes, Phase, State, TradeMode};
use carranta_llm::planner::Planner;
use carranta_llm::race_opening;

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

struct Racer<'a>(DeepNetPolicy, &'a Known);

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
    let (mut against, mut flat) = (String::from("racer"), false);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut v = || args.next().expect("a value");
        match a.as_str() {
            "--solo" => solo = true,
            "--flat" => flat = true,
            "--against" => against = v(),
            "--boards" => boards = v().parse().unwrap(),
            "--seed" => seed = v().parse().unwrap(),
            "--threads" => threads = v().parse().unwrap(),
            other => panic!("unknown option {other}"),
        }
    }
    let planner = load("bots/planner-4.net");
    let field = match against.as_str() {
        "house" => None,
        "racer" => Some(load("bots/trained-1798.net")),
        file => Some(load(file)),
    };
    let next = AtomicUsize::new(0);
    let shares = Mutex::new(Vec::new());
    let board = |board: u64| {
        let known = Known::default();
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
                        _ if mine[s] => Box::new(Planner::new(planner.clone(), own)) as _,
                        None => Box::new(Heuristic::new(own)) as Box<dyn Policy>,
                        Some(n) if against == "racer" => {
                            Box::new(Racer(DeepNetPolicy::new(n.clone(), own), &known))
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
                    let share = board(seed + i as u64);
                    shares.lock().unwrap().push(share);
                }
            });
        }
    });
    let shares = shares.into_inner().unwrap();
    let n = shares.len() as f64;
    let mean = shares.iter().sum::<f64>() / n;
    let var = shares.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let half = 1.96 * (var / n).sqrt();
    println!(
        "against {against}{}: {:.1}% [{:.1}, {:.1}], {boards} boards, {} games, {}% is even",
        if solo { ", alone" } else { "" },
        100.0 * mean,
        100.0 * (mean - half),
        100.0 * (mean + half),
        boards * if solo { 4 } else { 6 },
        if solo { 25 } else { 50 },
    );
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
