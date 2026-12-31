//! A model on the live server: a day's money, and a seat that never waits.
//!
//! The server moves its bots while holding one lock over every table, so a
//! seat that waited for a network answer there would stop every game on the
//! machine. [`RemoteSeat`] therefore splits a decision in two. `ready_*` starts
//! the question on a thread of its own and says at once whether the answer is
//! in; the server asks again a tenth of a second later. `choose` and `accepts`
//! collect what has arrived and never wait for what has not.
//!
//! [`Service`] is shared by every seat and holds the limits: dollars per day,
//! kept on disk so a restart does not hand out a second day's worth, and a
//! pause after the provider refuses work.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use carranta_bot::{Heuristic, Policy};
use carranta_core::Action;
use carranta_core::state::{Offer, State};

use crate::brain::{Ask, Brain, Fault};
use crate::menu::{self, Decision, Menu};
use crate::reach;
use crate::veil::veil;

/// How long a table waits for one answer before the stand-in gives it.
pub const PATIENCE: Duration = Duration::from_secs(4);

/// How long nothing is asked after the provider refused for good. A bad key
/// stays bad, but an outage ends, and nobody should have to restart a server
/// for it.
const PAUSE: Duration = Duration::from_secs(600);

/// Questions out at once over all tables. Each is a thread.
const IN_FLIGHT: usize = 8;

/// What a setup question still has to be completed from, which takes too long to
/// do while the server holds its tables: the position, the seat and the moves.
type Setup = (State, usize, Vec<Action>);

/// Makes a brain that may spend so many dollars.
type Maker = Box<dyn Fn(f64) -> Arc<dyn Brain> + Send + Sync>;

pub struct Service {
    maker: Maker,
    daily: f64,
    file: Option<PathBuf>,
    ledger: Mutex<Ledger>,
    out: AtomicUsize,
}

struct Ledger {
    day: u64,
    /// Spent today by brains already retired.
    before: f64,
    brain: Arc<dyn Brain>,
    paused: Option<Instant>,
}

impl Ledger {
    fn spent(&self) -> f64 {
        self.before + self.brain.spent()
    }
}

/// Days since 1970, UTC.
fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// What the file says was spent on `day`.
///
/// No file is a first day. A file that cannot be understood is a day already
/// used up: the cost of that mistake is one quiet day, and of the other one it
/// is somebody's money.
fn recorded(file: &PathBuf, day: u64, daily: f64) -> f64 {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return 0.0,
        Err(_) => return daily,
    };
    let mut words = text.split_whitespace();
    let parsed = (
        words.next().and_then(|w| w.parse::<u64>().ok()),
        words.next().and_then(|w| w.parse::<f64>().ok()),
    );
    match parsed {
        (Some(d), Some(_)) if d != day => 0.0,
        (Some(_), Some(x)) if x.is_finite() && x >= 0.0 => x,
        _ => daily,
    }
}

impl Service {
    pub fn new(
        daily: f64,
        file: Option<PathBuf>,
        maker: impl Fn(f64) -> Arc<dyn Brain> + Send + Sync + 'static,
    ) -> Arc<Self> {
        let day = today();
        let before = file.as_ref().map_or(0.0, |f| recorded(f, day, daily));
        let brain = maker((daily - before).max(0.0));
        Arc::new(Service {
            maker: Box::new(maker),
            daily,
            file,
            ledger: Mutex::new(Ledger {
                day,
                before,
                brain,
                paused: None,
            }),
            out: AtomicUsize::new(0),
        })
    }

    /// Dollars spent today, and the most that may be.
    pub fn spending(&self) -> (f64, f64) {
        let l = self.ledger.lock().unwrap();
        let spent = if l.day == today() { l.spent() } else { 0.0 };
        (spent, self.daily)
    }

    /// The brain to ask now, or why there is none.
    fn current(&self, day: u64) -> Result<Arc<dyn Brain>, String> {
        let mut l = self.ledger.lock().unwrap();
        if l.day != day {
            l.day = day;
            l.before = 0.0;
            l.paused = None;
            l.brain = (self.maker)(self.daily);
        }
        if let Some(until) = l.paused {
            if Instant::now() < until {
                return Err("paused after the provider refused".into());
            }
            l.before = l.spent();
            l.paused = None;
            l.brain = (self.maker)((self.daily - l.before).max(0.0));
        }
        Ok(l.brain.clone())
    }

