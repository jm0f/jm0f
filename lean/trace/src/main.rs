//! Writes games down step by step, for `lean/Check.lean` to play again.
//!
//!     lean-trace <bot games> <random games> <folder of saved games>...
//!
//! A count of games may also be a range of seeds, as in `40-80`, to split a long
//! run into parts.
//!
//! Every position goes out in full with the moves the engine allows there, so
//! the Lean rules are asked about each step on its own, and a step they do not
//! cover costs that step rather than the rest of the game.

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

fn position(out: &mut impl Write, s: &State) {
    let mut n = vec![u64::from(s.players), u64::from(s.to_act)];
    n.push(match s.phase {
        Phase::SetupSettlement { .. } | Phase::SetupRoad { .. } => 0,
        Phase::PreRoll => 1,
        Phase::Action => 2,
        Phase::Discard => 3,
        Phase::MoveRobber { from_militia } => 4 + u64::from(from_militia && s.dice == [0, 0]),
        Phase::GameOver { winner } => 6 + u64::from(winner),
    });
    n.push(u64::from(s.robber));
    n.push(u64::from(s.free_roads));
    for p in 0..MAX_PLAYERS {
        n.extend(s.hand[p].iter().map(|&c| u64::from(c)));
    }
    n.extend(s.supply.iter().map(|&c| u64::from(c)));
    for p in 0..MAX_PLAYERS {
        let built = s.settlements[p].count_ones() + 2 * s.cities[p].count_ones();
        n.push(u64::from(s.victory_points(p) - built));
    }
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
    numbers(out, "S", &n);

    // What the engine offers, and then what it accepts when simply asked.
    let mut legal = Vec::new();
    s.legal_into(&mut legal);
    let mut offered: Vec<u64> = legal.iter().filter_map(code).collect();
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
        _ => return None,
    })
}

/// Every move the Lean rules know, possible or not.
static EVERY: std::sync::LazyLock<Vec<Action>> = std::sync::LazyLock::new(|| {
    let mut all = vec![Action::Roll, Action::EndTurn];
    all.extend((0..72).map(Action::BuildRoad));
    all.extend((0..54).flat_map(|v| [Action::BuildSettlement(v), Action::BuildCity(v)]));
    for give in RESOURCES {
        all.extend(RESOURCES.map(|take| Action::Trade { give, take }));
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

fn moved(out: &mut impl Write, before: &State, a: Action, luck: Resolved, after: &State) {
    match a {
        Action::Roll => {
            let [x, y] = after.dice;
            numbers(out, "M", &[1, x.into(), y.into()]);
        }
        // A road from a card costs nothing, and cards are not in the model.
        Action::BuildRoad(e) if before.free_roads == 0 => numbers(out, "M", &[2, e.into()]),
        Action::BuildSettlement(v) => numbers(out, "M", &[3, v.into()]),
        Action::BuildCity(v) => numbers(out, "M", &[4, v.into()]),
        Action::Trade { give, take } => numbers(out, "M", &[5, give as u64, take as u64]),
        Action::EndTurn => numbers(out, "M", &[6]),
        Action::Discard { player, resource } => {
            numbers(out, "M", &[7, player.into(), resource as u64]);
        }
        Action::MoveRobber { hex, victim } => {
            let card = match luck {
                Resolved::Steal(Some(r)) => 1 + r as u64,
                _ => 0,
            };
            let victim = victim.map_or(0, |v| 1 + u64::from(v));
            numbers(out, "M", &[8, hex.into(), victim, card]);
        }
        _ => {
            let name = format!("{a:?}");
            let name = name.split([' ', '(', '{']).next().unwrap();
            writeln!(out, "M 0 {name}").unwrap();
        }
    }
}

fn board(out: &mut impl Write, name: &str, s: &State) {
    writeln!(out, "G {} {name}", u8::from(s.rules >= 3)).unwrap();
    let mut n = Vec::new();
    for h in 0..19 {
        n.push(s.terrain[h] as u64);
        n.push(s.number[h].into());
    }
    for v in 0..54 {
        n.push((0..6).map(|k| (s.ports[k] >> v & 1) << k).sum());
    }
    numbers(out, "B", &n);
    position(out, s);
}

/// Returns whether the engine still accepts every move of the game.
fn play(out: &mut impl Write, s: &mut State, a: Action) -> bool {
    let before = *s;
    let Ok(luck) = s.apply_recorded(a) else {
        return false;
    };
    moved(out, &before, a, luck, s);
    position(out, s);
    true
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seeds = |text: &str| {
        let (from, to) = text.split_once('-').unwrap_or(("0", text));
        from.parse::<u64>().expect("a number")..to.parse::<u64>().expect("a number")
    };
    let (bots, random) = (seeds(&args[0]), seeds(&args[1]));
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
    for dir in &args[2..] {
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
            let mut s = carranta_ui::Session::opening(g.seats, g.seed, g.mode, g.rules);
            // Written only if it replays whole: see `Session::replay`.
            if carranta_ui::Session::replay(g.seats, g.seed, g.mode, g.rules, &g.moves).is_none() {
                eprintln!("does not replay under this engine: {}", g.id);
                continue;
            }
            board(out, &format!("saved-{}", g.id), &s);
            for step in &g.moves {
                if let Step::Move(a) = step {
                    assert!(play(out, &mut s, *a));
                }
            }
        }
    }

    for (seeds, kind) in [(bots, "bots"), (random, "random")] {
        for seed in seeds {
            let seats = 3 + (seed % 2) as u8;
            let mut s = State::new(seats, 1000 + seed).with_trade_mode(TradeMode::Disabled);
            board(out, &format!("{kind}-{seed}"), &s);
            let mut bot = Heuristic::new(seed);
            let mut dice = carranta_bot::RandomPolicy::new(seed);
            let mut legal = Vec::new();
            for _ in 0..3000 {
                s.legal_into(&mut legal);
                if legal.is_empty() {
                    break;
                }
                let a = if kind == "bots" {
                    bot.choose(&s, &legal)
                } else {
                    dice.choose(&s, &legal)
                };
                assert!(play(out, &mut s, a));
            }
        }
    }
}
