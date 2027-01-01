//! Writes games down step by step, for `lean/Check.lean` to play again.
//!
//!     lean-trace <bot games> <random games> <dealing games> <folder of saved games>...
//!
//! In a dealing game bots play, and make, take and withdraw offers at random.
//!
//! A count of games may also be a range of seeds, as in `40-80`, to split a long
//! run into parts.
//!
//! Every position goes out in full with the moves the engine allows there, so
//! the Lean rules are asked about each step on its own.

use carranta_bot::{Heuristic, Policy};
use carranta_core::state::{MAX_PLAYERS, RESOURCES, TradeMode};
use carranta_core::topology::{edge_endpoints, hex_vertices};
use carranta_core::{Action, Phase, Resolved, State};
use carranta_ui::game::Step;
use std::io::Write;

fn numbers(out: &mut impl Write, tag: &str, n: &[u64]) {
    let text: Vec<String> = n.iter().map(u64::to_string).collect();
    writeln!(out, "{tag} {}", text.join(" ")).unwrap();
}

fn position(out: &mut impl Write, s: &State, luck: &mut Luck) {
    let mut n = vec![u64::from(s.players), u64::from(s.to_act)];
    let mut from = 0;
    n.push(match s.phase {
        Phase::SetupSettlement { round } => round.into(),
        Phase::SetupRoad { round, from: v } => {
            from = v.into();
            2 + u64::from(round)
        }
        Phase::PreRoll => 4,
        Phase::Action => 5,
        Phase::Discard => 6,
        Phase::MoveRobber { .. } => 7,
        Phase::GameOver { winner } => 8 + u64::from(winner),
    });
    n.push(u64::from(s.robber));
    n.push(u64::from(s.free_roads));
    for p in 0..MAX_PLAYERS {
        n.extend(s.hand[p].iter().map(|&c| u64::from(c)));
    }
    n.extend(s.supply.iter().map(|&c| u64::from(c)));
    n.push(s.longest_road.map_or(0, |p| 1 + u64::from(p)));
    n.push(s.largest_militia.map_or(0, |p| 1 + u64::from(p)));
    n.push((s.dice != [0, 0]).into());
    n.push(s.dev_played_this_turn.into());
    for v in 0..54 {
        let has = |set: u64| set >> v & 1 == 1;
        let mut code = 0;
        for p in 0..MAX_PLAYERS {
            if has(s.settlements[p]) {
                code = 1 + p as u64;
            }
            if has(s.cities[p]) {
                code = 5 + p as u64;
            }
        }
        n.push(code);
    }
    for e in 0..72 {
        let owner = (0..MAX_PLAYERS).find(|&p| s.roads[p] >> e & 1 == 1);
        n.push(owner.map_or(0, |p| 1 + p as u64));
    }
    for p in 0..MAX_PLAYERS {
        // Left over from the last seven once nobody is discarding.
        let owing = s.phase == Phase::Discard;
        n.push(if owing { s.discard_left[p].into() } else { 0 });
    }
    for cards in [&s.dev_held, &s.dev_fresh] {
        n.extend(cards.iter().flatten().map(|&c| u64::from(c)));
    }
    n.extend(s.militia_played.iter().map(|&c| u64::from(c)));
    n.extend(s.offers_made.iter().map(|&c| u64::from(c)));
    n.push(s.dev_drawn.into());
    for p in 0..MAX_PLAYERS {
        n.push(s.victory_points(p).into());
    }
    n.push(from);
    for o in s.live_offers() {
        n.extend(offer(o.from, o.to, &o.give, &o.want));
    }
    numbers(out, "S", &n);

    // What the engine offers, and then what it accepts when simply asked.
    let mut legal = Vec::new();
    let mut offered: Vec<u64> = Vec::new();
    for seat in 0..s.players {
        s.legal_for(seat, &mut legal);
        offered.extend(legal.iter().filter_map(code));
    }
    offered.sort_unstable();
    numbers(out, "L", &offered);
    if matches!(s.phase, Phase::GameOver { .. }) {
        return;
    }
    let mut accepted: Vec<u64> = EVERY
        .iter()
        .filter(|&&a| {
            let mut t = *s;
            t.apply(a).is_ok()
        })
        .filter_map(code)
        .collect();
    accepted.sort_unstable();
    numbers(out, "A", &accepted);

    // There are too many offers to ask about all of them, so a few are made up.
    for _ in 0..if s.phase == Phase::Action { 8 } else { 1 } {
        let (by, to, give, want) = made_up(s, luck);
        let mut t = *s;
        let ok = t.apply(Action::ProposeTrade { by, to, give, want }).is_ok();
        let mut n = vec![u64::from(ok)];
        n.extend(offer(by, to, &give, &want));
        numbers(out, "O", &n);
    }
}