    /// One question, answered on the calling thread.
    fn answer(
        &self,
        mut ask: Ask,
        setup: Option<Setup>,
        salt: u64,
    ) -> Result<Vec<Vec<f64>>, String> {
        let brain = self.current(today())?;
        if let Some((s, me, moves)) = setup {
            menu::complete(&s, me, &moves, &mut ask);
        }
        let got = brain.answer(&ask, salt);
        let mut l = self.ledger.lock().unwrap();
        // Written under the lock, so two answers landing together cannot leave
        // the smaller sum on disk.
        if let Some(f) = &self.file {
            let part = f.with_extension("spend-part");
            let line = format!("{} {:.6}\n", l.day, l.spent());
            if let Err(e) = std::fs::write(&part, line).and_then(|()| std::fs::rename(&part, f)) {
                eprintln!("cannot record the model's spending: {e}");
            }
        }
        match got {
            Ok(r) => Ok(r.weights),
            Err(Fault::Miss(why)) => Err(why),
            Err(Fault::Stop(why)) => {
                // Only for the brain that said so: a slow answer from one that
                // has been replaced says nothing about its successor.
                if l.paused.is_none() && Arc::ptr_eq(&l.brain, &brain) {
                    eprintln!("the model stopped answering: {why}");
                    l.paused = Some(Instant::now() + PAUSE);
                }
                Err(why)
            }
        }
    }

    /// Ask on a thread of its own. Nothing arrives if there is no answer.
    fn ask(self: &Arc<Self>, ask: Ask, setup: Option<Setup>, salt: u64) -> Receiver<Vec<Vec<f64>>> {
        let (tx, rx) = channel();
        if self.out.fetch_add(1, Ordering::SeqCst) >= IN_FLIGHT {
            self.out.fetch_sub(1, Ordering::SeqCst);
            return rx;
        }
        let me = self.clone();
        let started = std::thread::Builder::new().spawn(move || {
            let got = me.answer(ask, setup, salt);
            me.out.fetch_sub(1, Ordering::SeqCst);
            if let Ok(w) = got {
                // Nobody listening means the table moved on, which is fine.
                let _ = tx.send(w);
            }
        });
        if started.is_err() {
            self.out.fetch_sub(1, Ordering::SeqCst);
        }
        rx
    }
}

/// Which question an answer belongs to. An answer is used for exactly the
/// question it was given to, so one that arrives after the table has moved on
/// is dropped and never played.
// Two or three exist per seat, so the size of a position is nothing to save.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    Move(State),
    /// An offer, the hand it was put to, and whose turn it was. Not the whole
    /// position: people go on clicking while somebody thinks an offer over,
    /// and none of that changes the question.
    Offer(u8, Offer, [u8; 5]),
}

#[derive(Clone, Copy)]
enum Said {
    Move(Action),
    Answer(bool),
}

struct Waiting {
    key: Key,
    since: Instant,
    patience: Duration,
    answer: Receiver<Vec<Vec<f64>>>,
    /// What the weights are about; `None` for an offer, where they are yes/no.
    menu: Option<Box<Menu>>,
}

/// One chair played by a [`Service`].
pub struct RemoteSeat {
    service: Arc<Service>,
    agent: String,
    /// Who decides when no answer comes, and what the log calls it.
    stand_in: Box<dyn Policy + Send>,
    stand_in_name: String,
    patience: Duration,
    salt: u64,
    waiting: Option<Waiting>,
    held: Option<(Key, Said)>,
    stood_in: bool,
}

impl RemoteSeat {
    /// `agent` is the player's identity, `name@version`.
    pub fn new(service: Arc<Service>, agent: &str, seed: u64) -> Self {
        RemoteSeat {
            service,
            agent: agent.to_string(),
            stand_in: Box::new(Heuristic::new(seed)),
            stand_in_name: "the house bot".to_string(),
            patience: PATIENCE,
            salt: seed,
            waiting: None,
            held: None,
            stood_in: false,
        }
    }

    /// Let somebody better than the house bot stand in. A day's money can run
    /// out in the middle of a game, and the rest of it is then this player's.
    pub fn with_stand_in(mut self, policy: Box<dyn Policy + Send>, name: &str) -> Self {
        self.stand_in = policy;
        self.stand_in_name = name.to_string();
        self
    }

