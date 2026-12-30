//! Jev, TypeSafe's decision model, over its HTTP API.
//!
//! `POST /v1/systemone` takes a state and named questions and returns a
//! probability per option. Contract: <https://docs.typesafe.ai/api>.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use carranta_core::rng::{Rng, Stream};
use serde_json::{Map, Value, json};

use crate::brain::{Ask, Brain, Fault, Reply};

pub const URL: &str = "https://api.typesafe.ai/v1/systemone";

/// A versioned id and not `jev-latest`: an alias moves under a benchmark.
pub const MODEL: &str = "jev-1.16.0";

/// Dollars per million input tokens at the standard rate. Output is free.
pub const PRICE: f64 = 0.042;

/// The service's cap on options in one question.
pub const MAX_OPTIONS: usize = 255;

/// Tokens the service adds around a request, allowed for generously when
/// reserving budget. Its own examples bill about 300 on top of the text.
const OVERHEAD_TOKENS: f64 = 1_000.0;

const TRIES: u32 = 3;

/// Unanswered calls in a row, over all games, that end the run.
const MISSES_IN_A_ROW: u32 = 20;

pub struct Jev {
    agent: ureq::Agent,
    url: String,
    key: String,
    model: String,
    /// How many differently shuffled copies of each question to ask at once.
    /// Jev leans towards the option it reads first, so one order is a biased
    /// reading; the copies share a request and their answers are averaged.
    orders: usize,
    price: f64,
    budget: f64,
    spent: Mutex<f64>,
    /// The first unrecoverable fault, repeated to every later caller.
    stopped: Mutex<Option<String>>,
    misses: AtomicU32,
}

impl Jev {
    pub fn new(url: &str, key: &str, model: &str, orders: usize, price: f64, budget: f64) -> Self {
        Jev {
            agent: ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(10)))
                .http_status_as_error(false)
                .build()
                .into(),
            url: url.to_string(),
            key: key.to_string(),
            model: model.to_string(),
            orders: orders.max(1),
            price,
            budget,
            spent: Mutex::new(0.0),
            stopped: Mutex::new(None),
            misses: AtomicU32::new(0),
        }
    }

    fn stop(&self, why: String) -> Fault {
        let mut s = self.stopped.lock().unwrap();
        Fault::Stop(s.get_or_insert(why).clone())
    }

    /// Set aside the most this body could cost, or refuse to send it.
    ///
    /// Before the call and not after, because several games are in flight and
    /// a budget checked afterwards is a budget already exceeded. A token is
    /// never shorter than a byte, so the byte count bounds the token count.
    fn reserve(&self, body: &str) -> Result<f64, Fault> {
        let most = (body.len() as f64 + OVERHEAD_TOKENS) * self.price / 1e6;
        let mut spent = self.spent.lock().unwrap();
        if *spent + most > self.budget {
            drop(spent);
            return Err(self.stop(format!("the budget of ${:.2} is used up", self.budget)));
        }
        *spent += most;
        Ok(most)
    }

    fn settle(&self, reserved: f64, actual: f64) {
        *self.spent.lock().unwrap() += actual - reserved;
    }

    fn send(&self, body: &str) -> Result<Value, Fault> {
        let mut last = String::new();
        for attempt in 0..TRIES {
            let reserved = self.reserve(body)?;
            let sent = self
                .agent
                .post(&self.url)
                .header("authorization", &format!("Bearer {}", self.key))
                .header("content-type", "application/json")
                .send(body);
            // The reservation stands on both of these paths. The request may
            // have been answered and billed with the answer lost on the way.
            let mut answer = match sent {
                Ok(a) => a,
                // Never left this machine, so it costs nothing, and the next one
                // would not leave either.
                Err(e @ (ureq::Error::Http(_) | ureq::Error::BadUri(_))) => {
                    self.settle(reserved, 0.0);
                    return Err(self.stop(format!("the request cannot be sent: {e}")));
                }
                Err(e) => return Err(Fault::Miss(format!("no answer: {e}"))),
            };
            let status = answer.status().as_u16();
            let wait = answer
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<f64>().ok());
            let text = match answer.body_mut().read_to_string() {
                Ok(t) => t,
                Err(e) => return Err(Fault::Miss(format!("answer cut off: {e}"))),
            };
            if status == 200 {
                let v: Value = serde_json::from_str(&text)
                    .map_err(|e| Fault::Miss(format!("answer is not JSON: {e}")))?;
                if let Some(t) = v["usage"]["input_tokens"].as_u64() {
                    self.settle(reserved, t as f64 * self.price / 1e6);
                }
                return Ok(v);
            }
            self.settle(reserved, 0.0);
            let brief: String = text.chars().take(300).collect();
            last = format!("status {status}: {brief}");
            match status {
                429 | 500..=599 => {
                    if attempt + 1 < TRIES {
                        let secs = wait.unwrap_or(0.5 * f64::from(1 << attempt));
                        std::thread::sleep(Duration::from_secs_f64(secs.clamp(0.0, 20.0)));
                    }
                }
                _ => return Err(self.stop(last)),
            }
        }
        Err(Fault::Miss(last))
    }
}

