//! How soon a seat is likely to reach ten points, worked out for every opening
//! on offer and told to a model.
//!
//! Over 4,233 saved openings the estimated number of rounds said more about who
//! won than anything else tried, production included, and a model told it opens
//! much better than one told how much each place produces.
//!
//! The estimates take long enough to be felt, so they are made by
//! [`menu::complete`](crate::menu::complete), which the server calls away from
//! its tables.

use carranta_core::Action;
use carranta_core::action::{CITY_COST, DEV_COST, ROAD_COST, SETTLEMENT_COST};
use carranta_core::state::{PORT_KINDS, Phase, State};
use carranta_core::topology::{
    HEX_COUNT, VertexSet, edges_at, endpoints_of, hex_vertices, iter_vertices, neighbors,
    vertex_bit,
};

use serde_json::{Value, json};

use crate::brain::Question;
use crate::menu::{self, spot};
use crate::reach::{play_out, setting_up};

/// Rolls per 36 for each resource.
pub(crate) type Rolls = [f64; 5];

/// Development cards bought for each point they bring, counting the points
/// among them and the largest militia. An estimate.
const CARDS_A_POINT: f64 = 2.5;
/// Points that can come from development cards.
const CARD_POINTS: u8 = 4;
/// New places a plan may count on.
const GROWTH: usize = 3;
const TOO_LONG: f64 = 200.0;
/// About a hundredth of a round.
const TICK: f64 = TOO_LONG / 16_384.0;

fn pips(n: u8) -> f64 {
    if n == 0 {
        0.0
    } else {
        6.0 - (7.0 - f64::from(n)).abs()
    }
}

pub(crate) fn add(a: &Rolls, b: &Rolls) -> Rolls {
    core::array::from_fn(|r| a[r] + b[r])
}

pub(crate) fn total(a: &Rolls) -> f64 {
    a.iter().sum()
}

fn times(cost: [u8; 5], n: f64) -> Rolls {
    cost.map(|c| f64::from(c) * n)
}

pub(crate) fn made_at(s: &State, v: u8) -> Rolls {
    let mut out = [0.0; 5];
    for h in (0..HEX_COUNT).filter(|&h| hex_vertices(h as u8) & vertex_bit(v) != 0) {
        if let Some(r) = s.terrain[h].yields() {
            out[r as usize] += pips(s.number[h]);
        }
    }
    out
}

/// The kinds of port on any of these places, a bit each.
fn ports_on(s: &State, places: VertexSet) -> u8 {
    (0..PORT_KINDS)
        .filter(|&k| s.ports[k] & places != 0)
        .fold(0, |m, k| m | 1 << k)
}

fn rate(ports: u8, r: usize) -> f64 {
    if ports >> (r + 1) & 1 == 1 {
        2.0
    } else if ports & 1 == 1 {
        3.0
    } else {
        4.0
    }
}

/// Rounds of the table until `cost` is paid out of `have` and what comes in,
/// trading the rest with the supply. Counted in whole [`TICK`]s, rounded up.
fn wait(made: &Rolls, have: &Rolls, cost: &Rolls, ports: u8) -> f64 {
    // What can be traded for, less what is missing, and how fast that grows.
    let over = |rounds: f64| {
        let (mut short, mut spare, mut slope) = (0.0, 0.0, 0.0);
        for r in 0..5 {
            // Four rolls a round, and rolls are counted per 36.
            let left = have[r] + made[r] / 9.0 * rounds - cost[r];
            if left < 0.0 {
                short -= left;
                slope += made[r] / 9.0;
            } else {
                spare += left / rate(ports, r);
                slope += made[r] / 9.0 / rate(ports, r);
            }
        }
        (spare >= short, spare - short, slope)
    };
    if over(0.0).0 {
        return 0.0;
    }
    if !over(TOO_LONG).0 {
        return TOO_LONG;
    }
    // It grows ever more slowly, as one resource after another is no longer
    // missing, so stepping along the slope comes up on the answer from below.
    let mut rounds = 0.0;
    for _ in 0..8 {
        let (paid, left, slope) = over(rounds);
        if paid || slope <= 0.0 {
            break;
        }
        rounds -= left / slope;
    }
    let mut ticks = (rounds / TICK).ceil();
    while ticks > 0.0 && over((ticks - 1.0) * TICK).0 {
        ticks -= 1.0;
    }
    while !over(ticks * TICK).0 {
        ticks += 1.0;
    }
    ticks * TICK
}

