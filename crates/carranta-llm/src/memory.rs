//! What one seat can work out about the cards it cannot see, by remembering.
//!
//! The table's shared count (E-33) is an average that everybody could have: it
//! blurs every steal, and it says nothing of development cards. A seat that
//! pays attention knows more. Nearly every resource moves in public, so what
//! the others may hold is a short list of possible hands, and a steal between
//! two of them is the only thing that makes it longer. Steals this seat was
//! part of it saw. Everything else makes the list shorter: a cost paid, a card
//! offered, a monopoly that left nothing behind.
//!
//! Development cards give themselves away by staying in the hand. Most are
//! played as soon as they may be, and a victory point never is. So each card is
//! remembered with the turns its owner has passed it up, and every way the
//! cards could be is weighed by how likely it was to look like this.
//!
//! [`Memory::saw`] has to be told of every move, as it happens.

use std::collections::BTreeMap;

use carranta_core::Action;
use carranta_core::counting::SCALE;
use carranta_core::rng::{Rng, Stream};
use carranta_core::state::{DEV_DECK, DEV_DECK_SIZE, DevCard, State, WINNING_VP};

type Hands = [[u8; 5]; 4];
/// A seat's unplayed cards: what each would be, and its owner's turns since.
type Cards = Vec<(u8, u8)>;

/// Cards by kind, and how many of those were bought this turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Held(pub [u8; 5], pub [u8; 5]);

impl From<Held> for ([u8; 5], [u8; 5]) {
    fn from(h: Held) -> Self {
        (h.0, h.1)
    }
}

/// More possibilities than this and the least likely are forgotten.
const MOST: usize = 4_000;

/// How often a card that may be played is, by kind as [`DevCard`] numbers them
/// and by how many turns it has been waiting: one, two, three, more.
pub type Habits = [[f64; 4]; 5];

/// Of planner v4 at a table of four, by `--example remembering` over a hundred
/// games, evened out where few cards had waited that long.
pub const HABITS: Habits = [
    [0.90, 0.80, 0.75, 0.70],
    [0.0; 4],
    [0.37, 0.37, 0.37, 0.37],
    [0.85, 0.50, 0.50, 0.50],
    [0.52, 0.52, 0.36, 0.36],
];

#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    me: usize,
    habits: Habits,
    /// Everybody's possible hands, and how likely each is.
    pub hands: Vec<(Hands, f64)>,
    /// Each opponent's possible cards, and how well each explains what its
    /// owner did. How many of a kind are left is not in it yet.
    pub cards: [Vec<(Cards, f64)>; 4],
    /// Cards played so far, by kind.
    played: [u8; 5],
    /// Times what was seen fitted nothing thought possible. Never, if it was
    /// told of every move.
    pub lost: u32,
}

fn level<K: Ord>(all: BTreeMap<K, f64>) -> Vec<(K, f64)> {
    let mut all: Vec<(K, f64)> = all.into_iter().filter(|x| x.1 > 0.0).collect();
    if all.len() > MOST {
        all.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        all.truncate(MOST);
    }
    let sum: f64 = all.iter().map(|x| x.1).sum();
    all.iter_mut().for_each(|x| x.1 /= sum);
    all
}

fn kind_played(a: Action) -> Option<u8> {
    Some(match a {
        Action::PlayMilitia => DevCard::Militia,
        Action::PlayRoadBuilding => DevCard::RoadBuilding,
        Action::PlayInvention(_) => DevCard::Invention,
        Action::PlayMonopoly(_) => DevCard::Monopoly,
        _ => return None,
    } as u8)
}

impl Memory {
    /// From the first move on.
    pub fn new(me: usize, habits: Habits) -> Self {
        Memory {
            me,
            habits,
            hands: vec![([[0; 5]; 4], 1.0)],
            cards: core::array::from_fn(|_| vec![(Vec::new(), 1.0)]),
            played: [0; 5],
            lost: 0,
        }
    }