fn offer(by: u8, to: Option<u8>, give: &[u8; 5], want: &[u8; 5]) -> Vec<u64> {
    let mut n = vec![by.into(), to.map_or(0, |p| 1 + u64::from(p))];
    n.extend(give.iter().chain(want).map(|&c| u64::from(c)));
    n
}

/// Plain pseudo-random numbers, so that a run can be repeated.
struct Luck(u64);

impl Luck {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
}

/// An offer that may or may not be allowed. Most are nearly right: the giver
/// usually has the cards, and now and then a rule is broken on purpose.
fn made_up(s: &State, luck: &mut Luck) -> (u8, Option<u8>, [u8; 5], [u8; 5]) {
    let by = luck.below(4) as u8;
    let to = [None, Some(luck.below(4) as u8)][luck.below(2) as usize];
    let (mut give, mut want) = ([0; 5], [0; 5]);
    for _ in 0..1 + luck.below(2) {
        let held: Vec<usize> = (0..5)
            .filter(|&r| s.hand[by as usize][r] > give[r])
            .collect();
        let r = if held.is_empty() || luck.below(6) == 0 {
            luck.below(5) as usize
        } else {
            held[luck.below(held.len() as u64) as usize]
        };
        give[r] += 1;
    }
    for _ in 0..luck.below(7).min(2) {
        let r = luck.below(5) as usize;
        if give[r] == 0 || luck.below(6) == 0 {
            want[r] += 1;
        }
    }
    if luck.below(20) == 0 {
        give = [0; 5];
    }
    (by, to, give, want)
}

/// The same numbering `Check.lean` uses for the moves it knows.
fn code(a: &Action) -> Option<u64> {
    Some(match *a {
        Action::Roll => 1,
        Action::EndTurn => 6,
        Action::BuildRoad(e) => 100 + u64::from(e),
        Action::BuildSettlement(v) => 200 + u64::from(v),
        Action::BuildCity(v) => 300 + u64::from(v),
        Action::Trade { give, take } => 400 + 5 * give as u64 + take as u64,
        Action::Discard { player, resource } => 500 + 5 * u64::from(player) + resource as u64,
        Action::MoveRobber { hex, victim } => {
            600 + 5 * u64::from(hex) + victim.map_or(0, |v| 1 + u64::from(v))
        }
        Action::BuyDev => 7,
        Action::PlayMilitia => 8,
        Action::PlayRoadBuilding => 9,
        Action::PlayMonopoly(r) => 10 + r as u64,
        Action::PlayInvention([a, b]) => 20 + 5 * a as u64 + b as u64,
        Action::PlaceSettlement(v) => 700 + u64::from(v),
        Action::PlaceRoad(e) => 800 + u64::from(e),
        Action::WithdrawTrade { offer, by } => 900 + 4 * u64::from(offer) + u64::from(by),
        Action::AcceptTrade { offer, by } => 1000 + 4 * u64::from(offer) + u64::from(by),
        Action::ProposeTrade { .. } => return None,
    })
}

/// Every move the Lean rules know, possible or not.
static EVERY: std::sync::LazyLock<Vec<Action>> = std::sync::LazyLock::new(|| {
    let mut all = vec![Action::Roll, Action::EndTurn, Action::BuyDev];
    all.extend([Action::PlayMilitia, Action::PlayRoadBuilding]);
    all.extend(RESOURCES.map(Action::PlayMonopoly));
    all.extend((0..72).flat_map(|e| [Action::BuildRoad(e), Action::PlaceRoad(e)]));
    all.extend((0..54).flat_map(|v| {
        [
            Action::BuildSettlement(v),
            Action::BuildCity(v),
            Action::PlaceSettlement(v),
        ]
    }));
    for offer in 0..9 {
        all.extend((0..4).flat_map(|by| {
            [
                Action::WithdrawTrade { offer, by },
                Action::AcceptTrade { offer, by },
            ]
        }));
    }
    for give in RESOURCES {
        all.extend(RESOURCES.map(|take| Action::Trade { give, take }));
        all.extend(RESOURCES.map(|other| Action::PlayInvention([give, other])));
        let resource = give;
        all.extend((0..4).map(|player| Action::Discard { player, resource }));
    }
    for hex in 0..19 {
        for victim in [None, Some(0), Some(1), Some(2), Some(3)] {
            all.push(Action::MoveRobber { hex, victim });
        }
    }
    all
});