#[derive(Clone, Copy)]
struct Place {
    roads: u8,
    made: Rolls,
    ports: u8,
}

#[derive(Clone, Copy)]
struct Plan {
    rounds: f64,
    points: u8,
    made: Rolls,
    have: Rolls,
    ports: u8,
    grown: usize,
    cards: u8,
    cities: u8,
    /// A bit for each place that became a city, in the order places came.
    doubled: u8,
}

/// A place without a city yet: its bit, and what it makes.
type Settled = (u8, Rolls);

/// One point of a plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// A settlement this many more roads away.
    Settle(u8),
    City,
    Cards,
}

/// The fastest way found so far, and the one being tried.
struct Search {
    rounds: f64,
    steps: Vec<Step>,
    trying: Vec<Step>,
    /// The soonest each stage was reached. Many orders lead to the same one, and
    /// only the soonest can lead anywhere sooner.
    soonest: [f64; STAGES],
}

/// Everything that decides what can follow: how many places were added, which
/// of them all are cities, and the points from cards.
const STAGES: usize = (GROWTH + 1) * (1 << (2 + GROWTH)) * (CARD_POINTS as usize + 1);

fn stage(p: &Plan) -> usize {
    let cities = p.grown * (1 << (2 + GROWTH)) + usize::from(p.doubled);
    cities * (CARD_POINTS as usize + 1) + usize::from(p.cards)
}

/// The fastest order of settlements, cities and cards, by trying them all.
fn fastest(p: Plan, growth: &[Place], own: &mut Vec<Settled>, best: &mut Search) {
    if p.rounds >= best.rounds {
        return;
    }
    if p.points >= 10 {
        best.rounds = p.rounds;
        best.steps.clone_from(&best.trying);
        return;
    }
    let soonest = &mut best.soonest[stage(&p)];
    if p.rounds >= *soonest {
        return;
    }
    *soonest = p.rounds;
    let after = |cost: &Rolls| Plan {
        rounds: p.rounds + wait(&p.made, &p.have, cost, p.ports),
        points: p.points + 1,
        have: [0.0; 5],
        ..p
    };
    if let Some(g) = growth.get(p.grown) {
        let mut next = after(&place_cost(g));
        next.made = add(&p.made, &g.made);
        next.ports |= g.ports;
        next.grown += 1;
        own.push((1 << (2 + p.grown), g.made));
        best.trying.push(Step::Settle(g.roads));
        fastest(next, growth, own, best);
        best.trying.pop();
        own.pop();
    }
    if p.cities < 4
        && let Some(i) =
            (0..own.len()).max_by(|&a, &b| total(&own[a].1).total_cmp(&total(&own[b].1)))
    {
        let mut next = after(&times(CITY_COST, 1.0));
        let place = own.remove(i);
        next.made = add(&p.made, &place.1);
        next.doubled |= place.0;
        next.cities += 1;
        best.trying.push(Step::City);
        fastest(next, growth, own, best);
        best.trying.pop();
        own.insert(i, place);
    }
    if p.cards < CARD_POINTS {
        let mut next = after(&times(DEV_COST, CARDS_A_POINT));
        next.cards += 1;
        best.trying.push(Step::Cards);
        fastest(next, growth, own, best);
        best.trying.pop();
    }
}