/// The request body, and for each copy of each question the order its options
/// were put in.
fn body(ask: &Ask, model: &str, orders: usize, salt: u64) -> (Value, Vec<Vec<Vec<usize>>>) {
    let mut rng = Rng::new(salt);
    let mut questions = Map::new();
    let mut shown = Vec::new();
    for (i, q) in ask.questions.iter().enumerate() {
        let mut copies = Vec::new();
        for c in 0..orders {
            let mut order: Vec<usize> = (0..q.options.len()).collect();
            if c % 2 == 1 {
                // Every second copy is its neighbour backwards, which cancels a
                // lean towards the front exactly where shuffling only tends to.
                order = copies.last().cloned().unwrap_or(order);
                order.reverse();
            } else {
                rng.shuffle(Stream::Board, &mut order);
            }
            let criteria: Map<String, Value> = order
                .iter()
                .enumerate()
                .map(|(at, &o)| (key(at), q.options[o].clone()))
                .collect();
            questions.insert(
                format!("q{i}_{c}"),
                json!({"type": "choice", "instructions": q.instructions, "criteria": criteria}),
            );
            copies.push(order);
        }
        shown.push(copies);
    }
    (
        json!({"model": model, "state": ask.state, "questions": questions}),
        shown,
    )
}

/// Names that sort in the order shown and say nothing about the option.
fn key(at: usize) -> String {
    format!("option_{:03}", at + 1)
}

/// What is wrong with a key, in words that do not repeat any of it.
///
/// A key copied from a page that masks it looks like a key until it is used.
pub fn key_problem(key: &str) -> Option<&'static str> {
    if key.is_empty() {
        Some("no key was given")
    } else if key.contains(['\u{2022}', '*', '\u{2026}']) || key.contains("...") {
        Some("this is the shortened key the page shows afterwards, not the whole one")
    } else if key.contains('\u{1b}') || key.chars().any(char::is_control) {
        Some("the paste brought invisible control characters along")
    } else if !key.chars().all(|c| c.is_ascii_graphic()) {
        Some("there is a space or a special character in it")
    } else {
        None
    }
}

impl Brain for Jev {
    fn answer(&self, ask: &Ask, salt: u64) -> Result<Reply, Fault> {
        let got = self.once(ask, salt);
        match &got {
            Ok(_) => self.misses.store(0, Ordering::Relaxed),
            Err(Fault::Miss(why)) => {
                // Past this it is no longer Jev playing, and a report with its
                // name on the house bot's games is worse than none.
                if self.misses.fetch_add(1, Ordering::Relaxed) + 1 >= MISSES_IN_A_ROW {
                    return Err(self.stop(format!("no usable answers any more: {why}")));
                }
            }
            Err(Fault::Stop(_)) => {}
        }
        got
    }

    fn spent(&self) -> f64 {
        *self.spent.lock().unwrap()
    }
}

