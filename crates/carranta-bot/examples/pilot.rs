//! Teach a network to judge the positions a whole-turn search ends on.
//!
//! The search already takes the plan its own judge likes best, so its choices
//! hold nothing new for that judge. What does is what happens next: each plan
//! on the shortlist is followed by everybody playing on for a while, several
//! times over the same dice, and the network is fitted to how those turned out.
//!
//! ```text
//! pilot play  NET OUT  --games N                  finished games, for the odds
//! pilot odds  NET GAMES                           what a score is worth in wins
//!   play and plans take --field NET,..,house: in half the games one or two
//!   chairs go to these instead, and only NET's own chairs are learned from
//! pilot value NET OUT  --odds A,B --games-file F  a judge of who will win
//! pilot plans NET OUT  --odds A,B --leaf VALUE    shortlists, each played on and
//!                      --games N                  judged by it where play stops
//! pilot noise NET OUT  --odds A,B --games N       how far a label strays when it is
//!                      --labels N                 made again, one deck or many
//! pilot fit   NET OUT  --odds A,B --games-file F,.. --plans-file F,.. [--hidden N]
//! ```

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use carranta_bot::deep::{DeepHeuristic, Plan, Search};
use carranta_bot::features::{FEATURES, Pending, encode};
use carranta_bot::net::Net;
use carranta_bot::{Policy, settle_market};
use carranta_core::Action;
use carranta_core::rng::{Rng, Stream};
use carranta_core::state::{OfferShapes, Phase, State};

#[path = "../../carranta-llm/src/veil.rs"]
mod veil;
use veil::{Veiled, veil};

const KEEP: usize = 6;

fn table(seed: u64) -> State {
    let mut s = State::new(4, seed).with_ask_allowance(3);
    s.offer_shapes = OfferShapes::Mixed {
        give: Some(2),
        want: 2,
    };
    s
}

/// Who sits where: `None` is the network being taught, otherwise a place in the
/// field. Half the games are all its own, the rest give one or two chairs away.
fn guests(field: &[Option<Net>], seed: u64) -> [Option<usize>; 4] {
    let mut rng = Rng::new(seed ^ 0xF1E1D);
    let mut below = |n: usize| rng.below(carranta_core::rng::Stream::Dice, n as u32) as usize;
    let mut who = [None; 4];
    if !field.is_empty() && below(2) == 0 {
        for _ in 0..=below(2) {
            who[below(4)] = Some(below(field.len()));
        }
    }
    who
}

/// Four players in one search, each judging with its own network, or with the
/// house weights where the field has none.
fn seats(
    net: &Net,
    field: &[Option<Net>],
    who: &[Option<usize>; 4],
    seed: u64,
    search: Search,
) -> Vec<Veiled<DeepHeuristic>> {
    (0..4)
        .map(|i| {
            let s = (seed * 31 + i) ^ 0x9E37_79B9_7F4A_7C15;
            Veiled(match who[i as usize].map(|k| &field[k]) {
                None => DeepHeuristic::with_net(net.clone(), s, search),
                Some(Some(n)) => DeepHeuristic::with_net(n.clone(), s, search),
                Some(None) => {
                    let sites = Search::default().sites;
                    DeepHeuristic::with_search(s, Search { sites, ..search })
                }
            })
        })
        .collect()
}

/// The player that is measured, short of offers, which cost most of the time.
fn strong() -> Search {
    Search {
        sites: [0; 3],
        offers: 8,
        ..Search::default()
    }
}

/// The quick one that plays positions on.
fn quick() -> Search {
    Search {
        depth: 2,
        beam: 4,
        setup_beam: 0,
        dice: false,
        sites: [0; 3],
        offers: 2,
        ..Search::default()
    }
}

fn advance(s: &mut State, bots: &mut [Veiled<DeepHeuristic>], legal: &mut Vec<Action>) {
    s.legal_into(legal);
    let a = bots[s.decider() as usize].choose(s, legal);
    s.apply(a).expect("a bot chose an illegal move");
    settle(s, bots);
}

fn settle(s: &mut State, bots: &mut [Veiled<DeepHeuristic>]) {
    let mut all: Vec<&mut dyn Policy> = bots.iter_mut().map(|b| b as &mut dyn Policy).collect();
    settle_market(s, &mut all);
}