fn place_cost(g: &Place) -> Rolls {
    add(
        &times(ROAD_COST, f64::from(g.roads)),
        &times(SETTLEMENT_COST, 1.0),
    )
}

/// Open places within three more roads, with how many each one needs.
pub(crate) fn open_places(s: &State, me: usize) -> Vec<(u8, u8)> {
    let open = s.settlement_spots(me, true);
    let mut seen = endpoints_of(s.roads[me]) | s.settlements[me];
    let mut edge = seen;
    let mut found: Vec<(u8, u8)> = iter_vertices(seen & open).map(|v| (v, 0)).collect();
    for roads in 1..=3 {
        edge = iter_vertices(edge & !s.blocking(me))
            .map(|v| endpoints_of(edges_at(v) & !s.all_roads()))
            .fold(0, |a, b| a | b)
            & !seen;
        found.extend(iter_vertices(edge & open).map(|v| (v, roads)));
        seen |= edge;
    }
    found
}

/// Rounds until `me` is likely to have ten points, from a finished setup.
pub(crate) fn rounds_to_ten(s: &State, me: usize) -> f64 {
    fastest_plan(s, me).rounds
}

fn fastest_plan(s: &State, me: usize) -> Search {
    let mut own: Vec<Settled> = iter_vertices(s.settlements[me])
        .enumerate()
        .map(|(i, v)| (1 << i, made_at(s, v)))
        .collect();
    let mut places: Vec<(f64, u8, Place)> = open_places(s, me)
        .into_iter()
        .map(|(v, roads)| {
            let made = made_at(s, v);
            let ports = ports_on(s, vertex_bit(v));
            let worth = total(&made) - 2.5 * f64::from(roads);
            (worth, v, Place { roads, made, ports })
        })
        .collect();
    places.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let (mut growth, mut closed) = (Vec::new(), 0);
    for (_, v, place) in places {
        if growth.len() < GROWTH && closed & vertex_bit(v) == 0 {
            closed |= vertex_bit(v) | neighbors(v);
            growth.push(place);
        }
    }
    let start = Plan {
        rounds: 0.0,
        points: 2,
        made: own.iter().fold([0.0; 5], |a, b| add(&a, &b.1)),
        have: s.hand[me].map(f64::from),
        ports: ports_on(s, s.settlements[me]),
        grown: 0,
        cards: 0,
        cities: 0,
        doubled: 0,
    };
    let mut best = Search {
        rounds: f64::INFINITY,
        steps: Vec::new(),
        trying: Vec::new(),
        soonest: [f64::INFINITY; STAGES],
    };
    fastest(start, &growth, &mut own, &mut best);
    best
}

/// The same for the average of everybody else.
pub(crate) fn opponents_rounds(s: &State, me: usize) -> f64 {
    let players = s.players as usize;
    (0..players)
        .filter(|&q| q != me)
        .map(|q| rounds_to_ten(s, q))
        .sum::<f64>()
        / (players - 1) as f64
}

/// The largest part of the income that hangs on one tile.
pub(crate) fn on_one_tile(s: &State, me: usize, made: f64) -> f64 {
    (0..HEX_COUNT)
        .filter(|&h| s.terrain[h].yields().is_some())
        .map(|h| {
            let here = (hex_vertices(h as u8) & s.settlements[me]).count_ones();
            f64::from(here) * pips(s.number[h])
        })
        .fold(0.0, f64::max)
        / made.max(1.0)
}

/// How an opening is likely to turn out, told to a model.
struct Forecast {
    mine: f64,
    theirs: f64,
    /// The points of the fastest plan in words, in order.
    plan: String,
    /// Where `me` is likely to put a second settlement, if it is yet to come.
    second: Option<u8>,
    open_places: usize,
    on_one_tile: f64,
    /// The setup played out.
    end: State,
}

/// How many second settlements are played out to the end.
const SECONDS: usize = 3;