    pub fn with_patience(mut self, patience: Duration) -> Self {
        self.patience = patience;
        self
    }

    pub fn agent(&self) -> &str {
        &self.agent
    }

    /// Who took the last decision, if it was not the model. Asking clears it.
    pub fn stood_in(&mut self) -> Option<String> {
        std::mem::take(&mut self.stood_in).then(|| self.stand_in_name.clone())
    }

    /// Whether a move for this position is in hand. Starts the question if it
    /// has not been asked. Never waits.
    pub fn ready_move(&mut self, state: &State, legal: &[Action]) -> bool {
        let key = Key::Move(*state);
        if self.in_hand(key) {
            return true;
        }
        if !self.asking(key) {
            let me = state.decider() as usize;
            let seen = veil(state, me);
            match menu::outline(&seen, me, legal) {
                Decision::Forced(a) => {
                    self.held = Some((key, Said::Move(a)));
                    return true;
                }
                Decision::Ask(mut m) => {
                    let ask = std::mem::replace(
                        &mut m.ask,
                        Ask {
                            state: serde_json::Value::Null,
                            questions: Vec::new(),
                        },
                    );
                    let setup =
                        reach::setting_up(&seen).then(|| (seen, me, m.first_moves().to_vec()));
                    self.start(key, ask, setup, Some(m));
                }
            }
        }
        self.collect(state, legal, None)
    }

    /// The same for an offer put to this seat.
    pub fn ready_answer(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        let Some(&o) = state.live_offers().get(offer) else {
            return true;
        };
        if !state.may_accept(seat, &o) || !state.holds(seat, &o.want) {
            return true;
        }
        let key = Key::Offer(state.to_act, o, state.hand[seat]);
        if self.in_hand(key) {
            return true;
        }
        if !self.asking(key) {
            let ask = menu::answer_offer(&veil(state, seat), seat, offer);
            self.start(key, ask, None, None);
        }
        self.collect(state, &[], Some((seat, offer)))
    }

    fn in_hand(&self, key: Key) -> bool {
        self.held.as_ref().is_some_and(|(k, _)| *k == key)
    }

    fn asking(&self, key: Key) -> bool {
        self.waiting.as_ref().is_some_and(|w| w.key == key)
    }

    fn start(&mut self, key: Key, ask: Ask, setup: Option<Setup>, menu: Option<Box<Menu>>) {
        self.salt = self
            .salt
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        self.waiting = Some(Waiting {
            key,
            since: Instant::now(),
            // The estimates come before the question, and nobody is mid-turn yet.
            patience: self.patience * if setup.is_some() { 2 } else { 1 },
            answer: self.service.ask(ask, setup, self.salt),
            menu,
        });
    }

    /// Take the answer if it has come, or the stand-in's if it is not coming.
    fn collect(&mut self, state: &State, legal: &[Action], offer: Option<(usize, usize)>) -> bool {
        let Some(w) = &self.waiting else {
            return false;
        };
        let weights = match w.answer.try_recv() {
            Ok(weights) => Some(weights),
            Err(TryRecvError::Empty) if w.since.elapsed() < w.patience => return false,
            Err(_) => None,
        };
        let said = weights.and_then(|x| match &w.menu {
            Some(m) => m.pick(&x).map(Said::Move),
            None => menu::top(x.first()?).map(|i| Said::Answer(i == 0)),
        });
        let key = w.key;
        self.waiting = None;
        let said = said.unwrap_or_else(|| {
            self.stood_in = true;
            match offer {
                None => Said::Move(self.stand_in_move(state, legal)),
                Some((seat, i)) => Said::Answer(self.stand_in.accepts(&veil(state, seat), seat, i)),
            }
        });
        self.held = Some((key, said));
        true
    }

    /// The stand-in is held to the same rule about hidden cards.
    fn stand_in_move(&mut self, state: &State, legal: &[Action]) -> Action {
        self.stand_in
            .choose(&veil(state, state.decider() as usize), legal)
    }
}

