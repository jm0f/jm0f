//! A decision written out for a model, and the model's answer read back.
//!
//! "Build settlement at 23" means nothing to anybody without the board in
//! front of them, and the models this is for are weak at exactly the counting
//! that would work it out. So every option arrives with its consequences
//! already computed: what it produces, what it lets you build next, whom it
//! hurts. The model is left with the judgement.
//!
//! # Two levels
//!
//! A turn in the action phase asks what *kind* of move to make and, in the
//! same request, which one of each kind. One flat list would let six similar
//! roads split the weight that one city keeps to itself, and the city would win
//! for being alone.
//!
//! # The market
//!
//! The engine enumerates up to a few hundred offers, most of them absurd. The
//! shortlist here keeps the ones that bring the hand nearer to a build and that
//! somebody could plausibly pay for, going by the public card count. That is
//! code choosing on the model's behalf, so a result from this is a result for
//! the model *and* this shortlist, and [`PROMPT_VERSION`] covers both.
//!
//! Everything in this module must be given a position that has been through
//! [`crate::veil::veil`].

use carranta_core::Action;
use carranta_core::action::{CITY_COST, DEV_COST, ROAD_COST, SETTLEMENT_COST};
use carranta_core::longest_road::longest_road;
use carranta_core::state::{DevCard, PORT_KINDS, Phase, RESOURCES, State, WINNING_VP};
use carranta_core::topology::{
    HEX_COUNT, edge_bit, edge_endpoints, edges_at, endpoints_of, hex_vertices, iter_edges,
    iter_vertices, vertex_bit,
};
use serde_json::{Value, json};

use crate::brain::{Ask, Question};
use crate::race;
use crate::reach;

/// Raise this whenever a word, a fact or the shortlist changes. It is the
/// version half of the player's identity (H-6): a different prompt is a
/// different player and must not share a record with this one.
///
/// 2 tells a setup road what it is likely to reach once everybody has placed.
/// 3 tells every setup placement how soon it is likely to lead to ten points.
/// 4 describes the game, and what two of its cards do, in its own words.
pub const PROMPT_VERSION: u32 = 4;

/// How many offers are put in front of the model.
const SHORTLIST: usize = 12;

pub(crate) const NAMES: [&str; 5] = ["brick", "wood", "wool", "wheat", "ore"];

const BUILDS: [(&str, [u8; 5], f64); 4] = [
    ("road", ROAD_COST, 1.0),
    ("settlement", SETTLEMENT_COST, 4.0),
    ("city", CITY_COST, 5.0),
    ("development card", DEV_COST, 2.0),
];

/// What a move is, for the first level of the choice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Place,
    Roll,
    Militia,
    Discard,
    Robber,
    Road,
    Settlement,
    City,
    BuyDev,
    RoadBuilding,
    Invention,
    Monopoly,
    SupplyTrade,
    Offer,
    Take,
    EndTurn,
}

fn kind(a: &Action) -> Option<Kind> {
    Some(match a {
        Action::PlaceSettlement(_) | Action::PlaceRoad(_) => Kind::Place,
        Action::Roll => Kind::Roll,
        Action::PlayMilitia => Kind::Militia,
        Action::Discard { .. } => Kind::Discard,
        Action::MoveRobber { .. } => Kind::Robber,
        Action::BuildRoad(_) => Kind::Road,
        Action::BuildSettlement(_) => Kind::Settlement,
        Action::BuildCity(_) => Kind::City,
        Action::BuyDev => Kind::BuyDev,
        Action::PlayRoadBuilding => Kind::RoadBuilding,
        Action::PlayInvention(_) => Kind::Invention,
        Action::PlayMonopoly(_) => Kind::Monopoly,
        Action::Trade { .. } => Kind::SupplyTrade,
        Action::ProposeTrade { .. } => Kind::Offer,
        Action::AcceptTrade { .. } => Kind::Take,
        Action::EndTurn => Kind::EndTurn,
        // An offer nobody took costs nothing and lapses with the turn, so
        // pulling it back is noise in the list.
        Action::WithdrawTrade { .. } => return None,
    })
}

/// A decision ready to be asked.
pub struct Menu {
    pub ask: Ask,
    groups: Vec<Group>,
    /// Whether the first question is the one about kinds.
    leveled: bool,
}

struct Group {
    actions: Vec<Action>,
    /// Which question chooses inside the group; `None` when there is only one.
    question: Option<usize>,
}

/// Either there is something to ask, or there is only one thing to do.
pub enum Decision {
    Forced(Action),
    Ask(Box<Menu>),
}

impl Menu {
    /// The question of a menu with a single kind of move, and its moves.
    pub(crate) fn only_question(&mut self) -> (&mut Question, &[Action]) {
        debug_assert!(!self.leveled && self.groups.len() == 1);
        (&mut self.ask.questions[0], &self.groups[0].actions)
    }

    /// The moves of the first kind on offer, which in the setup is all of them.
    pub(crate) fn first_moves(&self) -> &[Action] {
        &self.groups[0].actions
    }

    /// The move the weights add up to.
    pub fn pick(&self, weights: &[Vec<f64>]) -> Option<Action> {
        let g = if self.leveled {
            top(weights.first()?)?
        } else {
            0
        };
        let group = self.groups.get(g)?;
        let i = match group.question {
            Some(q) => top(weights.get(q)?)?,
            None => 0,
        };
        group.actions.get(i).copied()
    }
}

