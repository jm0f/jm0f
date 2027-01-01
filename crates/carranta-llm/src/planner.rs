//! A network that judges where a whole turn could lead, and the search that
//! brings it there.
//!
//! [`DeepHeuristic`] follows this seat's own moves up to three deep and plays
//! the setup out to its end; the network says what each ending is worth. It was
//! fitted to what became of such plans when they were played on, so it is not a
//! champion like the others: on its own, a ply deep, it has never been measured.
//!
//! It is only ever shown the position its chair may know ([`veil`]), which is
//! how it was measured too.
//!
//! [`Planner::racing`] is the same player with its four setup moves chosen by
//! [`race_opening`]. Over 400 boards that beat the planner's own opening in
//! 56.1% of games, and won 4.5 and 5.6 points more alone against three others.
//!
//! [`Planner::ahead`] also plays its best plans on before it takes one
//! ([`Playouts`]), in the time it is given.
//!
//! Without that the slowest moves take tens of milliseconds, and an opening by the race up to
//! half a second, so they are worked out aside.
//! Another network or another [`Search`] makes a different player, and needs a
//! version of its own.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use carranta_bot::Policy;
use carranta_bot::deep::{DeepHeuristic, Search};
use carranta_bot::net::Net;
use carranta_core::Action;
use carranta_core::state::State;

use crate::aside::Aside;
use crate::playouts::{Playouts, Stages};
use crate::race::race_opening;
use crate::reach::setting_up;
use crate::veil::veil;

/// Long enough for most moves, and about what a champion takes.
const PATIENCE: Duration = Duration::from_millis(2);

/// The longest a move is played on for. A table waits about this long between
/// bots' moves anyway, and the thinking is done meanwhile.
const LIMIT: Duration = Duration::from_millis(700);

/// What the network's score is worth in wins, as it was fitted with.
const ODDS: [f64; 2] = [0.051719572257484685, -2.3354781023058813];

/// Six plans six times each, then the best three twelve times more.
fn stages() -> Stages {
    vec![(6, 6), (3, 12)]
}

/// The search it was fitted in and measured with.
fn search() -> Search {
    Search {
        // The hand-set worth of a site means nothing in a network's units.
        sites: [0; 3],
        // Offers are the slow part, and eight do as well as all of them.
        offers: 8,
        ..Search::default()
    }
}

pub struct Planner {
    /// Takes the moves, unless `ahead` does, and answers offers. Offers are
    /// answered where a table waits, so never by what may be busy for long.
    bot: Arc<Mutex<DeepHeuristic>>,
    ahead: Option<Arc<Mutex<Playouts>>>,
    aside: Aside,
    race: bool,
}

fn hold<T>(bot: &Mutex<T>) -> MutexGuard<'_, T> {
    bot.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Planner {
    pub fn new(net: Net, seed: u64) -> Self {
        Planner {
            bot: Arc::new(Mutex::new(DeepHeuristic::with_net(net, seed, search()))),
            ahead: None,
            aside: Aside::default(),
            race: false,
        }
    }

    /// The same, opening by the race to ten points.
    pub fn racing(net: Net, seed: u64) -> Self {
        Planner {
            race: true,
            ..Self::new(net, seed)
        }
    }

    /// The same as [`Self::racing`], playing its best plans on.
    pub fn ahead(net: Net, seed: u64) -> Self {
        let p = Playouts::new(net.clone(), seed, search(), ODDS, stages()).within(LIMIT);
        Self::playing(net, seed, p)
    }

    fn playing(net: Net, seed: u64, p: Playouts) -> Self {
        Planner {
            ahead: Some(Arc::new(Mutex::new(p))),
            ..Self::racing(net, seed)
        }
    }

    /// Whether it plays its plans on.
    pub fn plays_ahead(&self) -> bool {
        self.ahead.is_some()
    }

    /// Whether it opens by the race.
    pub fn races(&self) -> bool {
        self.race
    }

    /// What it does here, as something that can be worked out anywhere.
    fn decision(
        &self,
        state: &State,
        legal: &[Action],
    ) -> impl FnOnce() -> Action + Send + 'static {
        let (bot, legal, s) = (self.bot.clone(), legal.to_vec(), *state);
        let ahead = self.ahead.clone();
        let race = self.race && setting_up(state) && legal.len() > 1;
        move || {
            let me = s.decider() as usize;
            if race {
                race_opening(&s, me, &legal)
            } else if let Some(p) = ahead {
                hold(&p).choose(&veil(&s, me), &legal)
            } else {
                hold(&bot).choose(&veil(&s, me), &legal)
            }
        }
    }

    /// Whether [`Policy::choose`] can answer at once. Starts working the move
    /// out if nobody has.
    pub fn ready_move(&mut self, state: &State, legal: &[Action]) -> bool {
        if legal.len() < 2 {
            return true;
        }
        let work = self.decision(state, legal);
        self.aside.ready(state, PATIENCE, work)
    }
}

