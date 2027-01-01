//! The house heuristic, looking ahead.
//!
//! [`Heuristic`] plays whatever scores best the moment it is played. This is
//! the same player with the same [`Weights`](crate::Weights), asked what a move
//! leads to instead. It is a second player and not a better build of the first:
//! the house bot is the ruler every champion was measured with, so it does not
//! move.
//!
//! Four things are looked at that one ply cannot see:
//!
//! - **The rest of the turn.** A move is worth the best line of this seat's own
//!   moves it opens, up to [`Search::depth`] of them, so a port trade is worth
//!   the settlement it pays for.
//! - **The dice.** Rolling is worth the average of the positions it can lead
//!   to, which is what makes a militia before the roll comparable with rolling.
//! - **The setup.** A starting placement is judged by playing the rest of the
//!   setup out, everybody placing greedily.
//! - **Later turns**, in the one form that does not need the dice: a place to
//!   settle that the seat can still reach is worth something now, less for each
//!   road it is short. Without it a road is worth only its length.
//!
//! The information rules are the heuristic's. Buying a development card, moving
//! the robber and rolling resolve something the seat may not know yet, so no
//! line continues through what they really turn up.
//!
//! The search does not care who does the judging. [`DeepHeuristic::with_net`]
//! gives it an evolved network in place of the hand-set weights, which asks
//! whether a learned eye is worth more at the end of a line than a written one.

use carranta_core::action::{Action, DEV_COST};
use carranta_core::rng::Stream;
use carranta_core::state::{MAX_PLAYERS, PORT_KINDS, Phase, State};
use carranta_core::topology::{
    HEX_COUNT, VERTEX_COUNT, edges_at, endpoints_of, hex_vertices, iter_vertices,
};

use crate::features::{self, Pending};
use crate::net::Net;
use crate::policy_net::DeepNetPolicy;
use crate::{Heuristic, Policy};

/// How far to look. Every part can be switched off, so that what each is worth
/// can be measured rather than assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Search {
    /// Own moves in a line, the first included. One is no look at the turn.
    pub depth: u8,
    /// Moves followed at each step, the best by what they score at once.
    pub beam: usize,
    /// Starting placements played out to the end of the setup. Zero is none.
    pub setup_beam: usize,
    /// Whether rolling is averaged over the dice.
    pub dice: bool,
    /// Percentage of a reachable site's worth that counts now, by how many
    /// roads short of it the network is.
    pub sites: [i32; 3],
    /// Offers followed to the end of the turn, the best by the swap alone.
    pub offers: usize,
    /// Whether a network reads a turn's position with the turn handed over, so
    /// that every line is judged at the same moment. The hand-set weights see
    /// no difference.
    pub handover: bool,
}

impl Default for Search {
    fn default() -> Self {
        Search {
            depth: 3,
            beam: 8,
            setup_beam: 12,
            dice: true,
            sites: [60, 40, 20],
            offers: usize::MAX,
            handover: true,
        }
    }
}

/// A network's output in whole numbers, fine enough that two positions it tells
/// apart stay apart.
const NET_SCALE: f64 = 1e9;

/// A finished game is not a matter of judgement.
const WON: i64 = 1 << 50;

/// One way a decision could go, as the search followed it.
pub struct Plan {
    /// This seat's moves, in order.
    pub moves: Vec<Action>,
    /// Whether the turn is handed over once they are made.
    pub ends_turn: bool,
    /// What the judge was shown at the end of it.
    pub seen: [f64; features::FEATURES],
    pub score: i64,
}

/// A network doing the judging.
struct Judge {
    net: Net,
    /// The same network as it is seated today, which answers other people's
    /// offers.
    market: DeepNetPolicy,
}

impl Judge {
    fn value(&self, state: &State, me: usize, pending: Pending) -> i64 {
        self.read(&features::encode(state, me, pending))
    }

    fn read(&self, obs: &[f64; features::FEATURES]) -> i64 {
        let v = self.net.eval(&obs[..self.net.inputs().min(obs.len())]);
        (v * NET_SCALE) as i64
    }
}

