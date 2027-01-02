//! Bots against bots, once: a fixed list of tables this server plays itself.
//!
//! The exception to the rule that the server never plays bots against bots on
//! its own. It runs only where `CARRANTA_LEAGUE=once` is set, no page or
//! request can start it, and the list has an end: every table has an address
//! worked out from its number, so one that is on disk is never played again
//! and a restart carries on where it stopped.

use std::sync::atomic::{AtomicUsize, Ordering};

use carranta_core::state::TradeMode;

use crate::game::{Pace, Session};
use crate::server::Server;
use crate::store::{Chair, Saved, Setup, game_id};

/// How many tables, two to a round.
pub const TABLES: usize = 750;

/// The field. Every round shuffles all eight and splits them over two tables,
/// so each plays as often as any other and never meets itself.
pub const FIELD: [&str; 8] = [
    "planner-playouts@4",
    "planner-race@4",
    "planner@4",
    "racer@1798",
    "trained@1905",
    "trained@1798",
    "trained@1159",
    "trained@196",
];

const SEED: u64 = 0x2027_0102;

/// Tables played at once: half the eight processors the live server has, so
/// the other half stays with the people on the site.
const AT_ONCE: usize = 4;

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Who sits at table `n`, in seat order.
pub fn lineup(n: usize) -> [&'static str; 4] {
    let mut field = FIELD;
    let round = mix(SEED ^ (n / 2) as u64);
    for i in (1..field.len()).rev() {
        let j = (mix(round ^ ((i as u64) << 32)) % (i as u64 + 1)) as usize;
        field.swap(i, j);
    }
    let from = (n % 2) * 4;
    std::array::from_fn(|i| field[from + i])
}

fn seed_of(n: usize) -> u64 {
    mix(SEED ^ ((n as u64 + 1) << 40))
}

pub fn address(n: usize) -> String {
    game_id(mix(!seed_of(n)))
}

/// Play whichever of the first `tables` are not on disk, `at_once` together.
pub fn play(server: &Server, tables: usize, at_once: usize) -> Result<usize, String> {
    for agent in FIELD {
        if !server.holds(agent) {
            return Err(format!("{agent} is not loaded"));
        }
    }
    let (next, played) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        let work = || -> Result<(), String> {
            loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                if n >= tables {
                    return Ok(());
                }
                if server.store().load(&address(n)).is_some() {
                    continue;
                }
                let saved = table(server, n);
                server.store().save(&saved).map_err(|e| e.to_string())?;
                let done = played.fetch_add(1, Ordering::Relaxed) + 1;
                let won = saved.winner.map_or("nobody", |w| lineup(n)[w as usize]);
                println!(
                    "league: table {n} done, {done} this start, {} s, won by {won}",
                    (crate::server::now() - saved.dealt) / 1000,
                );
            }
        };
        let hands: Vec<_> = (0..at_once).map(|_| s.spawn(work)).collect();
        for h in hands {
            h.join().map_err(|_| "a table broke".to_string())??;
        }
        Ok(played.load(Ordering::Relaxed))
    })
}

/// Table `n`, played to its end.
fn table(server: &Server, n: usize) -> Saved {
    let dealt = crate::server::now();
    let mut session = Session::new(4, seed_of(n), TradeMode::Full)
        .with_pace(Pace::Instant)
        .with_people(&[])
        .with_name("");
    for (seat, agent) in lineup(n).iter().enumerate() {
        server.seat_champion(&mut session, seat as u8, agent);
    }
    session.play_out();
    let (seats, seed, mode) = session.table();
    Saved {
        id: address(n),
        seats,
        seed,
        mode,
        rules: session.rules(),
        name: String::new(),
        // Nobody's, so it is on nobody's page as theirs.
        by: String::new(),
        dealt,
        winner: session.winner(),
        setup: Setup {
            pace: Pace::Instant,
            chairs: (0..seats)
                .map(|s| Chair::bot_as(&session.agent_of(s)))
                .collect(),
            ..Setup::default()
        },
        moves: session.moves().to_vec(),
        times: session.times().to_vec(),
    }
}

/// Start it beside the server, if this is the server that was asked to.
pub fn start_if_asked(server: &'static Server) {
    if std::env::var("CARRANTA_LEAGUE").as_deref() != Ok("once") {
        return;
    }
    std::thread::spawn(move || match play(server, TABLES, AT_ONCE) {
        Ok(n) => println!("league: finished, {n} played since this start"),
        Err(why) => eprintln!("league: stopped, {why}"),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn everybody_plays_as_often_and_never_meets_themselves() {
        let mut games: HashMap<&str, usize> = HashMap::new();
        let mut ids = HashSet::new();
        for n in 0..TABLES {
            let line = lineup(n);
            assert_eq!(line.iter().collect::<HashSet<_>>().len(), 4);
            for a in line {
                *games.entry(a).or_default() += 1;
            }
            assert!(ids.insert(address(n)));
        }
        assert_eq!(games.len(), FIELD.len());
        assert!(games.values().all(|&g| g == TABLES / 2));
    }
}