impl Jev {
    fn once(&self, ask: &Ask, salt: u64) -> Result<Reply, Fault> {
        if let Some(why) = self.stopped.lock().unwrap().clone() {
            return Err(Fault::Stop(why));
        }
        if let Some(q) = ask.questions.iter().find(|q| q.options.len() > MAX_OPTIONS) {
            return Err(Fault::Miss(format!("{} has too many options", q.name)));
        }
        let (request, shown) = body(ask, &self.model, self.orders, salt);
        let v = self.send(&request.to_string())?;
        // A different model answering is a different player.
        if v["model"].as_str() != Some(&self.model) {
            return Err(self.stop(format!("asked {} and {} answered", self.model, v["model"])));
        }
        let mut weights = Vec::new();
        for (i, copies) in shown.iter().enumerate() {
            let mut sum = vec![0.0; ask.questions[i].options.len()];
            for (c, order) in copies.iter().enumerate() {
                let said = &v["answers"][format!("q{i}_{c}")]["probabilities"];
                for (at, &o) in order.iter().enumerate() {
                    let p = said[key(at)]
                        .as_f64()
                        .filter(|p| (0.0..=1.0).contains(p))
                        .ok_or_else(|| Fault::Miss("an option has no probability".into()))?;
                    sum[o] += p / copies.len() as f64;
                }
            }
            weights.push(sum);
        }
        Ok(Reply {
            weights,
            tokens: v["usage"]["input_tokens"].as_u64().unwrap_or(0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Question;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    fn ask() -> Ask {
        Ask {
            state: json!({"you": "here"}),
            questions: vec![Question {
                name: "move".into(),
                instructions: "Which?".into(),
                options: vec![json!("bad"), json!("GOOD"), json!("worse")],
            }],
        }
    }

    /// A stand-in for the service: `reply` sees each request body.
    fn serve(
        reply: impl Fn(usize, Value) -> (u16, String) + Send + 'static,
    ) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/systemone", listener.local_addr().unwrap());
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut r = BufReader::new(stream.try_clone().unwrap());
                let mut len = 0;
                let mut line = String::new();
                while r.read_line(&mut line).unwrap() > 0 && line.trim() != "" {
                    let low = line.to_lowercase();
                    if let Some(n) = low.strip_prefix("content-length:") {
                        len = n.trim().parse().unwrap();
                    }
                    line.clear();
                }
                let mut buf = vec![0; len];
                r.read_exact(&mut buf).unwrap();
                let n = seen.fetch_add(1, Ordering::SeqCst);
                let (status, text) = reply(n, serde_json::from_slice(&buf).unwrap());
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\nretry-after: 0\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{text}",
                    text.len()
                );
            }
        });
        (url, calls)
    }

    /// Puts all its weight on the option described as GOOD, plus a lean
    /// towards whichever is first.
    fn good(request: &Value, model: &str) -> String {
        let mut answers = Map::new();
        for (name, q) in request["questions"].as_object().unwrap() {
            let c = q["criteria"].as_object().unwrap();
            let p: Map<String, Value> = c
                .iter()
                .enumerate()
                .map(|(i, (k, v))| {
                    let lean = if i == 0 { 0.4 } else { 0.0 };
                    let liked = if v == "GOOD" { 0.6 } else { 0.0 };
                    (k.clone(), json!(lean + liked))
                })
                .collect();
            answers.insert(name.clone(), json!({"type": "choice", "probabilities": p}));
        }
        json!({"model": model, "answers": answers, "usage": {"input_tokens": 500}}).to_string()
    }

    #[test]
    fn weights_come_back_to_the_option_they_belong_to() {
        let (url, _) = serve(|_, r| (200, good(&r, MODEL)));
        let jev = Jev::new(&url, "k", MODEL, 2, PRICE, 1.0);
        for salt in 0..10 {
            let w = &jev.answer(&ask(), salt).unwrap().weights[0];
            assert!(w[1] >= 0.6, "{w:?}");
            assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-9);
            // First in one copy is last in the other, so no option can have
            // been first in both and collected the whole lean.
            assert!(w[0] <= 0.2 + 1e-9 && w[2] <= 0.2 + 1e-9, "{w:?}");
        }
        assert!((jev.spent() - 10.0 * 500.0 * PRICE / 1e6).abs() < 1e-12);
    }

    #[test]
    fn an_overload_is_retried_and_a_bad_key_is_not() {
        let (url, calls) = serve(|n, r| match n {
            0 => (529, "busy".into()),
            _ => (200, good(&r, MODEL)),
        });
        assert!(
            Jev::new(&url, "k", MODEL, 1, PRICE, 1.0)
                .answer(&ask(), 1)
                .is_ok()
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        let (url, calls) = serve(|_, _| (401, "no".into()));
        let jev = Jev::new(&url, "k", MODEL, 1, PRICE, 1.0);
        assert!(matches!(jev.answer(&ask(), 1), Err(Fault::Stop(_))));
        assert!(matches!(jev.answer(&ask(), 2), Err(Fault::Stop(_))));
        assert_eq!(calls.load(Ordering::SeqCst), 1, "a dead key is asked once");
        assert_eq!(jev.spent(), 0.0);
    }

    #[test]
    fn the_budget_stops_the_call_that_would_pass_it() {
        let (url, calls) = serve(|_, r| (200, good(&r, MODEL)));
        // Room for the reservation of one call and not of a second.
        let jev = Jev::new(&url, "k", MODEL, 1, 1_000.0, 1.6);
        assert!(jev.answer(&ask(), 1).is_ok());
        assert!(matches!(jev.answer(&ask(), 2), Err(Fault::Stop(_))));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(jev.spent() <= 1.6);
    }

    #[test]
    fn a_key_that_cannot_be_sent_stops_the_run_and_costs_nothing() {
        let (url, calls) = serve(|_, r| (200, good(&r, MODEL)));
        let jev = Jev::new(&url, "k\u{1b}[200~", MODEL, 1, PRICE, 1.0);
        assert!(matches!(jev.answer(&ask(), 1), Err(Fault::Stop(_))));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(jev.spent(), 0.0);
        assert!(key_problem("ts-abc_123").is_none());
        for bad in [
            "",
            "ts-\u{2022}\u{2022}",
            "ts-\u{1b}[200~",
            "ts abc",
            "ts...",
        ] {
            let said = key_problem(bad).unwrap();
            assert!(bad.is_empty() || !said.contains(bad), "never repeat a key");
        }
    }

    #[test]
    fn a_service_that_never_answers_stops_the_run() {
        let (url, _) = serve(|_, _| (200, "{}{".into()));
        let jev = Jev::new(&url, "k", MODEL, 1, PRICE, 1.0);
        for _ in 1..MISSES_IN_A_ROW {
            assert!(matches!(jev.answer(&ask(), 1), Err(Fault::Miss(_))));
        }
        assert!(matches!(jev.answer(&ask(), 1), Err(Fault::Stop(_))));
    }

    #[test]
    fn a_whole_board_is_played_over_the_wire() {
        use crate::arena::{Entrant, Market, Plan, Player, report, run};
        let bytes = Arc::new(AtomicUsize::new(0));
        let largest = Arc::new(AtomicUsize::new(0));
        let (b, l) = (bytes.clone(), largest.clone());
        let (url, calls) = serve(move |_, r| {
            let n = r.to_string().len();
            b.fetch_add(n, Ordering::SeqCst);
            l.fetch_max(n, Ordering::SeqCst);
            (200, good(&r, MODEL))
        });
        let house = Entrant {
            player: Player::House,
            veiled: false,
        };
        let plan = Plan {
            entrant: Entrant {
                player: Player::Model(Arc::new(Jev::new(&url, "k", MODEL, 2, PRICE, 1.0))),
                veiled: false,
            },
            field: house,
            market: Market::Trained,
            seed: 3,
            boards: 1,
            threads: 4,
            transcript: None,
        };
        let played = run(&plan, |_| {});
        assert_eq!(played.stopped, None);
        let r = report(&played.games).unwrap();
        assert_eq!(r.calls.missed, 0, "{:?}", r.calls.last_miss);
        let n = calls.load(Ordering::SeqCst);
        assert_eq!(n, r.calls.answered as usize);
        // What a run costs, for anybody who asks with --nocapture.
        println!(
            "{} calls a game, {} bytes each, {} at most",
            n / r.games,
            bytes.load(Ordering::SeqCst) / n,
            largest.load(Ordering::SeqCst)
        );
        // The service refuses a request of more than 64k tokens, and a token is
        // rarely shorter than two bytes.
        assert!(largest.load(Ordering::SeqCst) < 128_000);
    }

    #[test]
    fn nonsense_and_another_model_are_not_answers() {
        let (url, _) = serve(|_, _| {
            let v = json!({"model": MODEL, "answers": {}, "usage": {"input_tokens": 5}});
            (200, v.to_string())
        });
        let jev = Jev::new(&url, "k", MODEL, 1, PRICE, 1.0);
        assert!(matches!(jev.answer(&ask(), 1), Err(Fault::Miss(_))));

        let (url, _) = serve(|_, r| (200, good(&r, "jev-9")));
        let jev = Jev::new(&url, "k", MODEL, 1, PRICE, 1.0);
        assert!(matches!(jev.answer(&ask(), 1), Err(Fault::Stop(_))));
    }
}