/// The heaviest option, or none when nothing carries any weight.
pub fn top(w: &[f64]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, &x) in w.iter().enumerate() {
        if x > 0.0 && best.is_none_or(|b| x > w[b]) {
            best = Some(i);
        }
    }
    best
}

/// Write out the decision in front of `me`.
pub fn decide(s: &State, me: usize, legal: &[Action]) -> Decision {
    let mut d = outline(s, me, legal);
    if let Decision::Ask(m) = &mut d
        && reach::setting_up(s)
    {
        let (q, actions) = m.only_question();
        race::tell(s, me, actions, q);
    }
    d
}

/// What [`decide`] adds to the question of a setup position, given the moves of
/// its [`outline`] in order. Nothing in any other position.
pub fn complete(s: &State, me: usize, actions: &[Action], ask: &mut Ask) {
    if reach::setting_up(s) {
        race::tell(s, me, actions, &mut ask.questions[0]);
    }
}

/// The decision without the estimates that take time to make, for a caller that
/// must not be kept waiting. It has to [`complete`] the question before asking.
pub fn outline(s: &State, me: usize, legal: &[Action]) -> Decision {
    let mut groups: Vec<(Kind, Vec<Action>)> = Vec::new();
    let mut offers = Vec::new();
    for &a in legal {
        match kind(&a) {
            Some(Kind::Offer) => offers.push(a),
            Some(k) => match groups.iter_mut().find(|(g, _)| *g == k) {
                Some((_, list)) => list.push(a),
                None => groups.push((k, vec![a])),
            },
            None => {}
        }
    }
    let offers = shortlist(s, me, &offers);
    if !offers.is_empty() {
        groups.push((Kind::Offer, offers));
    }
    match groups.as_slice() {
        [] => return Decision::Forced(legal[0]),
        [(_, only)] if only.len() == 1 => return Decision::Forced(only[0]),
        _ => {}
    }

    let leveled = groups.len() > 1;
    let described: Vec<Vec<Value>> = groups
        .iter()
        .map(|(_, list)| describe(s, me, list))
        .collect();
    let mut questions = Vec::new();
    if leveled {
        questions.push(Question {
            name: "kind".into(),
            instructions: "You are `you` in this game. Which kind of move is best for `you` \
                           right now, to reach 10 points before the opponents do? After any \
                           move except ending the turn, you may make another."
                .into(),
            options: groups
                .iter()
                .zip(&described)
                .map(|((k, list), d)| about(s, me, *k, list, d))
                .collect(),
        });
    }
    let mut out = Vec::new();
    for ((k, actions), options) in groups.into_iter().zip(described) {
        let question = (actions.len() > 1).then_some(questions.len());
        if question.is_some() {
            questions.push(Question {
                name: format!("{k:?}").to_lowercase(),
                instructions: which(s, k).into(),
                options,
            });
        }
        out.push(Group { actions, question });
    }
    Decision::Ask(Box::new(Menu {
        ask: Ask {
            state: position(s, me),
            questions,
        },
        groups: out,
        leveled,
    }))
}

/// Ask whether `me` takes a live offer. Option 0 is yes.
pub fn answer_offer(s: &State, me: usize, offer: usize) -> Ask {
    let o = s.offers[offer];
    let from = o.from as usize;
    let mut mine = s.hand[me];
    let mut theirs = s.hand[from];
    for r in 0..5 {
        mine[r] = mine[r] - o.want[r] + o.give[r];
        theirs[r] = (theirs[r] + o.want[r]).saturating_sub(o.give[r]);
    }
    let who = name(s, me, from);
    Ask {
        state: position(s, me),
        questions: vec![Question {
            name: "offer".into(),
            instructions: format!(
                "{who} offers `you` a trade. Should `you` take it? A good trade brings `you` \
                 closer to building something useful, and does not help an opponent who is \
                 close to winning more than it helps `you`."
            ),
            options: vec![
                json!({
                    "answer": "take the trade",
                    "you_receive": cards(&o.give),
                    "you_hand_over": cards(&o.want),
                    "your_hand_afterwards": outlook(s, me, &mine),
                    "the_other_side": {
                        "who": who,
                        "points": s.public_victory_points(from),
                        "their_likely_hand_afterwards": outlook(s, from, &theirs),
                    },
                }),
                json!({
                    "answer": "refuse the trade",
                    "your_hand_stays": outlook(s, me, &s.hand[me]),
                }),
            ],
        }],
    }
}

// ---- The position ----

