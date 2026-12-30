//! One player alone against three of another, over boards both have to share.
//!
//! The design is `versus --solo` (carranta-evolve): every board is played from
//! all four chairs and counts as one observation, because four games on one
//! board are far from independent. What is added is an account of the trading,
//! since winning says nothing about whether a player could use the market.

use std::fs::File;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use carranta_bot::net::Net;
use carranta_bot::policy_net::DeepNetPolicy;
use carranta_bot::{Heuristic, Policy, settle_market};
use carranta_core::Action;
use carranta_core::state::{OfferShapes, Phase, State, TradeMode};

use crate::brain::Brain;
use crate::policy::{Calls, ModelPolicy};
use crate::veil::Veiled;

const SEATS: usize = 4;

/// Moves before a game is called off, as in the training arena.
const MOVE_CAP: usize = 20_000;

/// Who can be seated.
#[derive(Clone)]
pub enum Player {
    House,
    /// A champion, playing the full search a lobby seat plays.
    Trained(Box<Net>),
    Model(Arc<dyn Brain>),
}

/// A player, and whether it may look at the other hands.
#[derive(Clone)]
pub struct Entrant {
    pub player: Player,
    /// Meaningless for a model, which is never shown them.
    pub veiled: bool,
}

/// What offers the engine puts in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Market {
    /// Up to two cards a side, mixed, three asks a turn: what the champions
    /// trained in and what `versus` measures them in.
    Trained,
    /// Up to three of one resource a side, twenty asks: the server's setting.
    Live,
}

impl Market {
    pub fn open(self, seed: u64) -> State {
        let s = State::new(SEATS as u8, seed).with_trade_mode(TradeMode::Full);
        match self {
            Market::Trained => s
                .with_offer_shapes(OfferShapes::Mixed {
                    give: Some(2),
                    want: 2,
                })
                .with_ask_allowance(3),
            Market::Live => s,
        }
    }
}

/// One seat's use of the market.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trading {
    pub offers_made: u32,
    /// Of those, the ones somebody took.
    pub offers_taken: u32,
    /// Different offers this seat was asked about and could pay for.
    pub asked: u32,
    pub accepted: u32,
    /// Trades with the supply or a port.
    pub supply: u32,
}

impl Trading {
    fn add(&mut self, o: &Trading) {
        self.offers_made += o.offers_made;
        self.offers_taken += o.offers_taken;
        self.asked += o.asked;
        self.accepted += o.accepted;
        self.supply += o.supply;
    }
}

/// Counts what passes through a seat without changing any of it.
struct Watched {
    policy: Box<dyn Policy>,
    trading: Trading,
    /// Offers this seat has already been asked about in this turn. The driver
    /// asks again after every move and that is not a new question.
    seen: Vec<(u8, carranta_core::state::Offer)>,
}

impl Policy for Watched {
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        let a = self.policy.choose(state, legal);
        match a {
            Action::ProposeTrade { .. } => self.trading.offers_made += 1,
            Action::Trade { .. } => self.trading.supply += 1,
            _ => {}
        }
        a
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        let yes = self.policy.accepts(state, seat, offer);
        let o = (state.to_act, state.offers[offer]);
        self.seen.retain(|(turn, _)| *turn == state.to_act);
        if !self.seen.contains(&o) {
            self.seen.push(o);
            self.trading.asked += 1;
        }
        if yes {
            self.trading.accepted += 1;
            // Taken off the table, so an identical one later is a new question.
            self.seen.retain(|x| *x != o);
        }
        yes
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    pub seed: u64,
    pub chair: usize,
    pub winner: Option<u8>,
    pub points: [u32; SEATS],
    pub position: f64,
    /// The entrant's trading, then the average opponent's as a sum over three.
    pub trading: Trading,
    pub field: Trading,
    pub calls: Calls,
}

pub struct Plan {
    pub entrant: Entrant,
    pub field: Entrant,
    pub market: Market,
    pub seed: u64,
    pub boards: usize,
    pub threads: usize,
    pub transcript: Option<Arc<Mutex<File>>>,
}

fn seat(e: &Entrant, seed: u64) -> Box<dyn Policy> {
    match (&e.player, e.veiled) {
        (Player::House, false) => Box::new(Heuristic::new(seed)),
        (Player::House, true) => Box::new(Veiled(Heuristic::new(seed))),
        (Player::Trained(n), false) => Box::new(DeepNetPolicy::new((**n).clone(), seed)),
        (Player::Trained(n), true) => Box::new(Veiled(DeepNetPolicy::new((**n).clone(), seed))),
        (Player::Model(_), _) => unreachable!("a model is seated where its calls can be read"),
    }
}

/// A model behind a shared handle, so the arena can read its account while the
/// seat owns the policy.
struct Shared(Arc<Mutex<ModelPolicy>>);

impl Policy for Shared {
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        self.0.lock().unwrap().choose(state, legal)
    }
    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        self.0.lock().unwrap().accepts(state, seat, offer)
    }
}