impl Policy for Planner {
    /// Works the move out on the spot when `ready_move` was not asked first,
    /// which is a table being played out with nobody at it.
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        match self.aside.take(state) {
            Some(a) => a,
            None => self.decision(state, legal)(),
        }
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        hold(&self.bot).accepts(&veil(state, seat), seat, offer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Market;
    use crate::veil::Veiled;
    use carranta_bot::features::FEATURES;
    use carranta_core::state::Phase;
    use std::time::Instant;

    fn net() -> Net {
        let out = Net::output_id(FEATURES);
        let links: Vec<(u32, u32, f64)> = (0..=FEATURES as u32)
            .map(|i| (i, out, (f64::from(i % 5) - 2.0) / 10.0))
            .collect();
        Net::assemble(FEATURES, &links).expect("acyclic")
    }

    #[test]
    fn worked_out_aside_it_plays_what_was_measured() {
        let mut s = Market::Live.open(3);
        let mut planner = Planner::new(net(), 7);
        let mut measured = Veiled(DeepHeuristic::with_net(net(), 7, search()));
        let mut legal = Vec::new();
        for _ in 0..60 {
            if matches!(s.phase, Phase::GameOver { .. }) {
                break;
            }
            s.legal_into(&mut legal);
            let began = Instant::now();
            while !planner.ready_move(&s, &legal) {
                assert!(began.elapsed() < Duration::from_secs(30));
            }
            let a = planner.choose(&s, &legal);
            assert_eq!(a, measured.choose(&s, &legal));
            s.apply(a).unwrap();
        }
    }

    /// The network the lobby seats: a made-up one has no plans worth weighing.
    fn real() -> Net {
        let text = include_str!("../../../bots/planner-4.net");
        Net::parse(text).expect("a network").0
    }

    #[test]
    fn playing_ahead_it_plays_what_was_measured() {
        let fresh = || Playouts::new(real(), 7, search(), ODDS, vec![(6, 2), (3, 2)]);
        let mut s = Market::Live.open(3);
        let mut seated = Planner::playing(real(), 7, fresh());
        let mut measured = Veiled(fresh());
        let (mut legal, mut played) = (Vec::new(), 0);
        for _ in 0..90 {
            s.legal_into(&mut legal);
            let a = if setting_up(&s) {
                // The opening has its own test.
                legal[0]
            } else {
                let began = Instant::now();
                while !seated.ready_move(&s, &legal) {
                    assert!(began.elapsed() < Duration::from_secs(60));
                }
                let a = seated.choose(&s, &legal);
                assert_eq!(a, measured.choose(&s, &legal));
                played += 1;
                a
            };
            s.apply(a).unwrap();
        }
        assert!(played > 50 && measured.0.counts[0] > 5);
    }

    #[test]
    fn an_offer_is_answered_while_it_plays_ahead() {
        let s = Market::Live.open(3);
        let mut p = Planner::ahead(real(), 7);
        let busy = p.ahead.clone().unwrap();
        let _held = hold(&busy);
        // It would wait for ever if the two shared a lock.
        p.accepts(&s, 1, 0);
    }

    #[test]
    fn racing_it_opens_by_the_race_and_then_plays_as_itself() {
        let mut s = Market::Live.open(3);
        let mut racing = Planner::racing(net(), 7);
        let mut plain = Planner::new(net(), 7);
        let (mut legal, mut opened) = (Vec::new(), 0);
        for _ in 0..40 {
            s.legal_into(&mut legal);
            let me = s.decider() as usize;
            let want = if setting_up(&s) {
                // A few will do, and unoptimized the rest are slow.
                legal.truncate(3);
                opened += 1;
                race_opening(&s, me, &legal)
            } else {
                plain.choose(&s, &legal)
            };
            let began = Instant::now();
            while !racing.ready_move(&s, &legal) {
                assert!(began.elapsed() < Duration::from_secs(30));
            }
            assert_eq!(racing.choose(&s, &legal), want);
            s.apply(want).unwrap();
        }
        assert_eq!(opened, 16);
    }

    #[test]
    fn what_other_players_hold_changes_nothing() {
        // Two hands swapped for others of the same size: nobody can tell.
        let mut s = Market::Live.open(5);
        let mut bot = Planner::new(net(), 7);
        let (mut legal, mut looked) = (Vec::new(), 0);
        for _ in 0..120 {
            if matches!(s.phase, Phase::GameOver { .. }) {
                break;
            }
            s.legal_into(&mut legal);
            let me = s.decider() as usize;
            let mut other = s;
            for q in (0..4).filter(|&q| q != me) {
                other.hand[q].rotate_left(1);
            }
            let a = Planner::new(net(), 7).choose(&s, &legal);
            assert_eq!(a, Planner::new(net(), 7).choose(&other, &legal));
            looked += usize::from(other.hand != s.hand);
            s.apply(bot.choose(&s, &legal)).unwrap();
        }
        assert!(looked > 20);
    }
}