fn position(s: &State, me: usize) -> Value {
    let players = s.players as usize;
    let opponents: Vec<Value> = (1..players)
        .map(|k| {
            let q = (me + k) % players;
            let mut v = seat(s, q);
            v["name"] = json!(name(s, me, q));
            v["points_showing"] = json!(s.public_victory_points(q));
            v["cards_in_hand"] = json!(s.hand_size(q));
            v["likely_hand"] = json!(cards(&s.hand[q]));
            v["unplayed_development_cards"] = json!(s.dev_count(q));
            v
        })
        .collect();
    let mut you = seat(s, me);
    you["points"] = json!(s.victory_points(me));
    you["hand"] = json!(cards(&s.hand[me]));
    you["cards_in_hand"] = json!(s.hand_size(me));
    you["next_builds"] = outlook(s, me, &s.hand[me]);
    let held: Vec<String> = [
        ("militia", DevCard::Militia),
        ("victory point", DevCard::VictoryPoint),
        ("monopoly", DevCard::Monopoly),
        ("road building", DevCard::RoadBuilding),
        ("invention", DevCard::Invention),
    ]
    .iter()
    .filter(|(_, c)| s.dev_held[me][*c as usize] > 0)
    .map(|(n, c)| format!("{} {n}", s.dev_held[me][*c as usize]))
    .collect();
    you["development_cards"] = json!(held);
    json!({
        "game": "A trading and settlement board game on a hex island, for four players. \
                 A militia card moves the robber and steals a card. An invention card takes \
                 any two resource cards from the bank.",
        "rules": [
            "The first player to reach 10 points on their own turn wins.",
            "Settlement 1 point, city 2. Longest road, of 5 or more, 2. Largest militia, of 3 or more, 2.",
            "Road: brick, wood. Settlement: brick, wood, wool, wheat. City: 2 wheat, 3 ore. Development card: wool, wheat, ore.",
            "Rolls per 36 says how often a place produces. Higher is better, and 5 is a very good single tile.",
            "On a 7 everybody holding more than 7 cards discards half."
        ],
        "moment": moment(s),
        "you": you,
        "opponents_in_turn_order": opponents,
        "development_cards_left_to_buy": s.dev_deck.len() - s.dev_drawn as usize,
    })
}

fn moment(s: &State) -> &'static str {
    match s.phase {
        Phase::SetupSettlement { round: 0 } => "setup, first of two free settlements",
        Phase::SetupSettlement { .. } => {
            "setup, second of two free settlements; it pays one card per tile at once"
        }
        Phase::SetupRoad { .. } => "setup, the free road beside the settlement just placed",
        Phase::PreRoll => "start of your turn, before the dice",
        Phase::Discard => "a 7 was rolled and you must discard",
        Phase::MoveRobber { .. } => "you must move the robber",
        Phase::Action => "a turn after the dice, when building and trading happen",
        Phase::GameOver { .. } => "the game is over",
    }
}

/// What is public about any seat.
fn seat(s: &State, p: usize) -> Value {
    let made = production(s, p);
    let per: Vec<String> = (0..5)
        .filter(|&r| made[r] > 0)
        .map(|r| format!("{} {}", NAMES[r], made[r]))
        .collect();
    let missing: Vec<&str> = (0..5).filter(|&r| made[r] == 0).map(|r| NAMES[r]).collect();
    let ports: Vec<String> = (0..PORT_KINDS)
        .filter(|&k| s.has_port(p, k))
        .map(port)
        .collect();
    json!({
        "production_in_rolls_per_36": per,
        "produces_no": missing,
        "ports": ports,
        "settlements": s.settlements[p].count_ones(),
        "cities": s.cities[p].count_ones(),
        "road_length": longest_road(s.roads[p], s.blocking(p)),
        "has_longest_road": s.longest_road == Some(p as u8),
        "militia_played": s.militia_played[p],
        "has_largest_militia": s.largest_militia == Some(p as u8),
    })
}

/// Opponents by the order they play after `me`, so the same position reads the
/// same from every chair.
fn name(s: &State, me: usize, q: usize) -> &'static str {
    let n = s.players as usize;
    ["you", "opponent A", "opponent B", "opponent C"][(q + n - me) % n]
}

// ---- Facts ----

fn pips(number: u8) -> u32 {
    match number {
        0 => 0,
        n => 6 - (7i32 - i32::from(n)).unsigned_abs(),
    }
}

/// Rolls per 36 that pay each resource, as if the robber were nowhere.
pub(crate) fn production(s: &State, p: usize) -> [u32; 5] {
    let mut out = [0; 5];
    for h in 0..HEX_COUNT {
        if let Some(r) = s.terrain[h].yields() {
            let c = hex_vertices(h as u8);
            let n = (s.settlements[p] & c).count_ones() + 2 * (s.cities[p] & c).count_ones();
            out[r as usize] += n * pips(s.number[h]);
        }
    }
    out
}

fn port(k: usize) -> String {
    match k {
        0 => "3 for 1 port, any resource".into(),
        k => format!("2 for 1 {} port", NAMES[k - 1]),
    }
}

fn tile(s: &State, h: usize) -> String {
    match s.terrain[h].yields() {
        Some(r) => format!(
            "{} on {} ({} rolls per 36)",
            NAMES[r as usize],
            s.number[h],
            pips(s.number[h])
        ),
        None => "desert, produces nothing".into(),
    }
}

pub(crate) fn spot_pips(s: &State, v: u8) -> u32 {
    (0..HEX_COUNT)
        .filter(|&h| hex_vertices(h as u8) & vertex_bit(v) != 0)
        .map(|h| pips(s.number[h]))
        .sum()
}