pub struct DeepHeuristic {
    inner: Heuristic,
    judge: Option<Judge>,
    search: Search,
}

impl DeepHeuristic {
    pub fn new(seed: u64) -> Self {
        Self::with_search(seed, Search::default())
    }

    pub fn with_search(seed: u64, search: Search) -> Self {
        DeepHeuristic {
            inner: Heuristic::new(seed),
            judge: None,
            search,
        }
    }

    /// The same search with `net` judging the positions it reaches.
    pub fn with_net(net: Net, seed: u64, search: Search) -> Self {
        DeepHeuristic {
            inner: Heuristic::new(seed),
            judge: Some(Judge {
                market: DeepNetPolicy::new(net.clone(), seed),
                net,
            }),
            search,
        }
    }

    /// The best site each seat can still reach, discounted by distance.
    fn prospects(&self, state: &State) -> [i32; MAX_PLAYERS] {
        let mut out = [0; MAX_PLAYERS];
        if self.search.sites == [0; 3] {
            return out;
        }
        let w = &self.inner.weights;
        let mut pips = [0i32; VERTEX_COUNT];
        let mut yields = [0u8; VERTEX_COUNT];
        for h in 0..HEX_COUNT as u8 {
            // The robber is ignored: it will have moved by the time anybody
            // settles there.
            let n = state.number[h as usize];
            let Some(res) = state.terrain[h as usize].yields() else {
                continue;
            };
            if n == 0 {
                continue;
            }
            for v in iter_vertices(hex_vertices(h)) {
                pips[v as usize] += 6 - (7i32 - n as i32).abs();
                yields[v as usize] |= 1 << res as u8;
            }
        }
        let open = state.settlement_spots(0, true);
        let roads = state.all_roads();
        for (p, slot) in out.iter_mut().enumerate().take(state.players as usize) {
            if state.settlements_left[p] == 0 {
                continue;
            }
            let have = iter_vertices(state.buildings(p)).fold(0, |m, v| m | yields[v as usize]);
            let blocked = state.blocking(p);
            let mut reach = endpoints_of(state.roads[p]) | state.buildings(p);
            let mut seen = 0;
            for (short, percent) in self.search.sites.iter().enumerate() {
                if short > state.roads_left[p] as usize {
                    break;
                }
                for v in iter_vertices(reach & open & !seen) {
                    let mut worth = pips[v as usize] * w.pips
                        + (yields[v as usize] & !have).count_ones() as i32 * w.diversity;
                    for kind in 0..PORT_KINDS {
                        if state.ports[kind] >> v & 1 == 1 && !state.has_port(p, kind) {
                            worth += w.port;
                        }
                    }
                    *slot = (*slot).max(worth * percent / 100);
                }
                seen |= reach;
                let next = iter_vertices(reach & !blocked).fold(0, |m, v| m | edges_at(v));
                reach |= endpoints_of(next & !roads);
            }
        }
        out
    }

    /// What a network is shown of a position reached in this seat's own turn.
    fn sight(&self, state: &State, me: usize, pending: Pending) -> [f64; features::FEATURES] {
        let mut over = *state;
        let handed = self.search.handover
            && state.phase == Phase::Action
            && state.decider() as usize == me
            && over.apply(Action::EndTurn).is_ok();
        features::encode(if handed { &over } else { state }, me, pending)
    }

    /// What the position is worth to `me` as it stands: a network's word for it,
    /// or the hand-set value less the best opponent's.
    fn standing(&self, state: &State, me: usize, pending: Pending) -> i64 {
        if let Some(judge) = &self.judge {
            if let Phase::GameOver { winner } = state.phase {
                return if winner as usize == me { WON } else { -WON };
            }
            return judge.read(&self.sight(state, me, pending));
        }
        let w = &self.inner.weights;
        let prospects = self.prospects(state);
        let worth = |p: usize| self.inner.value(state, p) + prospects[p];
        let rival = (0..state.players as usize)
            .filter(|&q| q != me)
            .map(worth)
            .max();
        let drawn = if pending.bought_dev { w.buy_dev } else { 0 };
        let stolen = pending.steal_from as i32 * w.steal;
        i64::from(worth(me) - rival.unwrap_or(0) + drawn + stolen)
    }

