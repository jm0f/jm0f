//! Is a trained bot better when it opens by the race to ten points?
//!
//! ```text
//! cargo run --release -p carranta-llm --example race_opening -- \
//!     --rounds 400 --out games.csv
//! ```
//!
//! The tests every released bot goes through, played by bot 1798 as it is and
//! by the same bot with its setup moves chosen by [`race_opening`]: two against
//! two over all six seatings of a board, and alone against three house bots
//! from all four chairs. Both play the same boards, so they can be paired.

use std::collections::HashMap;
use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use carranta_bot::net::Net;
use carranta_bot::policy_net::{DeepNetPolicy, NetPolicy};
use carranta_bot::{Heuristic, Policy, settle_market};
use carranta_core::Action;
use carranta_core::state::{OfferShapes, Phase, State, TradeMode};
use carranta_llm::race_opening;

const PAIRS: [[bool; 4]; 6] = [
    [true, true, false, false],
    [true, false, true, false],
    [true, false, false, true],
    [false, true, true, false],
    [false, true, false, true],
    [false, false, true, true],
];

/// Board, whose move, and everything placed so far.
type Placed = (u64, u8, [u64; 4], [u128; 4]);

/// The same opening comes up in many of the games on a board.
type Known = Mutex<HashMap<Placed, Action>>;

/// A bot whose setup moves are chosen by the race, and only those.
struct Racer<'a> {
    board: u64,
    known: &'a Known,
    bot: DeepNetPolicy,
    slowest: f64,
}