/// Play one game, or `None` if the model stopped answering for good partway.
fn play(plan: &Plan, seed: u64, chair: usize) -> Result<Game, String> {
    let mut model = None;
    let mut seats: Vec<Watched> = (0..SEATS)
        .map(|i| {
            let e = if i == chair {
                &plan.entrant
            } else {
                &plan.field
            };
            let own = seed.wrapping_mul(31).wrapping_add(i as u64 + 1);
            let policy = match &e.player {
                Player::Model(brain) => {
                    let p = Arc::new(Mutex::new(ModelPolicy::new(
                        brain.clone(),
                        own,
                        format!("{seed}-{chair}"),
                        plan.transcript.clone(),
                    )));
                    model = Some(p.clone());
                    Box::new(Shared(p)) as Box<dyn Policy>
                }
                _ => seat(e, own),
            };
            Watched {
                policy,
                trading: Trading::default(),
                seen: Vec::new(),
            }
        })
        .collect();
    let account = || {
        model
            .as_ref()
            .map(|m| m.lock().unwrap().calls.clone())
            .unwrap_or_default()
    };

    let mut state = plan.market.open(seed);
    let mut legal = Vec::new();
    for _ in 0..MOVE_CAP {
        state.legal_into(&mut legal);
        if legal.is_empty() {
            break;
        }
        let who = state.decider() as usize;
        let action = seats[who].choose(&state, &legal);
        state
            .apply(action)
            .map_err(|e| format!("seat {who} made an illegal move: {action:?}, {e:?}"))?;
        let mut all: Vec<&mut dyn Policy> =
            seats.iter_mut().map(|s| s as &mut dyn Policy).collect();
        // Only the seat to act ever proposes here, so any deal was its offer.
        let dealt = settle_market(&mut state, &mut all);
        seats[state.to_act as usize].trading.offers_taken += dealt;
        if let Some(why) = account().stopped {
            return Err(why);
        }
    }

    let winner = match state.phase {
        Phase::GameOver { winner } => Some(winner),
        _ => None,
    };
    let points: [u32; SEATS] = core::array::from_fn(|p| state.victory_points(p));
    let mut field = Trading::default();
    for (i, s) in seats.iter().enumerate() {
        if i != chair {
            field.add(&s.trading);
        }
    }
    Ok(Game {
        seed,
        chair,
        winner,
        points,
        position: position(winner, &points, chair),
        trading: seats[chair].trading,
        field,
        calls: account(),
    })
}

/// Finishing place, 1 to 4, with ties sharing the better one: the same rule as
/// the training arena, so the numbers can be read side by side.
fn position(winner: Option<u8>, points: &[u32; SEATS], me: usize) -> f64 {
    if winner == Some(me as u8) {
        return 1.0;
    }
    let ahead = (0..SEATS)
        .filter(|&q| q != me && (winner == Some(q as u8) || points[q] > points[me]))
        .count();
    (ahead + 1) as f64
}

/// Everything played, and why it ended early if it did.
pub struct Played {
    pub games: Vec<Game>,
    pub stopped: Option<String>,
}

/// Play the plan. `each` sees every finished game as it lands.
pub fn run(plan: &Plan, each: impl Fn(&Game) + Sync) -> Played {
    let jobs = plan.boards * SEATS;
    let next = AtomicUsize::new(0);
    let halt = AtomicBool::new(false);
    let games = Mutex::new(Vec::new());
    let stopped = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..plan.threads.clamp(1, jobs.max(1)) {
            scope.spawn(|| {
                while !halt.load(Ordering::Relaxed) {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= jobs {
                        break;
                    }
                    let seed = plan.seed.wrapping_add((i / SEATS) as u64);
                    match play(plan, seed, i % SEATS) {
                        Ok(g) => {
                            each(&g);
                            games.lock().unwrap().push(g);
                        }
                        Err(why) => {
                            halt.store(true, Ordering::Relaxed);
                            stopped.lock().unwrap().get_or_insert(why);
                        }
                    }
                }
            });
        }
    });
    let mut games = games.into_inner().unwrap();
    games.sort_by_key(|g| (g.seed, g.chair));
    Played {
        games,
        stopped: stopped.into_inner().unwrap(),
    }
}

/// A mean with the half width of its 95% interval.
#[derive(Clone, Copy, Debug)]
pub struct Mean {
    pub mean: f64,
    pub half: f64,
}

fn mean(xs: &[f64]) -> Mean {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    if xs.len() < 2 {
        return Mean {
            mean,
            half: f64::INFINITY,
        };
    }
    let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    // Student's t at 95%, by its expansion in 1/df. A paid run is tens of
    // boards rather than hundreds, where 1.96 claims more than it should.
    let df = n - 1.0;
    let t = 1.96 + 2.37 / df + 2.82 / (df * df);
    Mean {
        mean,
        half: t * (var / n).sqrt(),
    }
}

pub struct Report {
    /// Boards played from all four chairs, the only ones that are counted.
    pub boards: usize,
    pub games: usize,
    pub undecided: usize,
    pub wins: Mean,
    pub position: Mean,
    pub trading: Trading,
    pub field: Trading,
    pub calls: Calls,
}