    /// The same, seen from before the roll when the roll is still to come.
    fn outlook(&self, state: &State, me: usize, unrolled: bool, pending: Pending) -> i64 {
        let now = self.standing(state, me, pending);
        if !unrolled || !self.search.dice {
            return now;
        }
        let mut sum = 0;
        for roll in 2..=12u8 {
            let ways = 6 - (7i64 - i64::from(roll)).abs();
            // What follows a 7 is other people's discards and a robber not yet
            // placed, so it counts as no change.
            sum += ways
                * if roll == 7 {
                    now
                } else {
                    let mut next = *state;
                    next.distribute(roll);
                    let low = roll.saturating_sub(6).max(1);
                    next.dice = [low, roll - low];
                    self.standing(&next, me, pending)
                };
        }
        sum / 36
    }

    /// What `action` scores at once, and the position to go on from if going on
    /// gives nothing away. `None` for an action that cannot be made.
    fn step(&self, state: &State, me: usize, action: Action) -> Option<(i64, Option<State>)> {
        let nothing = Pending::default();
        let mut next = *state;
        match action {
            Action::Roll => Some((self.outlook(state, me, true, nothing), None)),
            Action::EndTurn => Some((self.standing(state, me, nothing), None)),
            Action::BuyDev => {
                for (r, &c) in DEV_COST.iter().enumerate() {
                    next.hand[me][r] -= c;
                    next.supply[r] += c;
                }
                let pending = Pending {
                    bought_dev: true,
                    steal_from: 0,
                };
                Some((self.standing(&next, me, pending), None))
            }
            Action::MoveRobber { hex, victim } => {
                next.robber = hex;
                let pending = Pending {
                    bought_dev: false,
                    steal_from: victim.map_or(0, |v| state.hand_size(v as usize).min(6) as u8),
                };
                let unrolled = state.dice == [0, 0];
                Some((self.outlook(&next, me, unrolled, pending), None))
            }
            _ => {
                next.apply(action).ok()?;
                let unrolled = next.phase == Phase::PreRoll;
                let score = self.outlook(&next, me, unrolled, nothing);
                let mine =
                    next.decider() as usize == me && !matches!(next.phase, Phase::GameOver { .. });
                Some((score, mine.then_some(next)))
            }
        }
    }

    /// The best this seat can make of its turn from here in `depth` moves.
    /// `stop` is what the position is worth if it does nothing more.
    fn line(&self, state: &State, me: usize, depth: u8, stop: i64) -> i64 {
        if depth == 0 {
            return stop;
        }
        // No proposals inside a line: whether one is taken is not this seat's
        // to decide.
        let mut state = *state;
        state.ask_allowance = 0;
        let mut moves = Vec::new();
        state.legal_into(&mut moves);
        // A discard or a robber is owed, so stopping short of it is no option.
        let free = matches!(state.phase, Phase::Action | Phase::PreRoll);
        let mut best = if free { stop } else { i64::MIN };
        let mut open = Vec::new();
        for &a in &moves {
            if matches!(
                a,
                Action::Roll | Action::EndTurn | Action::WithdrawTrade { .. }
            ) {
                continue;
            }
            let Some((score, next)) = self.step(&state, me, a) else {
                continue;
            };
            match next {
                Some(n) if depth > 1 => open.push((score, n)),
                _ => best = best.max(score),
            }
        }
        open.sort_by_key(|o| std::cmp::Reverse(o.0));
        for (k, (score, next)) in open.iter().enumerate() {
            best = best.max(if k < self.search.beam {
                self.line(next, me, depth - 1, *score)
            } else if matches!(next.phase, Phase::Action | Phase::PreRoll) {
                *score
            } else {
                i64::MIN
            });
        }
        if best == i64::MIN { stop } else { best }
    }