/// What comes of `a`, with everybody placing as the house bot would and `me`
/// putting a second settlement where the race looks best.
fn forecast(s: &State, me: usize, a: Action) -> Forecast {
    let mut end = after(s, a);
    let mut second = None;
    play_out(&mut end, |s| {
        s.decider() as usize == me && matches!(s.phase, Phase::SetupSettlement { .. })
    });
    if setting_up(&end) {
        let mut legal = Vec::new();
        end.legal_into(&mut legal);
        // A quick look at every place, and a proper one at the best few.
        let mut all: Vec<(f64, Action)> = legal
            .iter()
            .map(|&a| (rounds_to_ten(&after(&end, a), me), a))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let best = all
            .iter()
            .take(SECONDS)
            .map(|&(_, a)| {
                let mut next = after(&end, a);
                play_out(&mut next, |_| false);
                (
                    opponents_rounds(&next, me) - rounds_to_ten(&next, me),
                    a,
                    next,
                )
            })
            .reduce(|x, y| if y.0 > x.0 { y } else { x })
            .expect("somewhere to settle");
        if let Action::PlaceSettlement(v) = best.1 {
            second = Some(v);
        }
        end = best.2;
    }
    let best = fastest_plan(&end, me);
    let made = iter_vertices(end.settlements[me])
        .map(|v| total(&made_at(&end, v)))
        .sum();
    Forecast {
        mine: best.rounds,
        theirs: opponents_rounds(&end, me),
        plan: in_words(&best.steps),
        second,
        open_places: open_places(&end, me).iter().filter(|p| p.1 <= 2).count(),
        on_one_tile: on_one_tile(&end, me, made),
        end,
    }
}

fn in_words(steps: &[Step]) -> String {
    let said: Vec<String> = steps
        .chunk_by(|a, b| a == b)
        .map(|run| match (run[0], run.len()) {
            (Step::Settle(0), _) => "a settlement on a place already reached".into(),
            (Step::Settle(1), _) => "a settlement 1 road away".into(),
            (Step::Settle(n), _) => format!("a settlement {n} roads away"),
            (Step::City, 1) => "a city".into(),
            (Step::City, n) => format!("{n} cities"),
            (Step::Cards, n) => format!("development cards worth about {n}"),
        })
        .collect();
    said.join(", then ")
}

pub(crate) fn after(s: &State, a: Action) -> State {
    let mut next = *s;
    next.apply(a).expect("a legal placement");
    next
}

/// The setup move after which `me` is likely furthest ahead in the race, the
/// first of equals: what the question calls the best, without a model.
pub fn race_opening(s: &State, me: usize, legal: &[Action]) -> Action {
    let s = crate::veil::veil(s, me);
    legal
        .iter()
        .map(|&a| {
            let f = forecast(&s, me, a);
            (f.theirs - f.mine, a)
        })
        .reduce(|x, y| if y.0 > x.0 { y } else { x })
        .expect("a legal move")
        .1
}