fn moved(out: &mut impl Write, a: Action, luck: Resolved, after: &State) {
    let n: Vec<u64> = match a {
        Action::Roll => vec![1, after.dice[0].into(), after.dice[1].into()],
        Action::BuildRoad(e) => vec![2, e.into()],
        Action::BuildSettlement(v) => vec![3, v.into()],
        Action::BuildCity(v) => vec![4, v.into()],
        Action::Trade { give, take } => vec![5, give as u64, take as u64],
        Action::EndTurn => vec![6],
        Action::Discard { player, resource } => vec![7, player.into(), resource as u64],
        Action::MoveRobber { hex, victim } => {
            let card = match luck {
                Resolved::Steal(Some(r)) => 1 + r as u64,
                _ => 0,
            };
            vec![8, hex.into(), victim.map_or(0, |v| 1 + u64::from(v)), card]
        }
        Action::PlaceSettlement(v) => vec![9, v.into()],
        Action::PlaceRoad(e) => vec![10, e.into()],
        Action::BuyDev => vec![11],
        Action::PlayMilitia => vec![12],
        Action::PlayRoadBuilding => vec![13],
        Action::PlayInvention([a, b]) => vec![14, a as u64, b as u64],
        Action::PlayMonopoly(r) => vec![15, r as u64],
        Action::ProposeTrade { by, to, give, want } => {
            let mut n = vec![16];
            n.extend(offer(by, to, &give, &want));
            n
        }
        Action::AcceptTrade { offer, by } => vec![17, offer.into(), by.into()],
        Action::WithdrawTrade { offer, by } => vec![18, offer.into(), by.into()],
    };
    numbers(out, "M", &n);
}

fn board(out: &mut impl Write, name: &str, s: &State, luck: &mut Luck) {
    writeln!(out, "G {} {name}", u8::from(s.rules >= 3)).unwrap();
    let mut n = Vec::new();
    for h in 0..19 {
        n.push(s.terrain[h] as u64);
        n.push(s.number[h].into());
    }
    for v in 0..54 {
        n.push((0..6).map(|k| (s.ports[k] >> v & 1) << k).sum());
    }
    n.push(match s.trade_mode {
        TradeMode::Disabled => 0,
        TradeMode::Restricted => 1,
        TradeMode::Full => 2,
    });
    n.extend(s.dev_deck.iter().map(|&c| c as u64));
    numbers(out, "B", &n);
    position(out, s, luck);
}

/// Returns whether the engine still accepts every move of the game.
fn play(out: &mut impl Write, s: &mut State, a: Action, luck: &mut Luck) -> bool {
    let Ok(drawn) = s.apply_recorded(a) else {
        return false;
    };
    moved(out, a, drawn, s);
    position(out, s, luck);
    true
}