    /// Who would take an offer, judging it as they would be asked to.
    fn taker(&self, state: &State, me: usize, give: &[u8; 5], want: &[u8; 5]) -> Option<usize> {
        let bot = &self.inner;
        let to_them = bot.swap_gain(&state.hand[me], give, want, false);
        (0..state.players as usize).find(|&q| {
            if q == me || !state.holds(q, want) {
                return false;
            }
            let Some(judge) = &self.judge else {
                return bot.worth_taking(bot.swap_gain(&state.hand[q], want, give, true), to_them);
            };
            let mut theirs = *state;
            for r in 0..5 {
                theirs.hand[q][r] = theirs.hand[q][r] - want[r] + give[r];
            }
            let nothing = Pending::default();
            judge.value(&theirs, q, nothing) > judge.value(state, q, nothing)
        })
    }

    /// Score the offers among `legal`, each by what the turn could become if it
    /// were taken. `stay` is the best there is to do without one.
    fn offers(&self, state: &State, me: usize, legal: &[Action], stay: i64, scores: &mut [i64]) {
        let w = &self.inner.weights;
        // A network reads the count of offers made for itself.
        let toll = if self.judge.is_some() {
            0
        } else {
            i64::from(state.offers_made[me]) * i64::from(w.offer_cost)
        };
        let mut open = Vec::new();
        for (i, a) in legal.iter().enumerate() {
            let Action::ProposeTrade {
                to: None,
                give,
                want,
                ..
            } = a
            else {
                continue;
            };
            // Asking again for what is already on the table gets the same
            // answer.
            let repeated = state
                .live_offers()
                .iter()
                .any(|o| o.from as usize == me && o.give == *give && o.want == *want);
            if repeated {
                continue;
            }
            let Some(q) = self.taker(state, me, give, want) else {
                continue;
            };
            let mut next = *state;
            next.offers_made[me] += 1;
            for r in 0..5 {
                next.hand[me][r] = next.hand[me][r] - give[r] + want[r];
                next.hand[q][r] = next.hand[q][r] - want[r] + give[r];
            }
            open.push((self.standing(&next, me, Pending::default()), i, next));
        }
        open.sort_by_key(|o| std::cmp::Reverse(o.0));
        for (now, i, next) in open.iter().take(self.search.offers) {
            let then = self.line(next, me, self.search.depth - 1, *now);
            scores[*i] = stay + (then - stay) * i64::from(w.offer_discount) / 100 - toll;
        }
    }

