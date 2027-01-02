//! How well a seat that remembers guesses what the others hide.
//!
//! ```text
//! cargo run --release -p carranta-llm --example remembering -- habits 300 [SEED]
//! cargo run --release -p carranta-llm --example remembering -- check 60 [SEED] [FILE]
//! ```
//!
//! `habits` counts how often cards that may be played are, for
//! `carranta_llm::memory::HABITS`. `check` sets what [`Memory`] believes beside
//! the table's count and a blind draw from the unseen cards, at every
//! opponent's hand whenever a turn begins. Four planners play,
//! trading, or four of the champion in FILE.

use carranta_bot::net::Net;
use carranta_bot::policy_net::DeepNetPolicy;
use carranta_bot::{Policy, settle_market};
use carranta_core::Action;
use carranta_core::state::{DevCard, OfferShapes, Phase, State, TradeMode};
use carranta_llm::memory::{HABITS, Memory};
use carranta_llm::planner::Planner;
use carranta_llm::veil::veil;

fn game(net: &Net, planner: bool, seed: u64, mut see: impl FnMut(&State, Option<Action>, &State)) {
    let mut seats: Vec<Box<dyn Policy>> = (0..4)
        .map(|s| {
            let own = seed * 31 + s + 1;
            match planner {
                true => Box::new(Planner::new(net.clone(), own)) as Box<dyn Policy>,
                false => Box::new(DeepNetPolicy::new(net.clone(), own)),
            }
        })
        .collect();
    let mut s = State::new(4, seed)
        .with_trade_mode(TradeMode::Full)
        .with_offer_shapes(OfferShapes::Mixed {
            give: Some(2),
            want: 2,
        })
        .with_ask_allowance(3);
    let mut legal = Vec::new();
    while !matches!(s.phase, Phase::GameOver { .. }) {
        s.legal_into(&mut legal);
        let before = s;
        let a = seats[s.decider() as usize].choose(&s, &legal);
        s.apply(a).unwrap();
        see(&before, Some(a), &s);
        let before = s;
        let mut all: Vec<&mut dyn Policy> = seats.iter_mut().map(|p| &mut **p as _).collect();
        if settle_market(&mut s, &mut all) > 0 {
            see(&before, None, &s);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let games: u64 = args[1].parse().unwrap();
    let seed: u64 = args.get(2).map_or(91_000_000, |s| s.parse().unwrap());
    let file = args.get(3).map_or("bots/planner-4.net", |f| f);
    let planner = args.len() < 4;
    let text = std::fs::read_to_string(file).unwrap();
    let net = Net::parse(&text).unwrap().0;
    if args[0] == "habits" {
        // Turns a card could have been played in, and those it was.
        let mut n = [[[0u32; 2]; 4]; 5];
        for g in 0..games {
            let mut held: [Vec<(usize, usize)>; 4] = Default::default();
            game(&net, planner, seed + g, |before, a, after| {
                let q = before.decider() as usize;
                for k in 0..5 {
                    if after.dev_held[q][k] > before.dev_held[q][k] {
                        held[q].push((k, 0));
                    }
                    if after.dev_held[q][k] < before.dev_held[q][k] {
                        // The longest held: which of two alike is no matter.
                        let i = (0..held[q].len())
                            .filter(|&i| held[q][i].0 == k)
                            .max_by_key(|&i| held[q][i].1)
                            .unwrap();
                        let (_, age) = held[q].remove(i);
                        n[k][age.clamp(1, 4) - 1][0] += 1;
                        n[k][age.clamp(1, 4) - 1][1] += 1;
                    }
                }
                if a == Some(Action::EndTurn) {
                    for c in &mut held[q] {
                        if c.1 > 0 && !before.dev_played_this_turn {
                            n[c.0][c.1.min(4) - 1][0] += 1;
                        }
                        c.1 += 1;
                    }
                }
            });
        }
        for (k, row) in n.iter().enumerate() {
            let p = row.map(|[all, yes]| f64::from(yes) / f64::from(all.max(1)));
            println!("{k}: {p:.2?}  of {:?}", row.map(|x| x[0]));
        }
        return;
    }
    // Hands: looked at, exact and misplaced cards, by the count and by memory.
    let mut h = [0.0f64; 5];
    // Victory points held: squared error of each guess, and by what was said.
    let (mut blind, mut wise, mut cards) = (0.0, 0.0, 0.0);
    let mut said = [[0.0f64; 3]; 5];
    let (mut lost, mut most, mut total) = (0, 0, 0.0);
    for g in 0..games {
        let mut all: Vec<Memory> = (0..4).map(|me| Memory::new(me, HABITS)).collect();
        let mut last = 9;
        game(&net, planner, seed + g, |before, a, after| {
            for m in &mut all {
                m.saw(before, a, after);
                most = most.max(m.hands.len());
            }
            let me = after.to_act as usize;
            if after.phase != Phase::Action || me == last {
                return;
            }
            last = me;
            let m = &all[me];
            let mut sharp = *after;
            m.sharpen(&mut sharp);
            let (old, new) = (veil(after, me), veil(&sharp, me));
            let ways = m.holdings(&old);
            let unseen: f64 = m.unseen(&old).iter().map(|&x| f64::from(x)).sum();
            let points = f64::from(m.unseen(&old)[DevCard::VictoryPoint as usize]);
            for q in (0..4).filter(|&q| q != me) {
                let wrong = |v: &State| -> f64 {
                    (0..5)
                        .map(|r| f64::from(v.hand[q][r].abs_diff(after.hand[q][r])))
                        .sum::<f64>()
                        / 2.0
                };
                if after.hand_size(q) > 0 {
                    h[0] += 1.0;
                    h[1] += f64::from(wrong(&old) == 0.0);
                    h[2] += f64::from(wrong(&new) == 0.0);
                    h[3] += wrong(&old);
                    h[4] += wrong(&new);
                    total += f64::from(after.hand_size(q));
                }
                let n = f64::from(after.dev_count(q));
                if n > 0.0 {
                    let truth = f64::from(after.dev_held[q][DevCard::VictoryPoint as usize]);
                    let mean: f64 = ways.iter().map(|(h, w)| w * f64::from(h[q].0[1])).sum();
                    blind += (n * points / unseen - truth).powi(2);
                    wise += (mean - truth).powi(2);
                    cards += 1.0;
                    let b = ((mean / n) * 5.0).min(4.0) as usize;
                    said[b][0] += n;
                    said[b][1] += mean;
                    said[b][2] += truth;
                }
            }
        });
        lost += all.iter().map(|m| m.lost).sum::<u32>();
    }
    println!(
        "{} hands: exact {:.1}% by the count, {:.1}% by memory; cards misplaced {:.1}%, {:.1}%",
        h[0],
        100.0 * h[1] / h[0],
        100.0 * h[2] / h[0],
        100.0 * h[3] / total,
        100.0 * h[4] / total
    );
    println!(
        "hidden victory points, off by (rms): {:.3} drawn blind, {:.3} by memory, {cards} holdings",
        (blind / cards).sqrt(),
        (wise / cards).sqrt()
    );
    for (b, [n, mean, truth]) in said.iter().enumerate() {
        println!(
            "  said {}-{}%: {n} cards, said {:.1}%, were {:.1}%",
            b * 20,
            b * 20 + 20,
            100.0 * mean / n,
            100.0 * truth / n
        );
    }
    println!("fitted nothing {lost} times; at most {most} possible hands");
}