/// Told as a comparison first, since that is what the model would otherwise have
/// to do by eye, and it does follow one.
pub(crate) fn tell(s: &State, me: usize, actions: &[Action], q: &mut Question) {
    let seen: Vec<Forecast> = actions.iter().map(|&a| forecast(s, me, a)).collect();
    let round = |x: f64| (x * 10.0).round() / 10.0;
    let ahead: Vec<f64> = seen.iter().map(|f| f.theirs - f.mine).collect();
    for (f, option) in seen.iter().zip(&mut q.options) {
        // How much a place makes, and what is open now, are what the forecast
        // replaces.
        if let Some(o) = option.as_object_mut() {
            o.remove("production_compared");
            o.remove("best_expansion_two_roads_away_in_rolls_per_36");
        }
        let better = ahead.iter().filter(|&&x| x > f.theirs - f.mine).count();
        option["race_to_10_points"] = json!({
            "compared": match better {
                0 => format!("the best of {}", ahead.len()),
                n => format!("number {} of {}", n + 1, ahead.len()),
            },
            "your_likely_rounds": round(f.mine),
            "opponents_likely_rounds": round(f.theirs),
            "your_fastest_plan": f.plan,
        });
        let made = menu::production(&f.end, me);
        let mut after = json!({
            "your_rolls_per_36": (0..5)
                .filter(|&r| made[r] > 0)
                .map(|r| format!("{} {}", menu::NAMES[r], made[r]))
                .collect::<Vec<_>>(),
            "resources_you_do_not_produce": missing(&f.end, me),
            "open_places_within_two_roads": f.open_places,
            "income_on_a_single_tile": format!("{:.0}%", f.on_one_tile * 100.0),
        });
        if let Some(v) = f.second {
            let mut place = spot(&f.end, me, v);
            if let Some(o) = place.as_object_mut() {
                // Counted after it was placed, so it says nothing.
                o.remove("resources_you_do_not_produce_yet");
            }
            after["your_second_settlement"] = place;
        }
        option["likely_after_setup"] = after;
    }
    q.instructions = if matches!(s.phase, Phase::SetupRoad { .. }) {
        "Which way should the free road of `you` point, to reach 10 points before the opponents \
         do?"
    } else {
        "Where should `you` place this free settlement, to reach 10 points before the opponents \
         do?"
    }
    .into();
    q.instructions.push_str(
        " `race_to_10_points` estimates how many rounds that takes and by which plan, and \
         matters most. Among places with a similar race, prefer producing all five resources, \
         plenty of wood, several open places to expand to, and an income that does not hang on a \
         single tile. The estimates come from playing the rest of the setup out with every \
         player placing sensibly.",
    );
}

