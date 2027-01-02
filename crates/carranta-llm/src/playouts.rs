//! The planner, playing its best plans on before it takes one.
//!
//! The search lists a few plans and would take the one its network likes best.
//! Here each is carried out and played on by everybody for two more of this
//! seat's turns, several times, and what came of it is weighed with what the
//! network said. This is how the network was taught, done at the table.
//!
//! It works from the veiled position and nothing else. What the veil hides is
//! dealt again for every play-out, as it could be: hands that add up to what
//! the table can count, cards that could be held, a deck in any order.
//!
//! Only the turn itself and the robber after a roll are played on. Placements,
//! the roll, discards and offers are the planner's. Nobody trades with anybody
//! once a plan is carried out: the network was taught in games without offers,
//! and weighing them takes sixteen times as long.
//!
//! With [`Playouts::remembering`] it knows more than the table's count: what it
//! saw go by narrows the hands and the cards it deals, and the count its
//! network reads.
//!
//! With [`Playouts::within`] it stops when its time is up and goes by the
//! play-outs it has: every plan still in the running has had the same ones.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use carranta_bot::deep::{DeepHeuristic, Plan, Search};
use carranta_bot::features::{Pending, encode};
use carranta_bot::net::Net;
use carranta_bot::{Policy, settle_market};
use carranta_core::Action;
use carranta_core::counting::SCALE;
use carranta_core::rng::{Rng, Stream};
use carranta_core::state::{DEV_DECK, DEV_DECK_SIZE, DevCard, Phase, State, TradeMode};

use super::memory::Memory;
use super::veil::{Veiled, veil};

const KEEP: usize = 6;
const TURNS: u32 = 2;
/// How many play-outs the network's own word is worth. Of the 2.5 points its
/// differences were off by on plans kept aside, 1.9 were the labels' noise over
/// twelve play-outs, which leaves 1.7 of its own: as much as fifteen play-outs.
const TRUST: f64 = 15.0;
/// A plan the network puts this far behind is not worth the time.
const HOPELESS: f64 = 0.08;

/// How many plans go through each stage, and play-outs each gets there.
pub type Stages = Vec<(usize, u64)>;

pub struct Playouts {
    net: Net,
    odds: [f64; 2],
    stages: Stages,
    planner: DeepHeuristic,
    runners: Vec<Veiled<DeepHeuristic>>,
    seed: u64,
    asked: u64,
    limit: Option<Duration>,
    memory: Option<Arc<Mutex<Memory>>>,
    /// Decisions played on, and those where that changed the plan.
    pub counts: [u32; 2],
    /// Those of them that ran out of time.
    pub cut: u32,
}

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