pub fn report(games: &[Game]) -> Option<Report> {
    let whole: Vec<&[Game]> = games
        .chunk_by(|a, b| a.seed == b.seed)
        .filter(|b| b.len() == SEATS)
        .collect();
    if whole.is_empty() {
        return None;
    }
    let per_board = |f: &dyn Fn(&Game) -> f64| -> Vec<f64> {
        whole
            .iter()
            .map(|b| b.iter().map(f).sum::<f64>() / SEATS as f64)
            .collect()
    };
    let mut r = Report {
        boards: whole.len(),
        games: whole.len() * SEATS,
        undecided: 0,
        wins: mean(&per_board(&|g| f64::from(g.winner == Some(g.chair as u8)))),
        position: mean(&per_board(&|g| g.position)),
        trading: Trading::default(),
        field: Trading::default(),
        calls: Calls::default(),
    };
    for g in whole.iter().flat_map(|b| b.iter()) {
        r.undecided += usize::from(g.winner.is_none());
        r.trading.add(&g.trading);
        r.field.add(&g.field);
        r.calls.forced += g.calls.forced;
        r.calls.answered += g.calls.answered;
        r.calls.missed += g.calls.missed;
        r.calls.tokens += g.calls.tokens;
        r.calls.seconds += g.calls.seconds;
        if g.calls.last_miss.is_some() {
            r.calls.last_miss.clone_from(&g.calls.last_miss);
        }
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::{Ask, Fault, Reply};

    /// Likes whatever is first in the canonical order, and fails on schedule.
    struct Script {
        calls: AtomicUsize,
        miss_every: usize,
        stop_at: usize,
    }

    impl Brain for Script {
        fn answer(&self, ask: &Ask, _: u64) -> Result<Reply, Fault> {
            let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            if n >= self.stop_at {
                return Err(Fault::Stop("enough".into()));
            }
            if n.is_multiple_of(self.miss_every) {
                return Err(Fault::Miss("late".into()));
            }
            let weights = ask
                .questions
                .iter()
                .map(|q| (0..q.options.len()).map(|i| 1.0 / (i + 1) as f64).collect())
                .collect();
            Ok(Reply {
                weights,
                tokens: 10,
            })
        }
    }

    fn plan(entrant: Player, boards: usize) -> Plan {
        Plan {
            entrant: Entrant {
                player: entrant,
                veiled: false,
            },
            field: Entrant {
                player: Player::House,
                veiled: false,
            },
            market: Market::Trained,
            seed: 7,
            boards,
            threads: 4,
            transcript: None,
        }
    }

    fn script(miss_every: usize, stop_at: usize) -> Player {
        Player::Model(Arc::new(Script {
            calls: AtomicUsize::new(0),
            miss_every,
            stop_at,
        }))
    }

    #[test]
    fn a_missed_answer_costs_a_move_and_not_the_game() {
        let p = run(&plan(script(5, usize::MAX), 2), |_| {});
        assert_eq!(p.stopped, None);
        let r = report(&p.games).unwrap();
        assert_eq!((r.boards, r.games), (2, 8));
        assert!(r.calls.missed > 0 && r.calls.answered > r.calls.missed);
        assert_eq!(r.calls.tokens, 10 * u64::from(r.calls.answered));
        assert_eq!(r.calls.last_miss.as_deref(), Some("late"));
    }

    #[test]
    fn a_stop_ends_the_run_and_discards_the_games_it_cut_short() {
        let p = run(&plan(script(usize::MAX, 50), 20), |_| {});
        assert_eq!(p.stopped.as_deref(), Some("enough"));
        assert!(p.games.iter().all(|g| g.calls.stopped.is_none()));
        assert!(p.games.len() < 80);
    }

    #[test]
    fn a_player_among_its_equals_is_even() {
        let p = run(&plan(Player::House, 60), |_| {});
        let r = report(&p.games).unwrap();
        // The same bot in every chair wins each board from exactly the chairs
        // it wins from, so the four seatings add up to about one win.
        assert!((r.wins.mean - 0.25).abs() < 0.08, "{:?}", r.wins);
        assert!(r.trading.offers_made > 0 && r.trading.offers_taken > 0);
        // Every deal has a taker, wherever it was offered from.
        assert_eq!(
            r.trading.offers_taken + r.field.offers_taken,
            r.trading.accepted + r.field.accepted
        );
    }

    #[test]
    fn the_same_plan_gives_the_same_games() {
        let of = |p: &Plan| {
            let g = run(p, |_| {}).games;
            g.iter()
                .map(|g| (g.seed, g.chair, g.winner, g.points))
                .collect::<Vec<_>>()
        };
        let mut a = plan(Player::House, 5);
        let first = of(&a);
        a.threads = 1;
        assert_eq!(first, of(&a));
    }

    #[test]
    fn an_unfinished_board_is_not_counted() {
        let mut games = run(&plan(Player::House, 2), |_| {}).games;
        games.pop();
        assert_eq!(report(&games).unwrap().boards, 1);
    }
}