    /// Where a starting placement leads once everybody has placed.
    fn play_out_setup(&self, state: &State) -> State {
        let mut s = *state;
        let mut moves = Vec::new();
        while matches!(
            s.phase,
            Phase::SetupSettlement { .. } | Phase::SetupRoad { .. }
        ) {
            let seat = s.decider() as usize;
            moves.clear();
            s.legal_into(&mut moves);
            let mut best: Option<(i64, State)> = None;
            for &a in &moves {
                let mut next = s;
                if next.apply(a).is_err() {
                    continue;
                }
                let score = self.standing(&next, seat, Pending::default());
                if best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((score, next));
                }
            }
            let Some((_, next)) = best else { break };
            s = next;
        }
        s
    }

    /// The best `keep` ways this decision could go, each ending somewhere
    /// different: what the judge has to tell apart when the search runs.
    ///
    /// Covers placements, the robber after a roll, and the turn itself. Empty
    /// for anything else, and when a plan wins outright.
    pub fn plans(&self, state: &State, me: usize, keep: usize) -> Vec<Plan> {
        let mut out = Vec::new();
        let mut legal = Vec::new();
        state.legal_into(&mut legal);
        match state.phase {
            Phase::SetupSettlement { .. } | Phase::SetupRoad { .. } => {
                let mut open: Vec<(i64, Action, State)> = Vec::new();
                for &a in &legal {
                    let mut next = *state;
                    if next.apply(a).is_ok() {
                        open.push((self.standing(&next, me, Pending::default()), a, next));
                    }
                }
                open.sort_by_key(|o| std::cmp::Reverse(o.0));
                for (_, a, next) in open.iter().take(self.search.setup_beam.max(keep)) {
                    let end = self.play_out_setup(next);
                    out.push(Plan {
                        moves: vec![*a],
                        ends_turn: false,
                        seen: self.sight(&end, me, Pending::default()),
                        score: self.standing(&end, me, Pending::default()),
                    });
                }
            }
            Phase::MoveRobber { .. } if state.dice != [0, 0] => {
                for &a in &legal {
                    self.chance_plan(state, me, a, &[], &mut out);
                }
            }
            Phase::Action => {
                let mut state = *state;
                state.ask_allowance = 0;
                self.turn_plans(&state, me, self.search.depth, &mut Vec::new(), &mut out);
            }
            _ => {}
        }
        if out.iter().any(|p| p.score == WON) {
            return Vec::new();
        }
        out.sort_by_key(|p| std::cmp::Reverse(p.score));
        // The same moves in another order end in the same place.
        let mut kept: Vec<Plan> = Vec::new();
        for p in out {
            if kept.len() < keep && kept.iter().all(|k| k.seen != p.seen) {
                kept.push(p);
            }
        }
        kept
    }

    /// A plan whose last move turns up something unknown.
    fn chance_plan(
        &self,
        state: &State,
        me: usize,
        a: Action,
        led: &[Action],
        out: &mut Vec<Plan>,
    ) {
        let mut next = *state;
        let mut pending = Pending::default();
        match a {
            Action::BuyDev => {
                for (r, &c) in DEV_COST.iter().enumerate() {
                    next.hand[me][r] -= c;
                    next.supply[r] += c;
                }
                pending.bought_dev = true;
            }
            Action::MoveRobber { hex, victim } => {
                next.robber = hex;
                pending.steal_from = victim.map_or(0, |v| state.hand_size(v as usize).min(6) as u8);
            }
            _ => return,
        }
        let mut moves = led.to_vec();
        moves.push(a);
        out.push(Plan {
            moves,
            ends_turn: a == Action::BuyDev,
            seen: self.sight(&next, me, pending),
            score: self.standing(&next, me, pending),
        });
    }

    fn turn_plans(
        &self,
        state: &State,
        me: usize,
        depth: u8,
        led: &mut Vec<Action>,
        out: &mut Vec<Plan>,
    ) {
        if matches!(state.phase, Phase::Action | Phase::GameOver { .. }) {
            out.push(Plan {
                moves: led.clone(),
                ends_turn: true,
                seen: self.sight(state, me, Pending::default()),
                score: self.standing(state, me, Pending::default()),
            });
        }
        if depth == 0 || matches!(state.phase, Phase::GameOver { .. }) {
            return;
        }
        let mut moves = Vec::new();
        state.legal_into(&mut moves);
        let mut open = Vec::new();
        for &a in &moves {
            match a {
                Action::EndTurn | Action::WithdrawTrade { .. } => {}
                Action::BuyDev | Action::MoveRobber { .. } => {
                    self.chance_plan(state, me, a, led, out);
                }
                _ => {
                    let mut next = *state;
                    if next.apply(a).is_ok() {
                        open.push((self.standing(&next, me, Pending::default()), a, next));
                    }
                }
            }
        }
        open.sort_by_key(|o| std::cmp::Reverse(o.0));
        for (_, a, next) in open.iter().take(self.search.beam) {
            led.push(*a);
            self.turn_plans(next, me, depth - 1, led, out);
            led.pop();
        }
    }

    /// Every legal move's score. Unfollowed moves keep what they score at once.
    fn scores(&self, state: &State, me: usize, legal: &[Action]) -> Vec<i64> {
        let setup = matches!(
            state.phase,
            Phase::SetupSettlement { .. } | Phase::SetupRoad { .. }
        );
        let mut scores = vec![i64::MIN; legal.len()];
        let mut open = Vec::new();
        for (i, &a) in legal.iter().enumerate() {
            // Taking an offer back is worth nothing: it lapses with the turn.
            if matches!(
                a,
                Action::ProposeTrade { .. } | Action::WithdrawTrade { .. }
            ) {
                continue;
            }
            if let Some((score, next)) = self.step(state, me, a) {
                scores[i] = score;
                if let Some(n) = next.or_else(|| {
                    let mut n = *state;
                    (setup && n.apply(a).is_ok()).then_some(n)
                }) {
                    open.push((i, n));
                }
            }
        }
        open.sort_by_key(|o| std::cmp::Reverse(scores[o.0]));
        if setup {
            if self.search.setup_beam > 0 {
                for (k, (i, next)) in open.iter().enumerate() {
                    // A placement not played out is not comparable with one
                    // that was.
                    scores[*i] = if k < self.search.setup_beam {
                        self.standing(&self.play_out_setup(next), me, Pending::default())
                    } else {
                        i64::MIN
                    };
                }
            }
            return scores;
        }
        for (i, next) in open.iter().take(self.search.beam) {
            scores[*i] = self.line(next, me, self.search.depth - 1, scores[*i]);
        }
        // Offers last, against the best there is to do without one.
        let stay = scores.iter().copied().max().unwrap_or(i64::MIN);
        self.offers(state, me, legal, stay, &mut scores);
        scores
    }
}