pub(crate) fn spot(s: &State, me: usize, v: u8) -> Value {
    let hexes: Vec<usize> = (0..HEX_COUNT)
        .filter(|&h| hex_vertices(h as u8) & vertex_bit(v) != 0)
        .collect();
    let made = production(s, me);
    let mut fresh: Vec<&str> = hexes
        .iter()
        .filter_map(|&h| s.terrain[h].yields())
        .filter(|&r| made[r as usize] == 0)
        .map(|r| NAMES[r as usize])
        .collect();
    fresh.sort_unstable();
    fresh.dedup();
    let ports: Vec<String> = (0..PORT_KINDS)
        .filter(|&k| s.ports[k] & vertex_bit(v) != 0)
        .map(port)
        .collect();
    let mut out = json!({
        "tiles": hexes.iter().map(|&h| tile(s, h)).collect::<Vec<_>>(),
        "total_rolls_per_36": spot_pips(s, v),
        "resources_you_do_not_produce_yet": fresh,
    });
    if !ports.is_empty() {
        out["port"] = json!(ports);
    }
    if hexes.contains(&(s.robber as usize)) && s.terrain[s.robber as usize].yields().is_some() {
        out["robber"] = json!("one of these tiles is blocked by the robber for now");
    }
    out
}

/// "best", "2nd of 54": where a number stands among its rivals, which is the
/// comparison the model would otherwise have to do by eye.
fn rank(all: &[u32], mine: u32) -> String {
    let ahead = all.iter().filter(|&&x| x > mine).count();
    match ahead {
        0 => format!("the highest of {}", all.len()),
        n => format!("number {} of {}", n + 1, all.len()),
    }
}

fn cards(c: &[u8; 5]) -> String {
    let said: Vec<String> = (0..5)
        .filter(|&r| c[r] > 0)
        .map(|r| format!("{} {}", c[r], NAMES[r]))
        .collect();
    if said.is_empty() {
        "nothing".into()
    } else {
        said.join(", ")
    }
}

/// Whether the seat has a piece left and somewhere to put it.
fn placeable(s: &State, p: usize, build: usize) -> bool {
    match build {
        0 => s.roads_left[p] > 0 && s.road_spots(p) != 0,
        1 => s.settlements_left[p] > 0 && s.settlement_spots(p, false) != 0,
        2 => s.cities_left[p] > 0 && s.settlements[p] != 0,
        _ => (s.dev_drawn as usize) < s.dev_deck.len(),
    }
}

fn shortfall(hand: &[u8; 5], cost: &[u8; 5]) -> [u8; 5] {
    core::array::from_fn(|r| cost[r].saturating_sub(hand[r]))
}

/// What a hand can build, and what it is a card or two away from.
fn outlook(s: &State, p: usize, hand: &[u8; 5]) -> Value {
    let mut can = Vec::new();
    let mut close = Vec::new();
    for (i, (what, cost, _)) in BUILDS.iter().enumerate() {
        if !placeable(s, p, i) {
            continue;
        }
        let short = shortfall(hand, cost);
        match short.iter().sum::<u8>() {
            0 => can.push(*what),
            1 | 2 => close.push(format!("{what}, still needs {}", cards(&short))),
            _ => {}
        }
    }
    let mut v = json!({"can_build": can, "close_to": close});
    let n: u8 = hand.iter().sum();
    if n > 7 {
        v["risk"] = json!(format!("{n} cards, half are lost if a 7 is rolled"));
    }
    v
}

fn after_paying(s: &State, me: usize, cost: &[u8; 5]) -> [u8; 5] {
    core::array::from_fn(|r| s.hand[me][r].saturating_sub(cost[r]))
}

/// Where a new road leads.
fn road(s: &State, me: usize, e: u8) -> Value {
    let before = endpoints_of(s.roads[me]) | s.buildings(me);
    let open = s.settlement_spots(me, true);
    let taken = s.all_roads() | edge_bit(e);
    let new: Vec<u8> = edge_endpoints(e)
        .into_iter()
        .filter(|&v| before & vertex_bit(v) == 0)
        .collect();
    let best = |vs: Vec<u8>| vs.into_iter().max_by_key(|&v| spot_pips(s, v));
    let now = best(
        new.iter()
            .copied()
            .filter(|&v| open & vertex_bit(v) != 0)
            .collect(),
    );
    let mut next = 0;
    for &v in new.iter().filter(|&&v| s.blocking(me) & vertex_bit(v) == 0) {
        next |= endpoints_of(edges_at(v) & !taken) & !vertex_bit(v);
    }
    let later = best(iter_vertices(next & open).collect());
    let length = longest_road(s.roads[me], s.blocking(me));
    let longer = longest_road(s.roads[me] | edge_bit(e), s.blocking(me));
    let mut v = json!({"your_longest_road": format!("{length} before, {longer} after")});
    match (now, later) {
        (Some(x), _) => v["reaches_an_open_settlement_place"] = spot(s, me, x),
        (None, Some(x)) => v["one_more_road_would_reach"] = spot(s, me, x),
        (None, None) => v["leads_to"] = json!("no open settlement place within one more road"),
    }
    let holder = s.longest_road.map(|q| q as usize);
    let to_beat = holder.map_or(4, |q| longest_road(s.roads[q], s.blocking(q)));
    if holder != Some(me) && longer >= 5 && longer > to_beat {
        v["bonus"] = json!("takes the longest road, 2 points");
    }
    v
}