pub(crate) fn missing(s: &State, me: usize) -> Value {
    let made = menu::production(s, me);
    json!(
        (0..5)
            .filter(|&r| made[r] == 0)
            .map(|r| menu::NAMES[r])
            .collect::<Vec<_>>()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Market;
    use crate::menu::Decision;
    use crate::veil::veil;
    use carranta_bot::{Heuristic, Policy};

    #[test]
    fn waiting_is_shorter_with_more_income_a_port_or_cards_in_hand() {
        let cost = times(CITY_COST, 1.0);
        let none = [0.0; 5];
        let made = [6.0, 0.0, 0.0, 4.0, 4.0];
        let base = wait(&made, &none, &cost, 0);
        assert!(wait(&made.map(|m| m * 2.0), &none, &cost, 0) < base);
        assert!(wait(&made, &none, &cost, 1 << 1) < base, "a brick port");
        assert!(wait(&made, &[0.0, 0.0, 0.0, 1.0, 1.0], &cost, 0) < base);
        assert_eq!(wait(&none, &none, &cost, 0), TOO_LONG);
        // Two wheat and three ore at 9 rolls of 36 each: one of each a round.
        let even = wait(&[0.0, 0.0, 0.0, 9.0, 9.0], &none, &cost, 0);
        assert!((2.5..3.0).contains(&even), "{even}");
    }

    #[test]
    fn a_forecast_is_a_number_at_a_table_of_any_size() {
        for players in 3..=4 {
            let mut s = State::new(players, 9);
            let mut legal = Vec::new();
            let mut house = Heuristic::new(9);
            while setting_up(&s) {
                s.legal_into(&mut legal);
                let me = s.decider() as usize;
                let f = forecast(&veil(&s, me), me, legal[0]);
                assert!(f.mine.is_finite() && f.mine > 0.0, "{}", f.mine);
                assert!(f.theirs.is_finite() && f.theirs > 0.0, "{}", f.theirs);
                let a = house.choose(&s, &legal);
                s.apply(a).unwrap();
            }
        }
    }

    /// The server ends with any thread that panics, so this is run over many
    /// boards before a change to the estimates goes live:
    /// `cargo test --release -p carranta-llm many_boards -- --ignored`.
    #[test]
    #[ignore = "a check before release, not for every run"]
    fn many_boards_are_forecast_without_a_panic() {
        std::thread::scope(|scope| {
            for t in 0..6u64 {
                scope.spawn(move || {
                    let mut worst = std::time::Duration::ZERO;
                    for i in 0..150 {
                        let seed = 700_000 + i * 6 + t;
                        let mut s = State::new(3 + (i % 2) as u8, seed);
                        let mut legal = Vec::new();
                        let mut rng = carranta_core::rng::Rng::new(seed);
                        while setting_up(&s) {
                            s.legal_into(&mut legal);
                            let me = s.decider() as usize;
                            let began = std::time::Instant::now();
                            menu::decide(&veil(&s, me), me, &legal);
                            worst = worst.max(began.elapsed());
                            // Anywhere at all, so that odd positions come up too.
                            rng.shuffle(carranta_core::rng::Stream::Board, &mut legal);
                            s.apply(legal[0]).unwrap();
                        }
                    }
                    println!("slowest question {worst:?}");
                });
            }
        });
    }

    #[test]
    fn the_race_opening_is_what_the_question_calls_the_best() {
        let mut s = Market::Live.open(6);
        let mut legal = Vec::new();
        let mut house = Heuristic::new(6);
        while setting_up(&s) {
            s.legal_into(&mut legal);
            let few: Vec<Action> = legal.iter().copied().take(4).collect();
            let me = s.decider() as usize;
            let picked = race_opening(&s, me, &few);
            let at = few.iter().position(|&a| a == picked).unwrap();
            if let Decision::Ask(m) = menu::decide(&veil(&s, me), me, &few) {
                let said = &m.ask.questions[0].options[at]["race_to_10_points"]["compared"];
                assert!(said.as_str().unwrap().starts_with("the best of"), "{said}");
            }
            let a = house.choose(&s, &legal);
            s.apply(a).unwrap();
        }
    }

    #[test]
    fn a_plan_reads_as_a_sentence() {
        let steps = [Step::City, Step::City, Step::Settle(1), Step::Cards];
        assert_eq!(
            in_words(&steps),
            "2 cities, then a settlement 1 road away, then development cards worth about 1"
        );
    }

    #[test]
    fn the_race_ranks_every_option_and_drops_what_it_replaces() {
        let mut s = Market::Live.open(4);
        let mut legal = Vec::new();
        let mut house = Heuristic::new(4);
        let mut first = 0;
        while setting_up(&s) {
            s.legal_into(&mut legal);
            // A handful is enough to check, and unoptimized this is slow.
            let few: Vec<Action> = legal.iter().copied().take(3).collect();
            let me = s.decider() as usize;
            if let Decision::Ask(m) = menu::decide(&veil(&s, me), me, &few) {
                let q = &m.ask.questions[0];
                assert_eq!(q.options.len(), few.len());
                assert!(q.instructions.contains("`race_to_10_points`"));
                let best = |o: &&Value| {
                    let c = o["race_to_10_points"]["compared"].as_str().unwrap();
                    c.starts_with("the best of")
                };
                assert!(q.options.iter().filter(best).count() >= 1);
                // The second settlement is still to come in the whole first round.
                let to_come = s.settlements[me].count_ones()
                    + u32::from(matches!(s.phase, Phase::SetupSettlement { .. }))
                    < 2;
                for o in &q.options {
                    assert!(o.get("production_compared").is_none());
                    let after = &o["likely_after_setup"];
                    assert_eq!(to_come, after.get("your_second_settlement").is_some());
                }
                first += usize::from(to_come);
            }
            let a = house.choose(&s, &legal);
            s.apply(a).unwrap();
        }
        assert_eq!(first, 8, "a settlement and a road for each seat");
    }
}