impl Policy for DeepHeuristic {
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        debug_assert!(!legal.is_empty());
        if legal.len() == 1 {
            return legal[0];
        }
        let scores = self.scores(state, state.decider() as usize, legal);
        let best = scores.iter().copied().max().unwrap_or(i64::MIN);
        let tied: Vec<Action> = (legal.iter().zip(&scores))
            .filter(|(_, s)| **s == best)
            .map(|(a, _)| *a)
            .collect();
        tied[self.inner.rng.below(Stream::Dice, tied.len() as u32) as usize]
    }

    /// The judge's own rule unchanged. Somebody else is holding the turn, so there is
    /// no line of this seat's own to look down.
    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        match &mut self.judge {
            Some(judge) => judge.market.accepts(state, seat, offer),
            None => self.inner.accepts(state, seat, offer),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settle_market;
    use carranta_core::action::{ROAD_COST, SETTLEMENT_COST};
    use carranta_core::rng::Rng;
    use carranta_core::state::{DevCard, TradeMode};

    /// Play `seed` with lookahead in every chair, showing each decision.
    fn play(seed: u64, mut see: impl FnMut(&State, &[Action], Action)) -> State {
        let mut bots: Vec<_> = (0..4).map(|i| DeepHeuristic::new(seed * 7 + i)).collect();
        let mut s = State::new(4, seed).with_trade_mode(TradeMode::Full);
        let mut legal = Vec::new();
        for _ in 0..20_000 {
            if matches!(s.phase, Phase::GameOver { .. }) {
                break;
            }
            s.legal_into(&mut legal);
            let a = bots[s.decider() as usize].choose(&s, &legal);
            see(&s, &legal, a);
            s.apply(a).expect("the chosen move is legal");
            let mut all: Vec<&mut dyn Policy> =
                bots.iter_mut().map(|b| b as &mut dyn Policy).collect();
            settle_market(&mut s, &mut all);
            s.assert_invariants();
        }
        s
    }

    #[test]
    fn games_finish_and_replay() {
        for seed in 0..3 {
            let mut moves = Vec::new();
            let end = play(seed, |_, legal, a| {
                assert!(legal.contains(&a));
                moves.push(a);
            });
            assert!(matches!(end.phase, Phase::GameOver { .. }));
            let mut again = Vec::new();
            play(seed, |_, _, a| again.push(a));
            assert_eq!(moves, again);
        }
    }

    #[test]
    fn what_has_not_happened_changes_no_score() {
        // The dice stream and the order of the deck are the two things a search
        // that applied too much would read.
        let bot = DeepHeuristic::new(1);
        let mut looked = 0;
        play(5, |s, legal, _| {
            let me = s.decider() as usize;
            let mut other = *s;
            other.rng = Rng::new(0xDEAD);
            other.dev_deck = [DevCard::VictoryPoint; carranta_core::state::DEV_DECK_SIZE];
            assert_eq!(bot.scores(s, me, legal), bot.scores(&other, me, legal));
            looked += 1;
        });
        assert!(looked > 50);
    }

    #[test]
    fn a_road_is_built_for_the_settlement_behind_it() {
        // Cards for a road and a settlement, and nowhere to settle yet: the
        // road has to be one that opens a site, and the site has to be taken.
        let mut tried = 0;
        for seed in 0..40 {
            let mut bot = DeepHeuristic::new(seed);
            let mut s = State::new(4, seed);
            let mut legal = Vec::new();
            while !matches!(s.phase, Phase::PreRoll) {
                s.legal_into(&mut legal);
                let a = bot.choose(&s, &legal);
                s.apply(a).unwrap();
            }
            s.phase = Phase::Action;
            s.dice = [1, 1];
            let me = s.decider() as usize;
            for r in 0..5 {
                let want = ROAD_COST[r] + SETTLEMENT_COST[r];
                s.supply[r] = s.supply[r] + s.hand[me][r] - want;
                s.hand[me][r] = want;
            }
            let opens = |s: &State| s.settlement_spots(me, false) != 0;
            s.legal_into(&mut legal);
            let can = legal.iter().any(|&a| {
                let mut n = s;
                matches!(a, Action::BuildRoad(_)) && n.apply(a).is_ok() && opens(&n)
            });
            if opens(&s) || !can {
                continue;
            }
            tried += 1;
            let mut offered = legal.clone();
            offered.retain(|a| !matches!(a, Action::ProposeTrade { .. }));
            let first = bot.choose(&s, &offered);
            assert!(matches!(first, Action::BuildRoad(_)), "{first:?}");
            s.apply(first).unwrap();
            assert!(opens(&s), "seed {seed} built a road to nowhere");
            s.legal_into(&mut legal);
            legal.retain(|a| !matches!(a, Action::ProposeTrade { .. }));
            let then = bot.choose(&s, &legal);
            assert!(matches!(then, Action::BuildSettlement(_)), "{then:?}");
        }
        assert!(tried > 5, "only {tried} positions to judge");
    }

    #[test]
    fn a_network_can_do_the_judging() {
        // A network that reads only its own points and production: enough to
        // finish games with, and it has to play the same one twice.
        let out = Net::output_id(features::FEATURES);
        let links = [(0, out, 10.0), (1, out, 2.0), (2, out, 1.0)];
        let net = Net::assemble(features::FEATURES, &links).unwrap();
        let search = Search {
            offers: 4,
            ..Search::default()
        };
        let run = || {
            let mut bots: Vec<_> = (0..4)
                .map(|i| DeepHeuristic::with_net(net.clone(), i, search))
                .collect();
            let mut s = State::new(4, 3).with_ask_allowance(3);
            let (mut legal, mut moves) = (Vec::new(), Vec::new());
            while !matches!(s.phase, Phase::GameOver { .. }) && moves.len() < 300 {
                s.legal_into(&mut legal);
                let a = bots[s.decider() as usize].choose(&s, &legal);
                s.apply(a).expect("the chosen move is legal");
                moves.push(a);
                let mut all: Vec<&mut dyn Policy> =
                    bots.iter_mut().map(|b| b as &mut dyn Policy).collect();
                settle_market(&mut s, &mut all);
            }
            moves
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn plans_end_in_different_places_and_can_be_followed() {
        let bot = DeepHeuristic::new(1);
        let mut listed = 0;
        play(6, |s, _, _| {
            let plans = bot.plans(s, s.decider() as usize, 5);
            assert!(plans.len() <= 5);
            assert!(plans.is_sorted_by(|a, b| a.score >= b.score));
            for (i, p) in plans.iter().enumerate() {
                assert!(plans[..i].iter().all(|q| q.seen != p.seen));
                let mut n = *s;
                for &a in &p.moves {
                    n.apply(a).expect("a plan is made of legal moves");
                }
                listed += 1;
            }
        });
        assert!(listed > 100);
    }
}