    /// `action` took the table from `before` to `after`; without one, players
    /// traded. Nothing this seat could not see is read from either.
    pub fn saw(&mut self, before: &State, action: Option<Action>, after: &State) {
        let who = before.decider() as usize;
        match action {
            Some(Action::MoveRobber {
                victim: Some(v), ..
            }) if who != self.me && v as usize != self.me => {
                if after.hand_size(v as usize) < before.hand_size(v as usize) {
                    self.stolen(who, v as usize);
                }
            }
            _ => self.public(before, action, after),
        }
        let Some(action) = action else { return };
        if let Some(kind) = kind_played(action) {
            self.played[kind as usize] += 1;
            if who != self.me {
                self.card_played(who, kind);
            }
        }
        if who == self.me {
            return;
        }
        match action {
            Action::BuyDev => {
                let mut all = BTreeMap::new();
                for (c, w) in &self.cards[who] {
                    for (kind, _) in DEV_DECK {
                        let mut c = c.clone();
                        c.push((kind as u8, 0));
                        c.sort_unstable();
                        *all.entry(c).or_insert(0.0) += w;
                    }
                }
                self.cards[who] = level(all);
            }
            Action::EndTurn => self.turn_over(before, who),
            _ => {}
        }
    }

    /// One card between two others, and nobody here saw which.
    fn stolen(&mut self, thief: usize, victim: usize) {
        let mut all = BTreeMap::new();
        for (h, w) in &self.hands {
            let size: u8 = h[victim].iter().sum();
            for r in 0..5 {
                if h[victim][r] > 0 {
                    let mut n = *h;
                    n[victim][r] -= 1;
                    n[thief][r] += 1;
                    *all.entry(n).or_insert(0.0) += w * f64::from(h[victim][r]) / f64::from(size);
                }
            }
        }
        self.hands = level(all);
    }