fn over(s: &State) -> Option<usize> {
    match s.phase {
        Phase::GameOver { winner } => Some(winner as usize),
        _ => None,
    }
}

fn setting_up(s: &State) -> bool {
    matches!(
        s.phase,
        Phase::SetupSettlement { .. } | Phase::SetupRoad { .. }
    )
}

fn see(s: &State, me: usize) -> [f64; FEATURES] {
    encode(&veil(s, me), me, Pending::default())
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// `me`'s chances once it has finished `turns` more turns of its own.
fn play_on(
    mut s: State,
    me: usize,
    turns: u32,
    net: &Net,
    odds: [f64; 2],
    bots: &mut [Veiled<DeepHeuristic>],
) -> f64 {
    let (mut legal, mut done) = (Vec::new(), 0);
    for _ in 0..2_000 {
        if let Some(w) = over(&s) {
            return f64::from(u8::from(w == me));
        }
        let was = s.to_act as usize;
        advance(&mut s, bots, &mut legal);
        if !setting_up(&s) && was == me && s.to_act as usize != me && over(&s).is_none() {
            done += 1;
            if done == turns {
                break;
            }
        }
    }
    sigmoid(odds[0] * net.eval(&see(&s, me)[..net.inputs()]) + odds[1])
}

/// The position with its luck still to come dealt afresh: the dice, the steals
/// and the order of the cards nobody has bought. The real order is no more
/// likely than another, and a play-out that kept it would draw the same card
/// every time.
fn redeal(s: &State, seed: u64) -> State {
    let mut n = *s;
    n.rng = Rng::new(seed);
    let left = n.dev_drawn as usize;
    n.rng.shuffle(Stream::DevDeck, &mut n.dev_deck[left..]);
    n
}

/// The position `plan` leads to.
fn carry_out(mut n: State, plan: &Plan) -> State {
    // A card the seat had miscounted can spoil a plan partway; what is left of
    // it still stands.
    for &a in &plan.moves {
        if n.apply(a).is_err() {
            break;
        }
    }
    if plan.ends_turn && over(&n).is_none() {
        let _ = n.apply(Action::EndTurn);
    }
    n
}

/// Floats on disk, every record the same length.
fn put(out: &Mutex<std::fs::File>, rows: &[f32]) {
    let bytes: Vec<u8> = rows.iter().flat_map(|x| x.to_le_bytes()).collect();
    out.lock().unwrap().write_all(&bytes).unwrap();
}

fn get(path: &str) -> Vec<f32> {
    let mut b = Vec::new();
    std::fs::File::open(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .read_to_end(&mut b)
        .unwrap();
    b.chunks_exact(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect()
}

/// Several files as one, their numbering kept apart. `numbered` is how many of
/// a row's first fields are numbers; a game keeps its place modulo five.
fn get_all(paths: &str, row: usize, numbered: usize) -> Vec<f32> {
    let mut all = Vec::new();
    for (k, path) in paths.split(',').enumerate() {
        let mut rows = get(path);
        for r in rows.chunks_exact_mut(row) {
            for n in &mut r[..numbered] {
                *n += 1_000_000.0 * k as f32;
            }
        }
        all.extend(rows);
    }
    all
}

/// A finished game's position: game, won, what was seen.
const GAME_ROW: usize = 2 + FEATURES;
/// A plan: decision, game, kind, chances, what was seen.
const PLAN_ROW: usize = 4 + FEATURES;

/// A network laid out for taking gradients.
#[derive(Clone)]
struct Graph {
    links: Vec<(usize, usize, f64)>,
    /// Nodes past the inputs and bias, each after all it reads; output last.
    order: Vec<usize>,
    into: Vec<Vec<usize>>,
    out: usize,
}

impl Graph {
    fn new(links: Vec<(u32, u32, f64)>) -> Graph {
        let out = FEATURES + 1;
        let n = links.iter().map(|l| l.0.max(l.1)).max().unwrap() as usize + 1;
        let links: Vec<_> = (links.iter())
            .map(|&(a, b, w)| (a as usize, b as usize, w))
            .collect();
        let mut into = vec![Vec::new(); n.max(out + 1)];
        for (i, l) in links.iter().enumerate() {
            into[l.1].push(i);
        }
        fn visit(
            v: usize,
            links: &[(usize, usize, f64)],
            into: &[Vec<usize>],
            seen: &mut HashSet<usize>,
            order: &mut Vec<usize>,
        ) {
            if v <= FEATURES || !seen.insert(v) {
                return;
            }
            for &l in &into[v] {
                visit(links[l].0, links, into, seen, order);
            }
            order.push(v);
        }
        let (mut seen, mut order) = (HashSet::new(), Vec::new());
        visit(out, &links, &into, &mut seen, &mut order);
        Graph {
            links,
            order,
            into,
            out,
        }
    }

    fn forward(&self, x: &[f32], v: &mut [f64]) -> f64 {
        for (a, b) in v.iter_mut().zip(x) {
            *a = f64::from(*b);
        }
        v[FEATURES] = 1.0;
        for &n in &self.order {
            let sum: f64 = self.into[n]
                .iter()
                .map(|&l| v[self.links[l].0] * self.links[l].2)
                .sum();
            v[n] = if n == self.out {
                sum
            } else {
                sum / (1.0 + sum.abs())
            };
        }
        v[self.out]
    }

    /// Add `d` times the output's gradient to `g`.
    fn backward(&self, v: &[f64], d: f64, e: &mut [f64], g: &mut [f64]) {
        e.fill(0.0);
        e[self.out] = d;
        for &n in self.order.iter().rev() {
            // For y = s / (1 + |s|), dy/ds is (1 - |y|) squared.
            let slope = if n == self.out {
                1.0
            } else {
                (1.0 - v[n].abs()).powi(2)
            };
            let d = e[n] * slope;
            for &l in &self.into[n] {
                g[l] += d * v[self.links[l].0];
                e[self.links[l].0] += d * self.links[l].2;
            }
        }
    }

    fn net(&self) -> Net {
        let links: Vec<_> = (self.links.iter())
            .map(|&(a, b, w)| (a as u32, b as u32, w))
            .collect();
        Net::assemble(FEATURES, &links).expect("the graph has no cycles")
    }
}

/// One decision's plans: (chances, seen).
type Shortlist<'a> = Vec<(f64, &'a [f32])>;

/// Mean chances of the plan the network would take, and the squared error of
/// its differences, over `lists`.
fn mark(g: &Graph, odds: [f64; 2], lists: &[Shortlist]) -> (f64, f64) {
    let mut v = vec![0.0; g.into.len()];
    let (mut took, mut err, mut n) = (0.0, 0.0, 0.0);
    for l in lists {
        let p: Vec<f64> = (l.iter())
            .map(|(_, x)| sigmoid(odds[0] * g.forward(x, &mut v) + odds[1]))
            .collect();
        let best = (0..p.len()).max_by(|&a, &b| p[a].total_cmp(&p[b])).unwrap();
        let k = l.len() as f64;
        let (pm, tm) = (
            p.iter().sum::<f64>() / k,
            l.iter().map(|t| t.0).sum::<f64>() / k,
        );
        took += l[best].0;
        for (p, t) in p.iter().zip(l) {
            err += ((p - pm) - (t.0 - tm)).powi(2);
            n += 1.0;
        }
    }
    (took / lists.len() as f64, (err / n).sqrt())
}

/// Log loss over finished games.
fn log_loss(g: &Graph, odds: [f64; 2], rows: &[&[f32]]) -> f64 {
    let mut v = vec![0.0; g.into.len()];
    let sum: f64 = (rows.iter())
        .map(|r| {
            let p = sigmoid(odds[0] * g.forward(&r[2..], &mut v) + odds[1]).clamp(1e-6, 1.0 - 1e-6);
            if r[1] > 0.5 { -p.ln() } else { -(1.0 - p).ln() }
        })
        .sum();
    sum / rows.len() as f64
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| {
        let i = args.iter().position(|a| a == name)?;
        args.get(i + 1).cloned()
    };
    let num = |name: &str, or: f64| opt(name).map_or(or, |v| v.parse().expect("a number"));
    let text = std::fs::read_to_string(&args[1]).expect("cannot read the network");
    let (net, generation) = Net::parse(&text).expect("not a network file");
    assert_eq!(net.inputs(), FEATURES);
    let odds: [f64; 2] = opt("--odds").map_or([1.0, 0.0], |v| {
        let v: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect();
        v.try_into().expect("two numbers")
    });
    let read = |f: &str| {
        let t = std::fs::read_to_string(f).expect("cannot read a network");
        Net::parse(&t).expect("not a network file").0
    };
    let field: Vec<Option<Net>> = opt("--field").map_or(Vec::new(), |v| {
        v.split(',')
            .map(|f| (f != "house").then(|| read(f)))
            .collect()
    });
    let games = num("--games", 100.0) as u64;
    let seed = num("--seed", 2_000_000.0) as u64;
    let threads = num("--threads", 5.0) as usize;
    let next = AtomicU64::new(0);
    let each_game = |work: &(dyn Fn(u64) + Sync)| {
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    loop {
                        let g = next.fetch_add(1, Ordering::Relaxed);
                        if g >= games {
                            break;
                        }
                        work(g);
                    }
                });
            }
        });
    };

    match args[0].as_str() {
        "play" => {
            let out = Mutex::new(std::fs::File::create(&args[2]).unwrap());
            each_game(&|g| {
                let mut s = table(seed + g);
                let who = guests(&field, seed + g);
                let mut bots = seats(&net, &field, &who, seed + g, strong());
                let (mut legal, mut rows) = (Vec::new(), Vec::new());
                for _ in 0..20_000 {
                    if over(&s).is_some() {
                        break;
                    }
                    let (was, early) = (s.to_act as usize, setting_up(&s));
                    advance(&mut s, &mut bots, &mut legal);
                    if !early
                        && who[was].is_none()
                        && s.to_act as usize != was
                        && over(&s).is_none()
                    {
                        rows.push((was, see(&s, was)));
                    }
                }
                let Some(w) = over(&s) else { return };
                let mut flat = Vec::new();
                for (me, x) in &rows {
                    flat.push(g as f32);
                    flat.push(f32::from(u8::from(*me == w)));
                    flat.extend(x.iter().map(|&v| v as f32));
                }
                put(&out, &flat);
            });
        }
        "odds" => {
            // Two numbers, by Newton's method.
            let data = get(&args[2]);
            let xs: Vec<(f64, f64)> = (data.chunks_exact(GAME_ROW))
                .map(|r| {
                    let x: Vec<f64> = r[2..].iter().map(|&v| f64::from(v)).collect();
                    (net.eval(&x), f64::from(r[1]))
                })
                .collect();
            let n = xs.len() as f64;
            let m = xs.iter().map(|x| x.0).sum::<f64>() / n;
            let sd = (xs.iter().map(|x| (x.0 - m).powi(2)).sum::<f64>() / n).sqrt();
            let (mut a, mut b) = (0.0, 0.0);
            for _ in 0..30 {
                let (mut ga, mut gb, mut haa, mut hab, mut hbb) = (0.0, 0.0, 1e-9, 0.0, 1e-9);
                for &(x, y) in &xs {
                    let x = (x - m) / sd;
                    let p = sigmoid(a * x + b);
                    let w = p * (1.0 - p);
                    ga += (p - y) * x;
                    gb += p - y;
                    haa += w * x * x;
                    hab += w * x;
                    hbb += w;
                }
                let det = haa * hbb - hab * hab;
                a -= (hbb * ga - hab * gb) / det;
                b -= (haa * gb - hab * ga) / det;
            }
            eprintln!("{} positions, score {m:.2} +/- {sd:.2}", xs.len());
            println!("{},{}", a / sd, b - a * m / sd);
        }
        "plans" => {
            let out = Mutex::new(std::fs::File::create(&args[2]).unwrap());
            let (turns, times) = (num("--turns", 2.0) as u32, num("--times", 8.0) as u64);
            let share = num("--share", 0.12);
            let leaf = opt("--leaf").map_or(net.clone(), |f| {
                let t = std::fs::read_to_string(f).expect("cannot read the leaf judge");
                Net::parse(&t).expect("not a network file").0
            });
            let decision = AtomicU64::new(0);
            each_game(&|g| {
                let mut s = table(seed + g);
                let who = guests(&field, seed + g);
                let mut bots = seats(&net, &field, &who, seed + g, strong());
                let planner = DeepHeuristic::with_net(net.clone(), 1, strong());
                let mut runners = seats(&net, &field, &who, seed + g + 7, quick());
                let mut pick = Rng::new(seed + g);
                let mut legal = Vec::new();
                for _ in 0..20_000 {
                    if over(&s).is_some() {
                        break;
                    }
                    let me = s.decider() as usize;
                    let draw = pick.below(carranta_core::rng::Stream::Dice, 1000);
                    if who[me].is_none() && f64::from(draw) < 1000.0 * share {
                        let kind = match s.phase {
                            Phase::Action => 0.0,
                            Phase::MoveRobber { .. } => 1.0,
                            _ => 2.0,
                        };
                        let plans = planner.plans(&veil(&s, me), me, KEEP);
                        let mut rows = Vec::new();
                        let d = decision.fetch_add(1, Ordering::Relaxed);
                        for p in &plans {
                            let mut sum = 0.0;
                            for t in 0..times {
                                // The same dice and deck under every plan.
                                let luck = (seed + g) * 1009 + d * 64 + t;
                                let n = carry_out(redeal(&s, luck), p);
                                sum += play_on(n, me, turns, &leaf, odds, &mut runners);
                            }
                            rows.extend([d as f32, g as f32, kind, (sum / times as f64) as f32]);
                            rows.extend(p.seen.iter().map(|&v| v as f32));
                        }
                        if plans.len() > 1 {
                            put(&out, &rows);
                        }
                    }
                    advance(&mut s, &mut bots, &mut legal);
                }
            });
        }
        "noise" => {
            // The same decisions labelled over and over, each time both ways
            // on the same dice: every play-out on one deck, as the labels were
            // first made, and every play-out on its own. The one deck is a new
            // shuffle each time, which is what the real one is to whoever has
            // not seen it. Rows: game, decision, plan, whether it buys a card,
            // label, then the two values.
            let out = Mutex::new(std::fs::File::create(&args[2]).unwrap());
            let (turns, times) = (num("--turns", 2.0) as u32, num("--times", 12.0) as u64);
            let (share, labels) = (num("--share", 0.02), num("--labels", 8.0) as u64);
            each_game(&|g| {
                let mut s = table(seed + g);
                let who = guests(&field, seed + g);
                let mut bots = seats(&net, &field, &who, seed + g, strong());
                let planner = DeepHeuristic::with_net(net.clone(), 1, strong());
                let mut runners = seats(&net, &field, &who, seed + g + 7, quick());
                let mut pick = Rng::new(seed + g);
                let (mut legal, mut rows, mut d) = (Vec::new(), String::new(), 0);
                for _ in 0..20_000 {
                    if over(&s).is_some() {
                        break;
                    }
                    let me = s.decider() as usize;
                    let draw = pick.below(Stream::Dice, 1000);
                    if who[me].is_none() && f64::from(draw) < 1000.0 * share {
                        let plans = planner.plans(&veil(&s, me), me, KEEP);
                        d += 1;
                        for l in 0..labels {
                            let luck = ((seed + g) * 1009 + d) * 4096 + l * times;
                            let one = redeal(&s, luck ^ 0xDECC).dev_deck;
                            for (k, p) in plans.iter().enumerate() {
                                let mut sums = [0.0; 2];
                                for t in 0..times {
                                    let many = redeal(&s, luck + t);
                                    let fixed = State {
                                        dev_deck: one,
                                        ..many
                                    };
                                    for (sum, n) in sums.iter_mut().zip([fixed, many]) {
                                        let n = carry_out(n, p);
                                        *sum += play_on(n, me, turns, &net, odds, &mut runners);
                                    }
                                }
                                let buys = u8::from(p.moves.contains(&Action::BuyDev));
                                let [a, b] = sums.map(|x| x / times as f64);
                                rows += &format!("{g},{d},{k},{buys},{l},{a},{b}\n");
                            }
                        }
                    }
                    advance(&mut s, &mut bots, &mut legal);
                }
                out.lock().unwrap().write_all(rows.as_bytes()).unwrap();
            });
        }
        "fit" | "value" => {
            // A judge of who will win learns from finished games alone.
            let value = args[0] == "value";
            let mut links: Vec<(u32, u32, f64)> = (text.lines())
                .filter_map(|l| {
                    let f: Vec<&str> = l.split_whitespace().collect();
                    (f.first() == Some(&"link")).then(|| {
                        (
                            f[1].parse().unwrap(),
                            f[2].parse().unwrap(),
                            f[3].parse().unwrap(),
                        )
                    })
                })
                .collect();
            let hidden = num("--hidden", 0.0) as u32;
            if hidden > 0 {
                // Silent at first: the new nodes reach the output at zero.
                let mut rng = Rng::new(7);
                let mut small =
                    || f64::from(rng.below(carranta_core::rng::Stream::Dice, 2001)) / 1000.0 - 1.0;
                let out = Net::output_id(FEATURES);
                let first = links.iter().map(|l| l.0.max(l.1)).max().unwrap() + 1;
                for h in first..first + hidden {
                    for i in 0..=FEATURES as u32 {
                        links.push((i, h, 0.3 * small()));
                    }
                    links.push((h, out, 0.0));
                }
                for i in 0..FEATURES as u32 {
                    if !links.iter().any(|l| l.0 == i && l.1 == out) {
                        links.push((i, out, 0.0));
                    }
                }
            }
            let mut g = Graph::new(links);
            let finished = get_all(&opt("--games-file").expect("--games-file"), GAME_ROW, 1);
            let plans = opt("--plans-file").map_or(Vec::new(), |f| get_all(&f, PLAN_ROW, 2));
            assert!(value || !plans.is_empty(), "--plans-file");

            // Whole games are held back, so nothing is marked on a game it saw.
            let held = |game: f32| (game as u64).is_multiple_of(5);
            let mut by: HashMap<u32, (bool, f32, Shortlist)> = HashMap::new();
            for r in plans.chunks_exact(PLAN_ROW) {
                by.entry(r[0] as u32)
                    .or_insert((held(r[1]), r[2], Vec::new()))
                    .2
                    .push((f64::from(r[3]), &r[4..]));
            }
            let mut ids: Vec<u32> = by.keys().copied().collect();
            ids.sort_unstable();
            let (mut train, mut test) = (Vec::new(), Vec::new());
            for i in ids {
                let (h, _, l) = by.remove(&i).unwrap();
                if h { &mut test } else { &mut train }.push(l);
            }
            let rows: Vec<&[f32]> = finished.chunks_exact(GAME_ROW).collect();
            let (games_test, games_train): (Vec<&[f32]>, Vec<&[f32]>) =
                rows.iter().partition(|r| held(r[0]));
            let x: Vec<f64> = rows[0][2..].iter().map(|&v| f64::from(v)).collect();
            let mut v = vec![0.0; g.into.len()];
            assert!((g.forward(&rows[0][2..], &mut v) - net.eval(&x)).abs() < 1e-6);

            let show = |g: &Graph, at: usize| {
                if value {
                    let loss = log_loss(g, odds, &games_test);
                    println!("epoch {at:3}  log loss {loss:.4}");
                    return (0.0, loss);
                }
                let (took, err) = mark(g, odds, &test);
                println!(
                    "epoch {at:3}  plan taken wins {:.3}%  difference error {:.4}  log loss {:.4}",
                    100.0 * took,
                    err,
                    log_loss(g, odds, &games_test)
                );
                (took, err)
            };
            println!(
                "{} shortlists to learn from, {} held back; {} and {} game positions; {} links",
                train.len(),
                test.len(),
                games_train.len(),
                games_test.len(),
                g.links.len()
            );
            if !value {
                let best_possible: f64 = (test.iter())
                    .map(|l| l.iter().map(|p| p.0).fold(0.0, f64::max))
                    .sum::<f64>()
                    / test.len() as f64;
                println!(
                    "best on each shortlist, luck included: {:.3}%",
                    100.0 * best_possible
                );
            }
            let (_, mut best_err) = show(&g, 0);
            let (start, mut best) = (g.clone(), g.clone());
            let (rate, pull, outcome) = (
                num("--rate", 0.01),
                num("--pull", 1e-5),
                num("--outcome", if value { 1.0 } else { 0.05 }),
            );
            let n = g.links.len();
            let (mut m1, mut m2, mut step) = (vec![0.0; n], vec![0.0; n], 0);
            let mut rng = Rng::new(11);
            let mut e = vec![0.0; g.into.len()];
            let mut at: Vec<usize> = (0..train.len()).collect();
            let (mut cursor, batch) = (0, 64);
            for epoch in 1..=num("--epochs", 40.0) as usize {
                for i in (1..at.len()).rev() {
                    at.swap(
                        i,
                        rng.below(carranta_core::rng::Stream::Dice, i as u32 + 1) as usize,
                    );
                }
                let rounds: Vec<&[usize]> = if value {
                    vec![&[]; 500]
                } else {
                    at.chunks(batch).collect()
                };
                for chunk in rounds {
                    let mut grad = vec![0.0; n];
                    for &i in chunk {
                        let l = &train[i];
                        let k = l.len() as f64;
                        let p: Vec<f64> = (l.iter())
                            .map(|(_, x)| sigmoid(odds[0] * g.forward(x, &mut v) + odds[1]))
                            .collect();
                        let gap = (p.iter().sum::<f64>() - l.iter().map(|t| t.0).sum::<f64>()) / k;
                        for ((t, x), p) in l.iter().zip(&p) {
                            // Mostly the differences, a little of the level.
                            let d = (p - t - gap) + 0.1 * gap;
                            g.forward(x, &mut v);
                            let d = 200.0 * d * p * (1.0 - p) * odds[0] / (k * chunk.len() as f64);
                            g.backward(&v, d, &mut e, &mut grad);
                        }
                    }
                    for _ in 0..256 {
                        // A stride coprime with the count walks every row.
                        cursor = (cursor + 7919) % games_train.len();
                        let r = games_train[cursor];
                        let p = sigmoid(odds[0] * g.forward(&r[2..], &mut v) + odds[1]);
                        let d = outcome * (p - f64::from(r[1])) * odds[0] / 256.0;
                        g.backward(&v, d, &mut e, &mut grad);
                    }
                    step += 1;
                    for i in 0..n {
                        let d = grad[i] + pull * (g.links[i].2 - start.links[i].2);
                        m1[i] = 0.9 * m1[i] + 0.1 * d;
                        m2[i] = 0.999 * m2[i] + 0.001 * d * d;
                        let a = m1[i] / (1.0 - 0.9f64.powi(step));
                        let b = m2[i] / (1.0 - 0.999f64.powi(step));
                        g.links[i].2 -= rate * a / (b.sqrt() + 1e-8);
                    }
                }
                let quiet = epoch % 5 != 0 && !value;
                let err = if quiet {
                    mark(&g, odds, &test).1
                } else {
                    show(&g, epoch).1
                };
                if err < best_err {
                    best_err = err;
                    best = g.clone();
                }
            }
            print!("kept: ");
            show(&best, 0);
            std::fs::write(&args[2], best.net().show_from(generation, "search-pilot")).unwrap();
        }
        other => panic!("unknown step {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A position partway through the deck.
    fn midgame() -> State {
        let mut s = table(32);
        s.dev_drawn = 9;
        s
    }

    #[test]
    fn each_play_out_shuffles_the_cards_nobody_has_bought() {
        let s = midgame();
        let left = s.dev_drawn as usize;
        let sorted = |d: &[_]| {
            let mut v: Vec<u8> = d.iter().map(|&c| c as u8).collect();
            v.sort_unstable();
            v
        };
        let mut next = HashSet::new();
        for t in 0..12 {
            let n = redeal(&s, t);
            assert_eq!(
                n.dev_deck[..left],
                s.dev_deck[..left],
                "a bought card moved"
            );
            assert_eq!(sorted(&n.dev_deck[left..]), sorted(&s.dev_deck[left..]));
            assert_eq!(n, redeal(&s, t), "every plan sees the same shuffle");
            // The dice are the ones the seed gave before the deck was shuffled.
            assert_eq!(n.rng.clone().die(), Rng::new(t).die());
            next.insert(n.dev_deck[left] as u8);
        }
        assert!(next.len() > 1, "twelve play-outs all draw the same card");
    }

    #[test]
    fn a_bought_card_differs_between_play_outs() {
        let mut s = midgame();
        s.phase = Phase::Action;
        s.dice = [1, 1];
        let me = s.to_act as usize;
        for (r, &c) in carranta_core::action::DEV_COST.iter().enumerate() {
            s.hand[me][r] += c;
            s.supply[r] -= c;
        }
        let plan = Plan {
            moves: vec![Action::BuyDev],
            ends_turn: true,
            seen: [0.0; FEATURES],
            score: 0,
        };
        let drawn: HashSet<_> = (0..12)
            .map(|t| {
                let n = carry_out(redeal(&s, t), &plan);
                assert_eq!(n.dev_drawn, s.dev_drawn + 1, "the card was bought");
                (n.dev_held[me], n.dev_fresh[me])
            })
            .collect();
        assert!(drawn.len() > 1);
    }
}