fn robber(s: &State, me: usize, hex: u8, victim: Option<u8>) -> Value {
    let c = hex_vertices(hex);
    let hit = |p: usize| {
        let n = (s.settlements[p] & c).count_ones() + 2 * (s.cities[p] & c).count_ones();
        n * pips(s.number[hex as usize])
    };
    let blocked: Vec<String> = (0..s.players as usize)
        .filter(|&p| p != me && hit(p) > 0)
        .map(|p| {
            format!(
                "{} ({} points) loses {} rolls per 36",
                name(s, me, p),
                s.public_victory_points(p),
                hit(p)
            )
        })
        .collect();
    let mut v = json!({"robber_goes_to": tile(s, hex as usize), "blocks": blocked});
    if hit(me) > 0 {
        v["warning"] = json!(format!("also blocks you, {} rolls per 36", hit(me)));
    }
    v["steals_from"] = match victim.map(|q| q as usize) {
        Some(q) if s.hand_size(q) > 0 => json!({
            "who": name(s, me, q),
            "points": s.public_victory_points(q),
            "likely_hand": cards(&s.hand[q]),
        }),
        Some(q) => json!(format!("{}, who has no cards", name(s, me, q))),
        None => json!("nobody"),
    };
    v
}

// ---- The market ----

/// How useful a hand is: progress towards each build, more once it is covered.
fn worth(s: &State, p: usize, hand: &[u8; 5]) -> f64 {
    let n = f64::from(hand.iter().sum::<u8>());
    let mut v = 0.15 * n.min(7.0) - 0.3 * (n - 7.0).max(0.0);
    for (i, (_, cost, weight)) in BUILDS.iter().enumerate() {
        if placeable(s, p, i) {
            let need = f64::from(cost.iter().sum::<u8>());
            let short = f64::from(shortfall(hand, cost).iter().sum::<u8>());
            v += weight * (need - short) / need;
            if short == 0.0 {
                v += weight * 0.5;
            }
        }
    }
    v
}

fn swapped(hand: &[u8; 5], out: &[u8; 5], back: &[u8; 5]) -> [u8; 5] {
    core::array::from_fn(|r| hand[r].saturating_sub(out[r]) + back[r])
}

/// Which opponents could probably pay, going by the public count.
fn payers(s: &State, me: usize, want: &[u8; 5]) -> Vec<(usize, f64)> {
    (0..s.players as usize)
        .filter(|&q| q != me)
        .map(|q| {
            let p = (0..5)
                .filter(|&r| want[r] > 0)
                .map(|r| (s.counting.cards(q, r) / f64::from(want[r])).min(1.0))
                .fold(1.0, f64::min);
            (q, p)
        })
        .filter(|&(_, p)| p > 0.3)
        .collect()
}