impl Policy for Racer<'_> {
    fn choose(&mut self, s: &State, legal: &[Action]) -> Action {
        let setup = matches!(
            s.phase,
            Phase::SetupSettlement { .. } | Phase::SetupRoad { .. }
        );
        if !setup || legal.len() < 2 {
            return self.bot.choose(s, legal);
        }
        let me = s.decider();
        let key = (self.board, me, s.settlements, s.roads.map(u128::from));
        if let Some(&a) = self.known.lock().unwrap().get(&key) {
            return a;
        }
        let began = Instant::now();
        let a = race_opening(s, me as usize, legal);
        self.known.lock().unwrap().insert(key, a);
        self.slowest = self.slowest.max(began.elapsed().as_secs_f64());
        a
    }

    fn accepts(&mut self, s: &State, seat: usize, offer: usize) -> bool {
        self.bot.accepts(s, seat, offer)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Who {
    Race,
    Regular,
    Bot1905,
    Bot1159,
    House,
    /// Plays without looking ahead, as in every earlier test against it.
    Specialist,
}

/// Name, challenger, field, and whether the challenger sits alone.
const TESTS: [(&str, Who, Who, bool); 11] = [
    ("1798", Who::Race, Who::Regular, false),
    ("1905", Who::Race, Who::Bot1905, false),
    ("1905", Who::Regular, Who::Bot1905, false),
    ("1159", Who::Race, Who::Bot1159, false),
    ("1159", Who::Regular, Who::Bot1159, false),
    ("house", Who::Race, Who::House, false),
    ("house", Who::Regular, Who::House, false),
    ("alone", Who::Race, Who::House, true),
    ("alone", Who::Regular, Who::House, true),
    ("642", Who::Race, Who::Specialist, false),
    ("642", Who::Regular, Who::Specialist, false),
];

fn load(path: &str) -> Net {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Net::parse(&text).expect("a network").0
}

fn main() {
    let (mut rounds, mut seed, mut threads) = (400usize, 4_000_000u64, 6usize);
    let mut out = String::from("games.csv");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let v = args.next().expect("a value");
        match a.as_str() {
            "--rounds" => rounds = v.parse().unwrap(),
            "--seed" => seed = v.parse().unwrap(),
            "--threads" => threads = v.parse().unwrap(),
            "--out" => out = v,
            other => panic!("unknown option {other}"),
        }
    }
    let n1798 = load("bots/trained-1798.net");
    let n1905 = load("bots/trained-1905.net");
    let n1159 = load("bots/trained-1159.net");
    let n642 = load("runs/neat-8/champions/gen-00642.net");

    let file = Mutex::new(std::io::BufWriter::new(
        std::fs::File::create(&out).unwrap(),
    ));
    writeln!(
        file.lock().unwrap(),
        "test,who,board,seating,c0,c1,c2,c3,winner,p0,p1,p2,p3"
    )
    .unwrap();
    let (next, slowest, began) = (AtomicUsize::new(0), Mutex::new(0.0f64), Instant::now());

    let known = Known::default();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    // Board by board, so that a run cut short is still paired.
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let (round, t) = (i / TESTS.len(), i % TESTS.len());
                    if round >= rounds {
                        break;
                    }
                    let board = seed + round as u64;
                    let (name, who, field, alone) = TESTS[t];
                    let mut rows = String::new();
                    for k in 0..if alone { 4 } else { 6 } {
                        let mine: [bool; 4] = if alone {
                            core::array::from_fn(|s| s == k)
                        } else {
                            PAIRS[k]
                        };
                        let mut racers: Vec<Option<Racer>> = Vec::new();
                        let mut others: Vec<Option<Box<dyn Policy>>> = Vec::new();
                        for (s, &m) in mine.iter().enumerate() {
                            let own = board.wrapping_mul(31).wrapping_add(s as u64 + 1);
                            let deep = |n: &Net| DeepNetPolicy::new(n.clone(), own);
                            let (mut r, mut o) = (None, None);
                            match if m { who } else { field } {
                                Who::Race => {
                                    r = Some(Racer {
                                        board,
                                        known: &known,
                                        bot: deep(&n1798),
                                        slowest: 0.0,
                                    });
                                }
                                Who::Regular => o = Some(Box::new(deep(&n1798)) as _),
                                Who::Bot1905 => o = Some(Box::new(deep(&n1905)) as _),
                                Who::Bot1159 => o = Some(Box::new(deep(&n1159)) as _),
                                Who::House => o = Some(Box::new(Heuristic::new(own)) as _),
                                Who::Specialist => {
                                    o = Some(Box::new(NetPolicy::new(n642.clone(), own)) as _);
                                }
                            }
                            racers.push(r);
                            others.push(o);
                        }
                        let end = {
                            let mut policies: Vec<&mut dyn Policy> = racers
                                .iter_mut()
                                .zip(others.iter_mut())
                                .map(|(r, o)| match (r, o) {
                                    (Some(r), _) => r as &mut dyn Policy,
                                    (_, Some(o)) => &mut **o as &mut dyn Policy,
                                    _ => unreachable!("every chair is taken"),
                                })
                                .collect();
                            play(board, &mut policies)
                        };
                        for r in racers.iter().flatten() {
                            let mut s = slowest.lock().unwrap();
                            *s = s.max(r.slowest);
                        }
                        let winner = match end.phase {
                            Phase::GameOver { winner } => i32::from(winner),
                            _ => -1,
                        };
                        let c = mine.map(u8::from);
                        let p: [u32; 4] = core::array::from_fn(|s| end.victory_points(s));
                        let label = if who == Who::Race { "race" } else { "regular" };
                        rows += &format!(
                            "{name},{label},{board},{k},{},{},{},{},{winner},{},{},{},{}\n",
                            c[0], c[1], c[2], c[3], p[0], p[1], p[2], p[3]
                        );
                    }
                    let mut f = file.lock().unwrap();
                    f.write_all(rows.as_bytes()).unwrap();
                    f.flush().unwrap();
                }
            });
        }
    });
    println!(
        "{rounds} boards in {:.0}s, slowest opening decision {:.2}s",
        began.elapsed().as_secs_f64(),
        slowest.lock().unwrap()
    );
}

fn play(board: u64, policies: &mut [&mut dyn Policy]) -> State {
    let mut state = State::new(4, board)
        .with_trade_mode(TradeMode::Full)
        .with_offer_shapes(OfferShapes::Mixed {
            give: Some(2),
            want: 2,
        })
        .with_ask_allowance(3);
    let mut legal = Vec::new();
    for _ in 0..20_000 {
        if matches!(state.phase, Phase::GameOver { .. }) {
            break;
        }
        state.legal_into(&mut legal);
        if legal.is_empty() {
            break;
        }
        let a = policies[state.decider() as usize].choose(&state, &legal);
        if state.apply(a).is_err() {
            break;
        }
        settle_market(&mut state, policies);
    }
    state
}