fn over(s: &State) -> Option<usize> {
    match s.phase {
        Phase::GameOver { winner } => Some(winner as usize),
        _ => None,
    }
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// One way everything `me` cannot see could be. `v` is the veiled position.
pub fn deal(v: &State, me: usize, seed: u64) -> State {
    let mut n = *v;
    let mut rng = Rng::new(seed);
    // A hand that could not pay for an offer on the table is dealt again.
    for _ in 0..20 {
        n.hand = hands(v, me, &mut rng);
        let honest = |o: &carranta_core::state::Offer| n.holds(o.from as usize, &o.give);
        if n.live_offers().iter().all(honest) {
            break;
        }
        n.hand = v.hand;
    }
    cards(&mut n, me, &mut rng);
    // The dice do not depend on how much luck the hands took.
    n.rng = Rng::new(seed ^ 0xD1CE);
    n
}

/// Opponents' hands near what was counted, of the right sizes, adding up to
/// what is neither in the bank nor in this hand.
fn hands(v: &State, me: usize, rng: &mut Rng) -> [[u8; 5]; 4] {
    let seats: Vec<usize> = (0..v.players as usize).filter(|&q| q != me).collect();
    let mut out = v.hand;
    let mut left: [i32; 5] =
        core::array::from_fn(|r| 19 - i32::from(v.supply[r]) - i32::from(v.hand[me][r]));
    let mut room = [0i32; 4];
    let mut part = [[0u32; 5]; 4];
    for &q in &seats {
        room[q] = v.hand_size(q) as i32;
        for r in 0..5 {
            let e = v.counting.expected[q][r];
            out[q][r] = (e / SCALE) as u8;
            part[q][r] = e % SCALE;
            room[q] -= i32::from(out[q][r]);
            left[r] -= i32::from(out[q][r]);
        }
    }
    // The count can believe in more of a card than is out there. Whoever is
    // thought to hold most of it gives it up.
    for r in 0..5 {
        while left[r] < 0 {
            let &q = (seats.iter().max_by_key(|&&q| out[q][r])).expect("there are opponents");
            out[q][r] -= 1;
            room[q] += 1;
            left[r] += 1;
        }
    }
    for &q in &seats {
        while room[q] < 0 {
            let r = (0..5).max_by_key(|&r| out[q][r]).expect("five resources");
            out[q][r] -= 1;
            room[q] += 1;
            left[r] += 1;
        }
    }
    while left.iter().any(|&x| x > 0) {
        // The uncertain cards, by how likely each is where it might be.
        let open: Vec<(usize, usize, u32)> = (seats.iter())
            .flat_map(|&q| (0..5).map(move |r| (q, r)))
            .filter(|&(q, r)| room[q] > 0 && left[r] > 0)
            .map(|(q, r)| (q, r, 1 + part[q][r]))
            .collect();
        let mut at = rng.below(Stream::Steal, open.iter().map(|o| o.2).sum());
        let &(q, r, _) = (open.iter())
            .find(|o| {
                let here = at < o.2;
                at = at.saturating_sub(o.2);
                here
            })
            .expect("the draw is below the sum");
        out[q][r] += 1;
        part[q][r] = 0;
        room[q] -= 1;
        left[r] -= 1;
    }
    out
}

/// The cards others hold and the order of the rest, out of those not seen.
fn cards(n: &mut State, me: usize, rng: &mut Rng) {
    let mut pool: Vec<DevCard> = Vec::with_capacity(DEV_DECK_SIZE);
    let militia: u8 = n.militia_played.iter().sum();
    for (card, count) in DEV_DECK {
        let mut gone = n.dev_held[me][card as usize];
        if card == DevCard::Militia {
            gone += militia;
        }
        pool.extend((gone..count).map(|_| card));
    }
    rng.shuffle(Stream::DevDeck, &mut pool);
    // Other cards played are not in the position by name, so any will do.
    let held: u32 = (0..n.players as usize).map(|q| n.dev_count(q)).sum();
    let played = u32::from(n.dev_drawn).saturating_sub(held + u32::from(militia));
    for _ in 0..played {
        let named = |c: &DevCard| !matches!(c, DevCard::Militia | DevCard::VictoryPoint);
        if let Some(i) = pool.iter().position(named) {
            pool.remove(i);
        }
    }
    for q in (0..n.players as usize).filter(|&q| q != me) {
        let fresh: u8 = n.dev_fresh[q].iter().sum();
        let all = n.dev_count(q) as u8;
        (n.dev_held[q], n.dev_fresh[q]) = ([0; 5], [0; 5]);
        for k in 0..all {
            let Some(card) = pool.pop() else { break };
            n.dev_held[q][card as usize] += 1;
            n.dev_fresh[q][card as usize] += u8::from(k < fresh);
        }
    }
    for (slot, card) in n.dev_deck[n.dev_drawn as usize..].iter_mut().zip(pool) {
        *slot = card;
    }
}

fn carry_out(mut n: State, plan: &Plan) -> State {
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

impl Playouts {
    pub fn new(net: Net, seed: u64, search: Search, odds: [f64; 2], stages: Stages) -> Self {
        let bot = |i: u64, s| DeepHeuristic::with_net(net.clone(), seed ^ (i * 0x9E37), s);
        Playouts {
            planner: bot(0, search),
            runners: (1..5).map(|i| Veiled(bot(i, quick()))).collect(),
            net,
            odds,
            stages,
            seed,
            asked: 0,
            limit: None,
            memory: None,
            counts: [0; 2],
            cut: 0,
        }
    }

    /// The same, starting no more play-outs once a move has taken this long.
    /// What it then takes depends on the computer, so a measurement that is to
    /// be repeated goes without.
    pub fn within(mut self, limit: Duration) -> Self {
        self.limit = Some(limit);
        self
    }

    /// The same, going by what it remembers. Whoever holds the other end tells
    /// `memory` of every move.
    pub fn remembering(mut self, memory: Arc<Mutex<Memory>>) -> Self {
        self.memory = Some(memory);
        self
    }

    /// From here on, go by this memory, which nobody else adds to.
    pub(crate) fn go_by(&mut self, memory: Option<Memory>) {
        self.memory = memory.map(|m| Arc::new(Mutex::new(m)));
    }

    fn recall<T>(&self, f: impl FnOnce(&Memory) -> T) -> Option<T> {
        let m = self.memory.as_ref()?;
        Some(f(&m.lock().unwrap_or_else(PoisonError::into_inner)))
    }

    /// The veiled position with the count as `me` remembers it.
    fn recalled(&self, v: &State, me: usize) -> State {
        let sharp = self.recall(|m| {
            let mut s = *v;
            m.sharpen(&mut s);
            veil(&s, me)
        });
        sharp.unwrap_or(*v)
    }

    /// `me`'s chances some turns on.
    fn play_on(&mut self, mut s: State, me: usize) -> f64 {
        s.trade_mode = TradeMode::Disabled;
        s.offer_count = 0;
        // A plan that leaves the turn open still has the rest of it to play.
        let mut left = TURNS + u32::from(s.to_act as usize == me);
        let mut legal = Vec::new();
        for _ in 0..2_000 {
            if let Some(w) = over(&s) {
                return f64::from(u8::from(w == me));
            }
            if left == 0 {
                break;
            }
            let was = s.to_act as usize;
            s.legal_into(&mut legal);
            let a = self.runners[s.decider() as usize].choose(&s, &legal);
            s.apply(a).expect("a bot chose an illegal move");
            let mut all: Vec<&mut dyn Policy> = (self.runners.iter_mut()).map(|b| b as _).collect();
            settle_market(&mut s, &mut all);
            left -= u32::from(was == me && s.to_act as usize != me);
        }
        let seen = encode(&veil(&s, me), me, Pending::default());
        sigmoid(self.odds[0] * self.net.eval(&seen[..self.net.inputs()]) + self.odds[1])
    }

    /// The plan to take out of `plans`, the network's favourite first.
    fn best(&mut self, v: &State, me: usize, plans: &[Plan], began: Instant) -> usize {
        // What the planner scores by is the network's output, scaled.
        let said: Vec<f64> = (plans.iter())
            .map(|p| sigmoid(self.odds[0] * p.score as f64 / 1e9 + self.odds[1]))
            .collect();
        let mut live: Vec<usize> = (0..plans.len())
            .filter(|&i| said[i] > said[0] - HOPELESS)
            .collect();
        if live.len() < 2 {
            return 0;
        }
        self.asked += 1;
        self.counts[0] += 1;
        let (mut sums, mut times) = (vec![0.0; plans.len()], 0);
        let mut late = false;
        for (keep, more) in self.stages.clone() {
            live.truncate(keep);
            let until = times + more;
            while times < until {
                late = self.limit.is_some_and(|l| began.elapsed() >= l);
                if late {
                    break;
                }
                // The same hidden cards and dice under every plan.
                let luck = (self.seed ^ (self.asked << 20)) + times;
                let world = self.recall(|m| m.deal(v, luck));
                let world = world.unwrap_or_else(|| deal(v, me, luck));
                for &i in &live {
                    sums[i] += self.play_on(carry_out(world, &plans[i]), me);
                }
                times += 1;
            }
            let worth = |i: usize| (sums[i] + TRUST * said[i]) / (times as f64 + TRUST);
            live.sort_by(|&a, &b| worth(b).total_cmp(&worth(a)));
            if late {
                self.cut += 1;
                break;
            }
        }
        self.counts[1] += u32::from(live[0] != 0);
        live[0]
    }
}

impl Policy for Playouts {
    /// `v` must be veiled already: nothing here hides anything.
    fn choose(&mut self, v: &State, legal: &[Action]) -> Action {
        let began = Instant::now();
        let v = &self.recalled(v, v.decider() as usize);
        let usual = self.planner.choose(v, legal);
        let turn = match v.phase {
            Phase::Action => true,
            Phase::MoveRobber { .. } => v.dice != [0, 0],
            _ => false,
        };
        if !turn || legal.len() < 2 || matches!(usual, Action::ProposeTrade { .. }) {
            return usual;
        }
        let me = v.decider() as usize;
        let plans = self.planner.plans(v, me, KEEP);
        if plans.len() < 2 {
            return usual;
        }
        match self.best(v, me, &plans, began) {
            // Nothing beat the favourite, so the planner keeps its own move.
            0 => usual,
            i => {
                let a = plans[i].moves.first().copied().unwrap_or(Action::EndTurn);
                if legal.contains(&a) { a } else { usual }
            }
        }
    }

    fn accepts(&mut self, v: &State, seat: usize, offer: usize) -> bool {
        let v = self.recalled(v, seat);
        self.planner.accepts(&v, seat, offer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn net() -> Net {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../bots/planner-4.net");
        Net::parse(&std::fs::read_to_string(file).unwrap())
            .unwrap()
            .0
    }

    /// Every position of a few games between house bots.
    fn positions(seeds: std::ops::Range<u64>, mut see: impl FnMut(&State, &[Action])) {
        for seed in seeds {
            let mut s = State::new(4, seed).with_ask_allowance(3);
            let mut bots: Vec<_> = (0..4).map(carranta_bot::Heuristic::new).collect();
            let mut legal = Vec::new();
            for _ in 0..5_000 {
                if over(&s).is_some() {
                    break;
                }
                s.legal_into(&mut legal);
                see(&s, &legal);
                let a = bots[s.decider() as usize].choose(&s, &legal);
                s.apply(a).unwrap();
                let mut all: Vec<&mut dyn Policy> = bots.iter_mut().map(|b| b as _).collect();
                settle_market(&mut s, &mut all);
            }
        }
    }

    #[test]
    fn a_deal_fits_all_that_is_public() {
        let (mut deals, mut short, mut varied) = (0, 0, 0);
        positions(0..6, |s, _| {
            let me = s.decider() as usize;
            let v = veil(s, me);
            let mut hands = HashSet::new();
            for t in 0..4 {
                let n = deal(&v, me, t);
                assert_eq!(n, deal(&v, me, t), "the same seed deals the same");
                assert_eq!(n.hand[me], s.hand[me]);
                assert_eq!(n.dev_held[me], s.dev_held[me]);
                for q in 0..4 {
                    assert_eq!(n.hand_size(q), s.hand_size(q));
                    assert_eq!(n.dev_count(q), s.dev_count(q));
                }
                // No more of any card than the box holds.
                for (card, count) in DEV_DECK {
                    let held: u8 = n.dev_held.iter().map(|h| h[card as usize]).sum();
                    let left = (n.dev_deck[n.dev_drawn as usize..].iter())
                        .filter(|c| **c == card)
                        .count() as u8;
                    let played = match card {
                        DevCard::Militia => n.militia_played.iter().sum(),
                        _ => 0,
                    };
                    assert!(held + left + played <= count, "{card:?}");
                }
                deals += 1;
                short += u32::from(
                    (0..5).any(|r| n.supply[r] + n.hand.iter().map(|h| h[r]).sum::<u8>() != 19),
                );
                hands.insert(n.hand);
            }
            varied += usize::from(hands.len() > 1);
        });
        println!("{short} of {deals} deals do not add up with the bank; {varied} positions vary");
        assert!(
            short * 50 < deals,
            "{short} of {deals} deals miscount the bank"
        );
        assert!(varied > 0, "every deal is the same one");
    }

    #[test]
    fn out_of_time_it_goes_by_what_it_has() {
        let new = || Playouts::new(net(), 5, quick(), [0.0517, -2.3355], vec![(6, 2), (2, 2)]);
        let (mut none, mut ample, mut all) = (
            new().within(Duration::ZERO),
            new().within(Duration::from_secs(600)),
            new(),
        );
        let mut plain = DeepHeuristic::with_net(net(), 5, quick());
        let mut k = 0u32;
        positions(30..32, |s, legal| {
            k += 1;
            if s.phase != Phase::Action || legal.len() < 2 || k % 5 != 0 {
                return;
            }
            let v = veil(s, s.decider() as usize);
            assert_eq!(none.choose(&v, legal), plain.choose(&v, legal));
            assert_eq!(ample.choose(&v, legal), all.choose(&v, legal));
        });
        assert!(none.counts[0] > 10 && none.cut == none.counts[0]);
        assert_eq!(none.counts[1], 0, "no play-outs, no change of plan");
        assert_eq!((ample.cut, ample.counts), (0, all.counts));
        assert!(all.counts[1] > 0);
    }

    #[test]
    fn hidden_cards_change_nothing() {
        let (mut asked, mut moved) = (0, 0);
        let new = || Playouts::new(net(), 5, quick(), [0.0517, -2.3355], vec![(6, 2), (2, 2)]);
        let mut k = 0u32;
        positions(20..22, |s, legal| {
            k += 1;
            let turn = matches!(s.phase, Phase::Action | Phase::MoveRobber { .. });
            if !turn || legal.len() < 2 || k % 5 != 0 {
                return;
            }
            let me = s.decider() as usize;
            // The same table with the others' cards, the deck and the dice to
            // come all different.
            let mut t = *s;
            t.rng = Rng::new(99);
            t.dev_deck[t.dev_drawn as usize..].reverse();
            let others: Vec<usize> = (0..4).filter(|&q| q != me).collect();
            for &q in &others {
                t.hand[q].rotate_left(2);
                t.dev_held[q].rotate_left(1);
                t.dev_fresh[q].rotate_left(1);
            }
            let (mut a, mut b) = (new(), new());
            let first = a.choose(&veil(s, me), legal);
            assert_eq!(first, b.choose(&veil(&t, me), legal), "it peeked");
            asked += a.counts[0];
            moved += a.counts[1];
        });
        println!("played on {asked} decisions, changed {moved}");
        assert!(asked > 20, "only {asked} decisions were played on");
        assert!(moved > 0, "playing on never changed a plan");
    }
}