pub fn shortlist(s: &State, me: usize, offers: &[Action]) -> Vec<Action> {
    let now = worth(s, me, &s.hand[me]);
    let mut scored: Vec<(f64, Action)> = offers
        .iter()
        .filter_map(|&a| {
            let Action::ProposeTrade { give, want, .. } = a else {
                return None;
            };
            // Asking again what the table has just refused.
            if s.live_offers()
                .iter()
                .any(|o| o.from as usize == me && o.give == give && o.want == want)
            {
                return None;
            }
            let mine = worth(s, me, &swapped(&s.hand[me], &give, &want)) - now;
            let taken = payers(s, me, &want)
                .into_iter()
                .map(|(q, p)| {
                    let gain =
                        worth(s, q, &swapped(&s.hand[q], &want, &give)) - worth(s, q, &s.hand[q]);
                    if gain > 0.0 { p } else { 0.2 * p }
                })
                .fold(0.0, f64::max);
            (mine > 0.05 && taken > 0.0).then_some((mine * taken, a))
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    // A few prices for each thing wanted, rather than twelve for one of them.
    let mut out: Vec<Action> = Vec::new();
    for (_, a) in scored {
        let wants = |x: &Action| match x {
            Action::ProposeTrade { want, .. } => *want,
            _ => [0; 5],
        };
        if out.iter().filter(|x| wants(x) == wants(&a)).count() < 3 {
            out.push(a);
        }
        if out.len() == SHORTLIST {
            break;
        }
    }
    out
}

fn offer(s: &State, me: usize, give: &[u8; 5], want: &[u8; 5]) -> Value {
    let able: Vec<String> = payers(s, me, want)
        .into_iter()
        .map(|(q, p)| {
            let gain = worth(s, q, &swapped(&s.hand[q], want, give)) - worth(s, q, &s.hand[q]);
            format!(
                "{} ({} points) {} has the cards{}",
                name(s, me, q),
                s.public_victory_points(q),
                if p >= 0.95 { "very likely" } else { "possibly" },
                if gain > 0.0 {
                    " and would gain"
                } else {
                    " but gains little"
                },
            )
        })
        .collect();
    json!({
        "you_give": cards(give),
        "you_get": cards(want),
        "your_hand_if_taken": outlook(s, me, &swapped(&s.hand[me], give, want)),
        "who_might_take_it": able,
    })
}

// ---- Options ----

fn describe(s: &State, me: usize, list: &[Action]) -> Vec<Value> {
    let pip = |a: &Action| match a {
        Action::PlaceSettlement(v) | Action::BuildSettlement(v) | Action::BuildCity(v) => {
            spot_pips(s, *v)
        }
        _ => 0,
    };
    let all: Vec<u32> = list.iter().map(pip).collect();
    list.iter()
        .zip(&all)
        .map(|(a, &p)| {
            let mut v = option(s, me, a);
            if p > 0 && list.len() > 1 {
                v["production_compared"] = json!(rank(&all, p));
            }
            v
        })
        .collect()
}

fn option(s: &State, me: usize, a: &Action) -> Value {
    let points = s.victory_points(me);
    match *a {
        Action::PlaceSettlement(v) => {
            let mut x = spot(s, me, v);
            // The distance rule closes the neighbours, so the nearest place to
            // grow into is two roads out.
            let open = s.settlement_spots(me, true) & !vertex_bit(v);
            let near = endpoints_of(edges_at(v));
            let two_out = iter_vertices(near)
                .map(|n| endpoints_of(edges_at(n)))
                .fold(0, |x, y| x | y)
                & !near
                & open;
            x["best_expansion_two_roads_away_in_rolls_per_36"] = json!(
                iter_vertices(two_out)
                    .map(|v| spot_pips(s, v))
                    .max()
                    .unwrap_or(0)
            );
            x
        }
        Action::PlaceRoad(e) if matches!(s.phase, Phase::SetupRoad { .. }) => {
            let mut v = road(s, me, e);
            v["likely_within_reach_after_setup"] = reach::after_setup(s, me, e);
            v
        }
        Action::PlaceRoad(e) | Action::BuildRoad(e) => road(s, me, e),
        Action::Roll => json!("roll the dice now"),
        Action::PlayMilitia => {
            let n = s.militia_played[me] + 1;
            let holder = s.largest_militia.map(|q| q as usize);
            let to_beat = holder.map_or(2, |q| s.militia_played[q]);
            let mut v = json!({
                "effect": "move the robber and steal a card",
                "your_militia_afterwards": n,
                "robber_now_on": tile(s, s.robber as usize),
                "robber_now_blocks_you": hex_vertices(s.robber) & s.buildings(me) != 0
                    && s.terrain[s.robber as usize].yields().is_some(),
            });
            if holder != Some(me) && n >= 3 && n > to_beat {
                v["bonus"] = json!(won(points + 2, "takes the largest militia, 2 points"));
            }
            v
        }
        Action::Discard { resource, .. } => {
            let mut hand = s.hand[me];
            hand[resource as usize] -= 1;
            json!({
                "discard": format!("1 {}", NAMES[resource as usize]),
                "hand_afterwards": cards(&hand),
                "then": outlook(s, me, &hand),
            })
        }
        Action::MoveRobber { hex, victim } => robber(s, me, hex, victim),
        Action::BuildSettlement(v) => {
            let mut x = spot(s, me, v);
            x["points"] = json!(won(points + 1, "1 more point"));
            x
        }
        Action::BuildCity(v) => {
            let mut x = spot(s, me, v);
            x["effect"] = json!("these tiles pay you double from now on");
            x["points"] = json!(won(points + 1, "1 more point"));
            x
        }
        Action::BuyDev => json!({
            "effect": "a random card: usually militia, sometimes a victory point, \
                       rarely monopoly, road building or invention",
            "your_hand_afterwards": outlook(s, me, &after_paying(s, me, &DEV_COST)),
        }),
        Action::PlayRoadBuilding => {
            let best = iter_edges(s.road_spots(me))
                .map(|e| road(s, me, e))
                .find(|v| v.get("reaches_an_open_settlement_place").is_some());
            json!({"effect": "build two roads for free",
                   "a_first_road_could_open": best.map_or(json!("no new place at once"), |v| v)})
        }
        Action::PlayInvention([a, b]) => {
            let mut hand = s.hand[me];
            hand[a as usize] += 1;
            hand[b as usize] += 1;
            json!({
                "take": format!("{} and {}", NAMES[a as usize], NAMES[b as usize]),
                "your_hand_afterwards": outlook(s, me, &hand),
            })
        }
        Action::PlayMonopoly(r) => {
            let i = r as usize;
            let haul: u8 = (0..s.players as usize)
                .filter(|&q| q != me)
                .map(|q| s.hand[q][i])
                .sum();
            let mut hand = s.hand[me];
            hand[i] += haul;
            json!({
                "take_every": NAMES[i],
                "expected_cards": haul,
                "your_hand_afterwards": outlook(s, me, &hand),
            })
        }
        Action::Trade { give, take } => {
            let rate = s.trade_rate(me, give);
            let mut hand = s.hand[me];
            hand[give as usize] -= rate;
            hand[take as usize] += 1;
            json!({
                "you_give": format!("{rate} {}", NAMES[give as usize]),
                "you_get": format!("1 {}", NAMES[take as usize]),
                "your_hand_afterwards": outlook(s, me, &hand),
            })
        }
        Action::ProposeTrade { give, want, .. } => offer(s, me, &give, &want),
        Action::AcceptTrade { offer, .. } => {
            let o = s.offers[offer as usize];
            json!({
                "you_get": cards(&o.give),
                "you_give": cards(&o.want),
                "your_hand_afterwards":
                    outlook(s, me, &swapped(&s.hand[me], &o.want, &o.give)),
            })
        }
        Action::WithdrawTrade { .. } => json!("withdraw an offer"),
        Action::EndTurn => json!("end the turn"),
    }
}

fn won(points: u32, otherwise: &str) -> String {
    if points >= WINNING_VP {
        "this wins the game now".into()
    } else {
        otherwise.into()
    }
}

/// One kind of move, with enough of its members to judge it by.
fn about(s: &State, me: usize, k: Kind, list: &[Action], described: &[Value]) -> Value {
    let what = match k {
        Kind::Roll => "roll the dice without playing a card first",
        Kind::Militia => "play a militia card",
        Kind::Road if s.free_roads > 0 => "place a free road",
        Kind::Road => "build a road for 1 brick and 1 wood",
        Kind::Settlement => "build a settlement for 1 brick, 1 wood, 1 wool and 1 wheat",
        Kind::City => "upgrade a settlement to a city for 2 wheat and 3 ore",
        Kind::BuyDev => "buy a development card for 1 wool, 1 wheat and 1 ore",
        Kind::RoadBuilding => "play road building",
        Kind::Invention => "play invention: take any two cards from the supply",
        Kind::Monopoly => "play monopoly: take every card of one resource from the opponents",
        Kind::SupplyTrade => "trade with the supply",
        Kind::Offer => "offer the opponents a trade, which they may refuse; refusal costs nothing",
        Kind::Take => "take a trade an opponent has offered",
        Kind::EndTurn => "end the turn and keep the cards",
        Kind::Place | Kind::Discard | Kind::Robber => "the only thing to do",
    };
    let mut v = json!({"move": what});
    match k {
        Kind::Roll => {}
        Kind::EndTurn => v["you_would_keep"] = outlook(s, me, &s.hand[me]),
        Kind::Road | Kind::Settlement | Kind::City => {
            let cost = match k {
                Kind::Road if s.free_roads > 0 => [0; 5],
                Kind::Road => ROAD_COST,
                Kind::Settlement => SETTLEMENT_COST,
                _ => CITY_COST,
            };
            v["your_hand_afterwards"] = outlook(s, me, &after_paying(s, me, &cost));
            v["best_examples"] = json!(examples(s, list, described));
        }
        _ => v["best_examples"] = json!(examples(s, list, described)),
    }
    v
}

/// Up to three members of a kind, strongest first where strength is countable.
fn examples<'a>(s: &State, list: &[Action], described: &'a [Value]) -> Vec<&'a Value> {
    let mut at: Vec<usize> = (0..list.len()).collect();
    at.sort_by_key(|&i| {
        let strength = match list[i] {
            Action::BuildSettlement(v) | Action::BuildCity(v) => spot_pips(s, v),
            Action::BuildRoad(_) => {
                let d = &described[i];
                let place = |k: &str| d[k]["total_rolls_per_36"].as_u64().unwrap_or(0) as u32;
                2 * place("reaches_an_open_settlement_place") + place("one_more_road_would_reach")
            }
            // Anything that turns into a build at once goes first. Offers are
            // already in order and tie here, and the sort keeps ties in place.
            Action::ProposeTrade { .. } => 0,
            _ => described[i]["your_hand_afterwards"]["can_build"]
                .as_array()
                .map_or(0, |c| c.len() as u32),
        };
        core::cmp::Reverse(strength)
    });
    at.into_iter().take(3).map(|i| &described[i]).collect()
}