impl Policy for RemoteSeat {
    /// The answer in hand, or the stand-in's when `ready_move` was not asked
    /// first, which is a table being played out with nobody at it.
    fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
        match self.held.take() {
            Some((k, Said::Move(a))) if k == Key::Move(*state) => a,
            _ => {
                self.stood_in = true;
                self.stand_in_move(state, legal)
            }
        }
    }

    fn accepts(&mut self, state: &State, seat: usize, offer: usize) -> bool {
        let Some(&o) = state.live_offers().get(offer) else {
            return false;
        };
        if !state.may_accept(seat, &o) || !state.holds(seat, &o.want) {
            return false;
        }
        match self.held.take() {
            Some((k, Said::Answer(yes))) if k == Key::Offer(state.to_act, o, state.hand[seat]) => {
                yes
            }
            _ => {
                self.stood_in = true;
                self.stand_in.accepts(&veil(state, seat), seat, offer)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Reply;

    /// Answers after a while, or not at all, at a cent a time.
    struct Slow {
        wait: Duration,
        fault: Option<fn() -> Fault>,
        calls: Arc<AtomicUsize>,
        spent: Mutex<f64>,
        budget: f64,
    }

    impl Brain for Slow {
        fn answer(&self, ask: &Ask, _: u64) -> Result<Reply, Fault> {
            {
                let mut s = self.spent.lock().unwrap();
                if *s + 0.01 > self.budget + 1e-9 {
                    return Err(Fault::Stop("used up".into()));
                }
                *s += 0.01;
            }
            self.calls.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(self.wait);
            if let Some(f) = self.fault {
                return Err(f());
            }
            Ok(Reply {
                weights: ask
                    .questions
                    .iter()
                    .map(|q| (0..q.options.len()).map(|i| i as f64 + 1.0).collect())
                    .collect(),
                tokens: 1,
            })
        }
        fn spent(&self) -> f64 {
            *self.spent.lock().unwrap()
        }
    }

    fn service(
        wait: u64,
        fault: Option<fn() -> Fault>,
        daily: f64,
        file: Option<PathBuf>,
    ) -> (Arc<Service>, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        let s = Service::new(daily, file, move |budget| {
            Arc::new(Slow {
                wait: Duration::from_millis(wait),
                fault,
                calls: c.clone(),
                spent: Mutex::new(0.0),
                budget,
            })
        });
        (s, calls)
    }

    fn opening() -> (State, Vec<Action>) {
        let s = State::new(4, 3);
        let mut legal = Vec::new();
        s.legal_into(&mut legal);
        // A few places are enough, and quick to estimate.
        legal.truncate(4);
        (s, legal)
    }

    fn until(mut f: impl FnMut() -> bool) {
        let began = Instant::now();
        while !f() {
            assert!(began.elapsed() < Duration::from_secs(5), "never came");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let f = std::env::temp_dir().join(format!("carranta-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&f);
        f
    }

    #[test]
    fn asking_never_waits_and_the_answer_is_asked_for_once() {
        let (s, calls) = service(150, None, 1.0, None);
        let mut seat = RemoteSeat::new(s, "llm-test@1", 1);
        let (state, legal) = opening();
        let began = Instant::now();
        for _ in 0..20 {
            assert!(!seat.ready_move(&state, &legal));
        }
        assert!(began.elapsed() < Duration::from_millis(100));
        until(|| seat.ready_move(&state, &legal));
        // The last option carries the most weight in this brain.
        assert_eq!(seat.choose(&state, &legal), *legal.last().unwrap());
        assert!(seat.stood_in().is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    /// Keeps the question it was asked.
    struct Keeps(Arc<Mutex<Option<Ask>>>);

    impl Brain for Keeps {
        fn answer(&self, ask: &Ask, _: u64) -> Result<Reply, Fault> {
            *self.0.lock().unwrap() = Some(ask.clone());
            Err(Fault::Miss("only looking".into()))
        }
        fn spent(&self) -> f64 {
            0.0
        }
    }

    #[test]
    fn a_setup_question_is_completed_away_from_the_table() {
        let asked = Arc::new(Mutex::new(None));
        let kept = asked.clone();
        let s = Service::new(1.0, None, move |_| Arc::new(Keeps(kept.clone())));
        let mut seat = RemoteSeat::new(s, "llm-test@1", 1).with_patience(Duration::from_secs(60));
        let (state, legal) = opening();
        until(|| seat.ready_move(&state, &legal));
        let got = asked.lock().unwrap().take().unwrap();
        let Decision::Ask(whole) = menu::decide(&veil(&state, 0), 0, &legal) else {
            panic!("four places to choose from");
        };
        assert_eq!(format!("{got:?}"), format!("{:?}", whole.ask));
        assert!(format!("{got:?}").contains("race_to_10_points"));
    }

    #[test]
    fn an_answer_to_a_position_that_has_gone_is_not_played() {
        let (s, calls) = service(30, None, 1.0, None);
        let mut seat = RemoteSeat::new(s, "llm-test@1", 1);
        let (state, legal) = opening();
        assert!(!seat.ready_move(&state, &legal));
        let mut next = state;
        next.apply(legal[0]).unwrap();
        let mut then = Vec::new();
        next.legal_into(&mut then);
        until(|| seat.ready_move(&next, &then));
        assert!(then.contains(&seat.choose(&next, &then)));
        assert!(seat.stood_in().is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_late_or_failed_answer_is_the_house_bots() {
        let (state, legal) = opening();
        let (slow, _) = service(2_000, None, 1.0, None);
        let mut seat =
            RemoteSeat::new(slow, "llm-test@1", 1).with_patience(Duration::from_millis(40));
        until(|| seat.ready_move(&state, &legal));
        assert!(legal.contains(&seat.choose(&state, &legal)));
        assert_eq!(seat.stood_in().as_deref(), Some("the house bot"));
        assert!(seat.stood_in().is_none(), "said once");

        let (broken, _) = service(0, Some(|| Fault::Miss("no".into())), 1.0, None);
        let mut seat = RemoteSeat::new(broken, "llm-test@1", 1);
        let began = Instant::now();
        until(|| seat.ready_move(&state, &legal));
        assert!(
            began.elapsed() < PATIENCE / 2,
            "a failure is not waited out"
        );
        assert_eq!(seat.stood_in().as_deref(), Some("the house bot"));
    }

    /// Always the last legal move, and yes to everything.
    struct Last;

    impl Policy for Last {
        fn choose(&mut self, state: &State, legal: &[Action]) -> Action {
            let me = state.decider() as usize;
            assert_eq!(
                *state,
                veil(state, me),
                "it is shown what the seat may know"
            );
            *legal.last().unwrap()
        }
        fn accepts(&mut self, _: &State, _: usize, _: usize) -> bool {
            true
        }
    }

    #[test]
    fn the_stand_in_it_was_given_plays_and_is_named() {
        let (mut state, _) = opening();
        // Something to hide, and a deck that is not already blank.
        state.hand[1] = [2, 0, 1, 0, 0];
        let mut legal = Vec::new();
        state.legal_into(&mut legal);
        let (broken, _) = service(0, Some(|| Fault::Miss("no".into())), 1.0, None);
        let mut seat =
            RemoteSeat::new(broken, "llm-test@1", 1).with_stand_in(Box::new(Last), "Last");
        until(|| seat.ready_move(&state, &legal));
        assert_eq!(seat.choose(&state, &legal), *legal.last().unwrap());
        assert_eq!(seat.stood_in().as_deref(), Some("Last"));
    }

    #[test]
    fn a_refusal_pauses_the_asking() {
        let (s, calls) = service(0, Some(|| Fault::Stop("bad key".into())), 1.0, None);
        let (state, legal) = opening();
        for seed in 0..5 {
            let mut seat = RemoteSeat::new(s.clone(), "llm-test@1", seed);
            until(|| seat.ready_move(&state, &legal));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_daily_limit_holds_and_survives_a_restart() {
        let file = scratch("spend");
        let ask = || Ask {
            state: serde_json::Value::Null,
            questions: Vec::new(),
        };
        let (s, calls) = service(0, None, 0.03, Some(file.clone()));
        for i in 0..6 {
            let _ = s.answer(ask(), None, i);
        }
        assert_eq!(calls.load(Ordering::SeqCst), 3);
        let (again, calls) = service(0, None, 0.03, Some(file.clone()));
        assert!(
            again.answer(ask(), None, 0).is_err(),
            "the same day, the same money"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!((again.spending().0 - 0.03).abs() < 1e-9);
        // Tomorrow is a new allowance, whatever stopped today.
        assert!(again.current(today() + 1).unwrap().spent() == 0.0);

        std::fs::write(&file, format!("{} 0.03", today() - 1)).unwrap();
        assert_eq!(recorded(&file, today(), 0.03), 0.0, "yesterday's");
        std::fs::write(&file, "scribble").unwrap();
        assert_eq!(
            recorded(&file, today(), 0.03),
            0.03,
            "unreadable is used up"
        );
        let _ = std::fs::remove_file(&file);
    }
}