    /// Cards that moved in the open, or that this seat took or lost.
    fn public(&mut self, before: &State, action: Option<Action>, after: &State) {
        let who = before.decider() as usize;
        let mut all = BTreeMap::new();
        'hands: for (h, w) in &self.hands {
            let mut n = *h;
            for q in 0..before.players as usize {
                for r in 0..5 {
                    let moved = i16::from(after.hand[q][r]) - i16::from(before.hand[q][r]);
                    let Ok(now) = u8::try_from(i16::from(n[q][r]) + moved) else {
                        continue 'hands;
                    };
                    n[q][r] = now;
                }
            }
            let fits = match action {
                // Everybody gave up all they had.
                Some(Action::PlayMonopoly(r)) => {
                    (0..before.players as usize).all(|q| q == who || n[q][r as usize] == 0)
                }
                // An offer shows that its maker can pay.
                Some(Action::ProposeTrade { by, give, .. }) => {
                    (0..5).all(|r| n[by as usize][r] >= give[r])
                }
                _ => true,
            };
            if fits {
                *all.entry(n).or_insert(0.0) += w;
            }
        }
        if all.is_empty() {
            self.lost += 1;
            all.insert(super::veil::veil(after, self.me).hand, 1.0);
        }
        self.hands = level(all);
    }

    fn habit(&self, (kind, age): (u8, u8)) -> f64 {
        self.habits[kind as usize][usize::from(age.clamp(1, 4)) - 1]
    }

    fn card_played(&mut self, who: usize, kind: u8) {
        let mut all = BTreeMap::new();
        for (c, w) in &self.cards[who] {
            for i in (0..c.len()).filter(|&i| c[i].0 == kind && c[i].1 > 0) {
                let mut n = c.clone();
                n.remove(i);
                *all.entry(n).or_insert(0.0) += w * self.habit(c[i]);
            }
        }
        self.keep_cards(who, all);
    }

    /// `who` has finished a turn: what was not played says something, and so
    /// does not having won.
    fn turn_over(&mut self, before: &State, who: usize) {
        let shown = before.public_victory_points(who);
        let mut all = BTreeMap::new();
        for (c, w) in &self.cards[who] {
            let points = c.iter().filter(|x| x.0 == DevCard::VictoryPoint as u8);
            if shown + points.count() as u32 >= WINNING_VP {
                continue;
            }
            let mut w = *w;
            if !before.dev_played_this_turn {
                for &x in c.iter().filter(|x| x.1 > 0) {
                    w *= 1.0 - self.habit(x);
                }
            }
            let mut n: Cards = c.iter().map(|x| (x.0, (x.1 + 1).min(4))).collect();
            n.sort_unstable();
            *all.entry(n).or_insert(0.0) += w;
        }
        self.keep_cards(who, all);
    }

    fn keep_cards(&mut self, who: usize, all: BTreeMap<Cards, f64>) {
        let kept = level(all);
        if kept.is_empty() {
            self.lost += 1;
        } else {
            self.cards[who] = kept;
        }
    }

    /// The table's count, as this seat knows it: still an average, over the
    /// hands that are possible.
    pub fn sharpen(&self, s: &mut State) {
        for q in (0..s.players as usize).filter(|&q| q != self.me) {
            let size = s.hand_size(q) * SCALE;
            let mut row: [u32; 5] = core::array::from_fn(|r| {
                let mean: f64 = self.hands.iter().map(|(h, w)| w * f64::from(h[q][r])).sum();
                (mean * f64::from(SCALE)).round() as u32
            });
            // Rounding, so that the row still adds up to the hand.
            let big = (0..5).max_by_key(|&r| row[r]).expect("five resources");
            let others: u32 = (0..5).filter(|&r| r != big).map(|r| row[r]).sum();
            row[big] = size.saturating_sub(others);
            s.counting.expected[q] = row;
        }
    }

    /// Cards nobody has shown this seat, by kind.
    pub fn unseen(&self, v: &State) -> [u8; 5] {
        let mut left = [0; 5];
        for (kind, count) in DEV_DECK {
            let k = kind as usize;
            left[k] = count - self.played[k] - v.dev_held[self.me][k];
        }
        left
    }

    /// Every way the others' cards could be together, each seat's by kind and
    /// how many of those are fresh, and how likely each way is.
    pub fn holdings(&self, v: &State) -> Vec<([Held; 4], f64)> {
        let mut ways = vec![([Held::default(); 4], self.unseen(v), 1.0)];
        for q in (0..v.players as usize).filter(|&q| q != self.me) {
            let mut mine: BTreeMap<Held, f64> = BTreeMap::new();
            for (c, w) in &self.cards[q] {
                let mut h = Held::default();
                for &(kind, age) in c {
                    h.0[kind as usize] += 1;
                    h.1[kind as usize] += u8::from(age == 0);
                }
                *mine.entry(h).or_insert(0.0) += w;
            }
            ways = (ways.iter())
                .flat_map(|&(all, left, w)| {
                    mine.iter().filter_map(move |(h, own)| {
                        let (mut all, mut left, mut w) = (all, left, w * own);
                        all[q] = *h;
                        for (k, l) in left.iter_mut().enumerate() {
                            for _ in 0..h.0[k] {
                                // As many ways to have drawn it as are left.
                                w *= f64::from(*l);
                                *l = l.checked_sub(1)?;
                            }
                        }
                        (w > 0.0).then_some((all, left, w))
                    })
                })
                .collect();
        }
        let sum: f64 = ways.iter().map(|x| x.2).sum();
        ways.into_iter().map(|(h, _, w)| (h, w / sum)).collect()
    }

    /// One way everything this seat cannot see could be, `v` being the veiled
    /// position, as often as it is likely.
    pub fn deal(&self, v: &State, seed: u64) -> State {
        let mut n = *v;
        let mut rng = Rng::new(seed);
        let mut pick = |weights: &mut dyn Iterator<Item = f64>, sum: f64| {
            let mut at = f64::from(rng.below(Stream::Steal, 1 << 30)) / f64::from(1 << 30) * sum;
            let mut last = None;
            for (i, w) in weights.enumerate().filter(|x| x.1 > 0.0) {
                last = Some(i);
                at -= w;
                if at < 0.0 {
                    break;
                }
            }
            last
        };
        if let Some(i) = pick(&mut self.hands.iter().map(|x| x.1), 1.0) {
            for q in (0..v.players as usize).filter(|&q| q != self.me) {
                // Told of every move, the sizes agree.
                if self.hands[i].0[q].iter().sum::<u8>() as u32 == v.hand_size(q) {
                    n.hand[q] = self.hands[i].0[q];
                }
            }
        }
        let mut left = self.unseen(v);
        let ways = self.holdings(v);
        if let Some(i) = pick(&mut ways.iter().map(|x| x.1), 1.0) {
            for q in (0..v.players as usize).filter(|&q| q != self.me) {
                (n.dev_held[q], n.dev_fresh[q]) = ways[i].0[q].into();
                for (l, h) in left.iter_mut().zip(n.dev_held[q]) {
                    *l -= h;
                }
            }
        }
        let mut rest: Vec<DevCard> = Vec::with_capacity(DEV_DECK_SIZE);
        for (kind, _) in DEV_DECK {
            rest.extend((0..left[kind as usize]).map(|_| kind));
        }
        rng.shuffle(Stream::DevDeck, &mut rest);
        for (slot, card) in n.dev_deck[n.dev_drawn as usize..].iter_mut().zip(rest) {
            *slot = card;
        }
        n.rng = Rng::new(seed ^ 0xD1CE);
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::veil::veil;
    use carranta_bot::{Heuristic, Policy, settle_market};
    use carranta_core::state::{OfferShapes, Phase, TradeMode};

    const HABITS: Habits = [
        [0.6, 0.5, 0.4, 0.3],
        [0.0; 4],
        [0.5, 0.4, 0.3, 0.2],
        [0.5, 0.4, 0.3, 0.2],
        [0.5, 0.4, 0.3, 0.2],
    ];

    /// Every step of a few trading games, before and after.
    fn steps(
        seeds: std::ops::Range<u64>,
        mut see: impl FnMut(u64, &State, Option<Action>, &State),
    ) {
        for seed in seeds {
            let mut s = State::new(4, seed)
                .with_trade_mode(TradeMode::Full)
                .with_offer_shapes(OfferShapes::Mixed {
                    give: Some(2),
                    want: 2,
                })
                .with_ask_allowance(3);
            let mut bots: Vec<_> = (0..4).map(Heuristic::new).collect();
            let mut legal = Vec::new();
            while !matches!(s.phase, Phase::GameOver { .. }) {
                s.legal_into(&mut legal);
                let before = s;
                let a = bots[s.decider() as usize].choose(&s, &legal);
                s.apply(a).unwrap();
                see(seed, &before, Some(a), &s);
                let before = s;
                let mut all: Vec<&mut dyn Policy> = bots.iter_mut().map(|b| b as _).collect();
                if settle_market(&mut s, &mut all) > 0 {
                    see(seed, &before, None, &s);
                }
            }
        }
    }

    #[test]
    fn the_truth_is_always_among_what_it_thinks_possible() {
        let (mut game, mut all) = (u64::MAX, Vec::new());
        let (mut sure, mut looked) = (0, 0);
        steps(0..8, |g, before, a, after| {
            if g != game {
                (game, all) = (g, (0..4).map(|me| Memory::new(me, HABITS)).collect());
            }
            for (me, m) in all.iter_mut().enumerate() {
                m.saw(before, a, after);
                assert_eq!(m.lost, 0, "seat {me} after {a:?}");
                assert!(m.hands.iter().any(|(h, _)| *h == after.hand), "{a:?}");
                assert!((m.hands.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-9);
                looked += 1;
                sure += u32::from(m.hands.len() == 1);
                for q in (0..4).filter(|&q| q != me) {
                    let held = |c: &Cards| {
                        let mut n = [0; 5];
                        c.iter().for_each(|x| n[x.0 as usize] += 1);
                        n
                    };
                    let known = m.cards[q].iter().any(|(c, _)| held(c) == after.dev_held[q]);
                    assert!(known, "seat {q}'s cards after {a:?}");
                }
            }
        });
        println!("sure of every hand {sure} of {looked} times");
        assert!(sure > 0 && sure < looked);
    }

    #[test]
    fn it_never_looks_at_what_it_could_not_see() {
        let (mut game, mut pair) = (u64::MAX, None);
        let (mut steals, mut buys) = (0, 0);
        steps(10..16, |g, before, a, after| {
            if g != game {
                (game, pair) = (g, Some((Memory::new(1, HABITS), Memory::new(1, HABITS))));
            }
            let (m, blind) = pair.as_mut().unwrap();
            m.saw(before, a, after);
            // The same move with another card stolen and other cards held.
            let (mut b, mut n) = (*before, *after);
            let who = before.decider() as usize;
            if let Some(Action::MoveRobber {
                victim: Some(v), ..
            }) = a
                && who != 1
                && v != 1
            {
                n.hand[who].rotate_left(1);
                n.hand[v as usize].rotate_left(2);
                steals += 1;
            }
            for q in [0, 2, 3] {
                buys += u32::from(n.dev_count(q) > 0);
                for s in [&mut b, &mut n] {
                    s.dev_held[q].rotate_left(1);
                    s.dev_fresh[q].rotate_left(1);
                }
            }
            for s in [&mut b, &mut n] {
                s.dev_deck.reverse();
                s.rng = Rng::new(1);
            }
            blind.saw(&b, a, &n);
            assert!(m == blind, "{a:?}");
        });
        assert!(steals > 10 && buys > 100);
    }

    #[test]
    fn a_deal_fits_all_that_is_known() {
        let (mut game, mut m) = (u64::MAX, None);
        let (mut k, mut varied) = (0u64, 0);
        steps(20..24, |g, before, a, after| {
            if g != game {
                (game, m) = (g, Some(Memory::new(2, HABITS)));
            }
            let m = m.as_mut().unwrap();
            m.saw(before, a, after);
            let v = veil(after, 2);
            let mut deals = Vec::new();
            for _ in 0..3 {
                k += 1;
                let n = m.deal(&v, k);
                assert_eq!(n, m.deal(&v, k), "the same seed deals the same");
                assert_eq!(
                    (n.hand[2], n.dev_held[2]),
                    (after.hand[2], after.dev_held[2])
                );
                for q in 0..4 {
                    assert_eq!(n.hand_size(q), after.hand_size(q));
                    assert_eq!(n.dev_count(q), after.dev_count(q));
                }
                for r in 0..5 {
                    let held: u8 = n.hand.iter().map(|h| h[r]).sum();
                    assert_eq!(held + n.supply[r], 19, "the bank adds up");
                }
                for (card, count) in DEV_DECK {
                    let c = card as usize;
                    let held: u8 = n.dev_held.iter().map(|h| h[c]).sum();
                    let deck = &n.dev_deck[n.dev_drawn as usize..];
                    let left = deck.iter().filter(|x| **x == card).count() as u8;
                    assert_eq!(held + left + m.played[c], count, "{card:?}");
                }
                deals.push((n.hand, n.dev_held));
            }
            varied += u32::from(deals[0] != deals[1]);
            let mut s = *after;
            m.sharpen(&mut s);
            for q in 0..4 {
                let row: u32 = s.counting.expected[q].iter().sum();
                assert_eq!(row, s.hand_size(q) * SCALE);
            }
        });
        assert!(varied > 100);
    }
}