fn which(s: &State, k: Kind) -> &'static str {
    match k {
        Kind::Place if matches!(s.phase, Phase::SetupRoad { .. }) => {
            "Which way should the free road of `you` point? Point it where the most \
             production, or a useful port, will be easily available to `you` once the setup is \
             completed. `likely_within_reach_after_setup` lists the places this road leads to \
             that should still be open then, from playing the rest of the setup out with every \
             player placing sensibly."
        }
        Kind::Place => {
            "Where should `you` place this free settlement? High production, a variety of \
             resources and room to expand all matter."
        }
        Kind::Discard => "Which card can `you` best do without?",
        Kind::Robber => {
            "Where should `you` move the robber, and from whom steal? Slowing the strongest \
             opponent matters most, and blocking `you` is bad."
        }
        Kind::Road => "If `you` build a road, which is best?",
        Kind::Settlement => "If `you` build a settlement, which place is best?",
        Kind::City => "If `you` build a city, which settlement should become one?",
        Kind::Invention => "If `you` play invention, which two cards help most?",
        Kind::Monopoly => "If `you` play monopoly, which resource is best to take?",
        Kind::SupplyTrade => "If `you` trade with the supply, which trade helps most?",
        Kind::Offer => {
            "If `you` offer the opponents a trade, which offer is best? It should help `you` \
             build, be likely to be taken, and not help an opponent who is close to winning."
        }
        Kind::Take => "If `you` take one of the offered trades, which is best?",
        Kind::Roll | Kind::Militia | Kind::BuyDev | Kind::RoadBuilding | Kind::EndTurn => {
            "Which is best for `you`?"
        }
    }
}