/// Something to do on the market, if anything: take or withdraw what is there,
/// or else make an offer.
fn deal(s: &State, luck: &mut Luck) -> Option<Action> {
    // After a double three the market fills up, and after a double four one
    // player makes offers until they have none left. Both limits are rare.
    if s.phase == Phase::Action && (s.dice == [3, 3] || s.dice == [4, 4]) {
        let many = s.dice == [4, 4];
        if many && s.offer_count >= 6 && s.offers_made[s.to_act as usize] < 20 {
            let offer = luck.below(6) as u8;
            let by = s.offers[offer as usize].from;
            return Some(Action::WithdrawTrade { offer, by });
        }
        for _ in 0..40 {
            let (by, to, give, want) = made_up(s, luck);
            let a = Action::ProposeTrade { by, to, give, want };
            let mut t = *s;
            if (!many || by == s.to_act) && t.apply(a).is_ok() {
                return Some(a);
            }
        }
        return None;
    }
    // Some turns are all haggling, so that many offers lie open at once.
    let busy = s.offers_made[s.to_act as usize] >= 2;
    if s.phase != Phase::Action || luck.below(if busy { 8 } else { 2 }) == 0 {
        return None;
    }
    let mut legal = Vec::new();
    let mut open = Vec::new();
    for seat in 0..s.players {
        s.legal_for(seat, &mut legal);
        open.extend(legal.iter().copied().filter(|a| match a {
            Action::AcceptTrade { .. } => true,
            Action::WithdrawTrade { .. } => seat == s.to_act,
            _ => false,
        }));
    }
    let a = if !open.is_empty() && luck.below(if busy { 4 } else { 3 }) == 0 {
        open[luck.below(open.len() as u64) as usize]
    } else {
        let (by, to, give, want) = made_up(s, luck);
        Action::ProposeTrade { by, to, give, want }
    };
    let mut t = *s;
    t.apply(a).is_ok().then_some(a)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seeds = |text: &str| {
        let (from, to) = text.split_once('-').unwrap_or(("0", text));
        from.parse::<u64>().expect("a number")..to.parse::<u64>().expect("a number")
    };
    let (bots, random, deals) = (seeds(&args[0]), seeds(&args[1]), seeds(&args[2]));
    let luck =
        &mut Luck(0x9e37_79b9_7f4a_7c15 ^ bots.start ^ random.start << 16 ^ deals.start << 32);
    let out = &mut std::io::BufWriter::new(std::io::stdout().lock());

    let mut n = Vec::new();
    for h in 0..19 {
        n.extend((0..54).filter(|v| hex_vertices(h) >> v & 1 == 1));
    }
    for e in 0..72 {
        n.extend(edge_endpoints(e).map(u64::from));
    }
    numbers(out, "T", &n);

    let mut seen = std::collections::BTreeSet::new();
    for dir in &args[3..] {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .expect("a folder of games")
            .map(|f| f.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "carranta"))
            .collect();
        files.sort();
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            let Some(g) = carranta_ui::store::decode(&text) else {
                eprintln!("unreadable: {}", path.display());
                continue;
            };
            if g.moves.is_empty() || !seen.insert(g.id.clone()) {
                continue;
            }
            // The Lean rules start at the second revision.
            if g.rules < 2 {
                eprintln!("played under the first rules: {}", g.id);
                continue;
            }
            let mut s = carranta_ui::Session::opening(g.seats, g.seed, g.mode, g.rules);
            // Written only if it replays whole: see `Session::replay`.
            if carranta_ui::Session::replay(g.seats, g.seed, g.mode, g.rules, &g.moves).is_none() {
                eprintln!("does not replay under this engine: {}", g.id);
                continue;
            }
            board(out, &format!("saved-{}", g.id), &s, luck);
            for step in &g.moves {
                if let Step::Move(a) = step {
                    assert!(play(out, &mut s, *a, luck));
                }
            }
        }
    }

    for (seeds, kind) in [(bots, "bots"), (random, "random"), (deals, "deals")] {
        for seed in seeds {
            let seats = 3 + (seed % 2) as u8;
            let mode = match (kind, seed % 3) {
                ("deals", 0) => TradeMode::Restricted,
                ("deals", _) => TradeMode::Full,
                _ => TradeMode::Disabled,
            };
            let mut s = State::new(seats, 1000 + seed).with_trade_mode(mode);
            board(out, &format!("{kind}-{seed}"), &s, luck);
            let mut bot = Heuristic::new(seed);
            let mut dice = carranta_bot::RandomPolicy::new(seed);
            let mut legal = Vec::new();
            for _ in 0..3000 {
                s.legal_into(&mut legal);
                if legal.is_empty() {
                    break;
                }
                // The bots do not know about the offers made for them here.
                legal.retain(|a| {
                    !matches!(
                        a,
                        Action::ProposeTrade { .. }
                            | Action::AcceptTrade { .. }
                            | Action::WithdrawTrade { .. }
                    )
                });
                let a = match (kind, deal(&s, luck)) {
                    ("deals", Some(a)) => a,
                    ("random", _) => dice.choose(&s, &legal),
                    _ => bot.choose(&s, &legal),
                };
                assert!(play(out, &mut s, a, luck));
            }
        }
    }
}