/// The names of the resources, in the engine's order. Checked by a test, since
/// a swapped pair here would describe every hand wrongly and break nothing.
#[allow(dead_code)]
fn resource_name(i: usize) -> String {
    format!("{:?}", RESOURCES[i]).to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::veil::veil;
    use carranta_bot::{Heuristic, Policy, settle_market};
    use carranta_core::rng::{Rng, Stream};
    use carranta_core::state::{OfferShapes, TradeMode};

    /// Walk house-bot games and hand every position to `look`.
    fn positions(games: u64, mut look: impl FnMut(&State, &[Action])) {
        for seed in 0..games {
            let mut s = State::new(4, seed)
                .with_trade_mode(TradeMode::Full)
                .with_offer_shapes(OfferShapes::Mixed {
                    give: Some(2),
                    want: 2,
                })
                .with_ask_allowance(3);
            let mut bots: Vec<Heuristic> = (0..4).map(|i| Heuristic::new(seed * 7 + i)).collect();
            let mut legal = Vec::new();
            for _ in 0..3_000 {
                s.legal_into(&mut legal);
                if legal.is_empty() {
                    break;
                }
                look(&s, &legal);
                let a = bots[s.decider() as usize].choose(&s, &legal);
                s.apply(a).unwrap();
                let mut seats: Vec<&mut dyn Policy> =
                    bots.iter_mut().map(|b| b as &mut dyn Policy).collect();
                settle_market(&mut s, &mut seats);
            }
        }
    }

    #[test]
    fn resources_are_called_what_the_engine_calls_them() {
        for (i, n) in NAMES.iter().enumerate() {
            assert_eq!(*n, resource_name(i));
        }
    }

    #[test]
    fn any_answer_is_a_legal_move() {
        let mut rng = Rng::new(5);
        let mut asked = 0;
        positions(12, |s, legal| {
            let me = s.decider() as usize;
            match decide(&veil(s, me), me, legal) {
                Decision::Forced(a) => assert!(legal.contains(&a)),
                Decision::Ask(m) => {
                    asked += 1;
                    for q in &m.ask.questions {
                        assert!((2..=crate::jev::MAX_OPTIONS).contains(&q.options.len()));
                    }
                    let w: Vec<Vec<f64>> = m
                        .ask
                        .questions
                        .iter()
                        .map(|q| {
                            (0..q.options.len())
                                .map(|_| f64::from(rng.below(Stream::Dice, 100) + 1))
                                .collect()
                        })
                        .collect();
                    let a = m.pick(&w).unwrap();
                    assert!(legal.contains(&a));
                    assert!(s.clone().apply(a).is_ok());
                }
            }
        });
        assert!(asked > 500);
    }

    #[test]
    fn nothing_hidden_reaches_the_request() {
        let text = |s: &State, me: usize, legal: &[Action]| match decide(&veil(s, me), me, legal) {
            Decision::Forced(a) => format!("{a:?}"),
            Decision::Ask(m) => format!("{:?}", m.ask),
        };
        let mut changed = 0;
        positions(6, |s, legal| {
            let me = s.decider() as usize;
            // The same position with everything `me` cannot see rearranged:
            // other cards in the same sized hands, other development cards,
            // another deck and other dice to come.
            let mut other = *s;
            other.rng = Rng::new(99);
            other.dev_deck.reverse();
            for q in (0..4).filter(|&q| q != me) {
                other.hand[q].rotate_left(2);
                other.dev_held[q].rotate_left(1);
                other.dev_fresh[q].rotate_left(1);
            }
            changed += usize::from(other.hand != s.hand);
            assert_eq!(text(s, me, legal), text(&other, me, legal));
            for (i, o) in s.live_offers().iter().enumerate() {
                for q in 0..4 {
                    if s.may_accept(q, o) && s.holds(q, &o.want) {
                        let mut other = *s;
                        for p in (0..4).filter(|&p| p != q) {
                            other.hand[p].rotate_left(2);
                        }
                        let a = format!("{:?}", answer_offer(&veil(s, q), q, i));
                        let b = format!("{:?}", answer_offer(&veil(&other, q), q, i));
                        assert_eq!(a, b);
                    }
                }
            }
        });
        assert!(changed > 500, "the test must actually hide something");
    }

    #[test]
    fn the_veil_keeps_what_is_public() {
        positions(4, |s, _| {
            for me in 0..4 {
                let v = veil(s, me);
                assert_eq!(v.hand[me], s.hand[me]);
                assert_eq!(v.dev_held[me], s.dev_held[me]);
                for q in 0..4 {
                    assert_eq!(v.hand_size(q), s.hand_size(q));
                    assert_eq!(v.dev_count(q), s.dev_count(q));
                    assert_eq!(v.public_victory_points(q), s.public_victory_points(q));
                }
            }
        });
    }

    #[test]
    fn the_shortlist_only_offers_what_helps() {
        let mut seen = 0;
        positions(6, |s, legal| {
            let me = s.decider() as usize;
            let v = veil(s, me);
            let offers: Vec<Action> = legal
                .iter()
                .copied()
                .filter(|a| matches!(a, Action::ProposeTrade { .. }))
                .collect();
            let list = shortlist(&v, me, &offers);
            assert!(list.len() <= SHORTLIST);
            for a in &list {
                let Action::ProposeTrade { give, want, .. } = a else {
                    panic!("only offers");
                };
                seen += 1;
                let after = swapped(&v.hand[me], give, want);
                assert!(worth(&v, me, &after) > worth(&v, me, &v.hand[me]));
            }
        });
        assert!(seen > 100);
    }
}
