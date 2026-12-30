//! The offline arena: one player alone against three others, off the server.
//!
//! ```text
//! carranta-arena --player jev --against house --boards 5 --budget 1
//! carranta-arena --player bots/trained-1798.net --against house --boards 200
//! carranta-arena --player jev --show
//! ```
//!
//! `--show` prints what a model would be sent and sends nothing.

use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use carranta_bot::net::Net;
use carranta_bot::{Heuristic, Policy, settle_market};
use carranta_llm::arena::{self, Entrant, Market, Plan, Player, Trading};
use carranta_llm::brain::{Ask, Brain, Fault, Question};
use carranta_llm::jev::{self, Jev};
use carranta_llm::menu::{self, Decision, PROMPT_VERSION};
use carranta_llm::veil::veil;
use serde_json::json;

const USAGE: &str = "\
carranta-arena --player WHO --against WHO [options]

  WHO is `jev`, `house`, or a champion file such as bots/trained-1798.net.
  Only --player may be jev. It needs TYPESAFE_API_KEY and costs money.

  --boards N         boards, each played from all four chairs (default 5)
  --budget DOLLARS   hard limit on spending for this run (default 1.00)
  --seed N           first board (default 90210, as in `versus`)
  --threads N        games at once (default 4 for jev, else every core)
  --market KIND      `trained` (default) or `live`, the server's setting
  --veil-player      hide the other hands from a bot, as they are from a model
  --veil-against     the same for its opponents
  --model ID         pinned model (default jev-1.16.0)
  --price DOLLARS    per million input tokens (default 0.042)
  --orders N         shuffled copies of each question to average (default 2)
  --out DIR          where to write games.csv and transcript.jsonl
  --show             print sample requests, send nothing
  --check            ask jev one tiny question, to try the key";

fn die(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(2);
}

fn main() {
    let (mut player, mut against) = (String::new(), "house".to_string());
    let (mut boards, mut budget, mut seed) = (5usize, 1.0f64, 90_210u64);
    let mut threads = None;
    let mut market = Market::Trained;
    let (mut veil_player, mut veil_against) = (false, false);
    let (mut show, mut check) = (false, false);
    let mut model = jev::MODEL.to_string();
    let (mut price, mut orders) = (jev::PRICE, 2usize);
    let mut out: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .unwrap_or_else(|| die(&format!("{flag} needs a value\n\n{USAGE}")))
        };
        // A mistyped number must not quietly become the default on a run that
        // spends money.
        fn number<T: std::str::FromStr>(flag: &str, v: String) -> T {
            v.parse()
                .unwrap_or_else(|_| die(&format!("{flag}: `{v}` is not a number")))
        }
        match flag.as_str() {
            "--player" => player = value(),
            "--against" => against = value(),
            "--boards" => boards = number(&flag, value()),
            "--budget" => budget = number(&flag, value()),
            "--seed" => seed = number(&flag, value()),
            "--threads" => threads = Some(number(&flag, value())),
            "--price" => price = number(&flag, value()),
            "--orders" => orders = number(&flag, value()),
            "--model" => model = value(),
            "--market" => {
                market = match value().as_str() {
                    "trained" => Market::Trained,
                    "live" => Market::Live,
                    m => die(&format!("no market called `{m}`")),
                }
            }
            "--veil-player" => veil_player = true,
            "--veil-against" => veil_against = true,
            "--out" => out = Some(value().into()),
            "--show" => show = true,
            "--check" => check = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                return;
            }
            other => die(&format!("unknown option `{other}`\n\n{USAGE}")),
        }
    }
    if check {
        player = "jev".into();
    }
    if show {
        return samples(seed, market);
    }
    if player.is_empty() || boards == 0 {
        die(USAGE);
    }
    if !(budget.is_finite() && budget > 0.0 && price.is_finite() && price > 0.0) {
        die("--budget and --price must be above zero");
    }

    let mut brain: Option<Arc<Jev>> = None;
    let entrant = if player == "jev" {
        let key = std::env::var("TYPESAFE_API_KEY").unwrap_or_default();
        if let Some(why) = jev::key_problem(key.trim()) {
            die(&format!("TYPESAFE_API_KEY cannot be used: {why}"));
        }
        let j = Arc::new(Jev::new(
            jev::URL,
            key.trim(),
            &model,
            orders,
            price,
            budget,
        ));
        if check {
            return ping(&j);
        }
        brain = Some(j.clone());
        Player::Model(j)
    } else {
        bot(&player)
    };
    if against == "jev" {
        die("only --player may be jev");
    }
    let threads = threads.unwrap_or_else(|| match brain {
        Some(_) => 4,
        None => std::thread::available_parallelism().map_or(4, |n| n.get()),
    });

    let files = out.map(|dir| {
        fs::create_dir_all(&dir).unwrap_or_else(|e| die(&format!("{}: {e}", dir.display())));
        // Never over an earlier run: those games were paid for.
        let open = |name: &str| {
            let path = dir.join(name);
            File::create_new(&path).unwrap_or_else(|e| die(&format!("{}: {e}", path.display())))
        };
        let mut csv = open("games.csv");
        let _ = writeln!(
            csv,
            "seed,chair,winner,position,points,offers_made,offers_taken,asked,accepted,\
             supply_trades,answered,missed,tokens"
        );
        (
            Mutex::new(csv),
            Arc::new(Mutex::new(open("transcript.jsonl"))),
        )
    });

    let who = |name: &str, veiled: bool| match (name, veiled) {
        ("jev", _) => format!("llm-{model}@{PROMPT_VERSION}"),
        (n, true) => format!("{n} (hands hidden)"),
        (n, false) => n.to_string(),
    };
    println!(
        "{} alone against three of {}",
        who(&player, veil_player),
        who(&against, veil_against)
    );
    println!("  {boards} boards x 4 chairs, {market:?} market, {threads} at once");

    let plan = Plan {
        entrant: Entrant {
            player: entrant,
            veiled: veil_player,
        },
        field: Entrant {
            player: bot(&against),
            veiled: veil_against,
        },
        market,
        seed,
        boards,
        threads,
        transcript: files
            .as_ref()
            .filter(|_| brain.is_some())
            .map(|(_, t)| t.clone()),
    };
    let began = std::time::Instant::now();
    let done = std::sync::atomic::AtomicUsize::new(0);
    let played = arena::run(&plan, |g| {
        let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if let Some((csv, _)) = &files {
            let t = &g.trading;
            let _ = writeln!(
                csv.lock().unwrap(),
                "{},{},{},{},{},{},{},{},{},{},{},{},{}",
                g.seed,
                g.chair,
                g.winner.map_or(String::new(), |w| w.to_string()),
                g.position,
                g.points[g.chair],
                t.offers_made,
                t.offers_taken,
                t.asked,
                t.accepted,
                t.supply,
                g.calls.answered,
                g.calls.missed,
                g.calls.tokens
            );
        }
        if let Some(b) = &brain {
            println!(
                "  game {n} of {}: {} with {} points, {} calls, ${:.4} so far",
                boards * 4,
                if g.winner == Some(g.chair as u8) {
                    "won"
                } else {
                    "lost"
                },
                g.points[g.chair],
                g.calls.answered + g.calls.missed,
                b.spent()
            );
        }
    });
    if let Some(why) = &played.stopped {
        println!("\n  STOPPED EARLY: {why}");
    }
    let Some(r) = arena::report(&played.games) else {
        println!("\n  no board was finished from all four chairs, so there is nothing to report");
        std::process::exit(1);
    };

    println!(
        "\n  {} games on {} whole boards in {:.0}s{}",
        r.games,
        r.boards,
        began.elapsed().as_secs_f64(),
        match r.undecided {
            0 => String::new(),
            n => format!(", {n} never finished"),
        }
    );
    println!(
        "  wins      {:.1}%  95% CI [{:.1}%, {:.1}%]   (25% = even)",
        100.0 * r.wins.mean,
        100.0 * (r.wins.mean - r.wins.half).max(0.0),
        100.0 * (r.wins.mean + r.wins.half).min(1.0)
    );
    println!(
        "  position  {:.2}  95% CI [{:.2}, {:.2}]   (1 = won, lower is better)",
        r.position.mean,
        (r.position.mean - r.position.half).max(1.0),
        (r.position.mean + r.position.half).min(4.0)
    );
    if r.boards < 20 {
        println!("  few boards: read this as whether it works, not how strong it is");
    }

    let games = r.games as f64;
    println!("\n  trading, per game          player   one opponent");
    let row = |what: &str, f: &dyn Fn(&Trading) -> f64| {
        println!(
            "  {what:<24} {:>8.1} {:>14.1}",
            f(&r.trading) / games,
            f(&r.field) / games / 3.0
        );
    };
    row("offers made", &|t| f64::from(t.offers_made));
    row("  taken by somebody", &|t| f64::from(t.offers_taken));
    row("offers answered", &|t| f64::from(t.asked));
    row("  accepted", &|t| f64::from(t.accepted));
    row("supply and port trades", &|t| f64::from(t.supply));
    let share = |a: u32, b: u32| 100.0 * f64::from(a) / f64::from(b.max(1));
    println!(
        "  {:<24} {:>7.0}% {:>13.0}%",
        "own offers taken",
        share(r.trading.offers_taken, r.trading.offers_made),
        share(r.field.offers_taken, r.field.offers_made)
    );
    println!(
        "  {:<24} {:>7.0}% {:>13.0}%",
        "others' offers accepted",
        share(r.trading.accepted, r.trading.asked),
        share(r.field.accepted, r.field.asked)
    );

    if let Some(b) = &brain {
        let c = &r.calls;
        let calls = c.answered + c.missed;
        println!(
            "\n  calls {:.0} a game, {:.0} ms and {:.0} tokens each; {} more a game were forced",
            f64::from(calls) / games,
            1_000.0 * c.seconds / f64::from(calls.max(1)),
            c.tokens as f64 / f64::from(c.answered.max(1)),
            (f64::from(c.forced) / games).round()
        );
        println!("  spent ${:.4} of ${budget:.2}", b.spent());
        if c.missed > 0 {
            println!(
                "  {} decisions ({:.1}%) were made by the house bot instead; last reason: {}",
                c.missed,
                100.0 * f64::from(c.missed) / f64::from(calls),
                c.last_miss.as_deref().unwrap_or("no option had any weight")
            );
        }
    }
}

/// One real question, so that a bad key is found out before a run and not by it.
fn ping(jev: &Jev) {
    let ask = Ask {
        state: json!({"hand": "1 brick, 1 wood"}),
        questions: vec![Question {
            name: "check".into(),
            instructions: "A road costs 1 brick and 1 wood. What can this hand build?".into(),
            options: vec![json!("a road"), json!("nothing")],
        }],
    };
    match jev.answer(&ask, 1) {
        Ok(r) => println!(
            "Jev answered: {:.0}% `a road`, {} tokens",
            100.0 * r.weights[0][0],
            r.tokens
        ),
        Err(Fault::Miss(why) | Fault::Stop(why)) => die(&format!("Jev did not answer: {why}")),
    }
}

fn bot(name: &str) -> Player {
    if name == "house" {
        return Player::House;
    }
    let text = fs::read_to_string(name).unwrap_or_else(|e| die(&format!("{name}: {e}")));
    match Net::parse(&text) {
        Some((net, _)) => Player::Trained(Box::new(net)),
        None => die(&format!("{name} is not a champion file")),
    }
}

/// Walk one house-bot game and print the first request of each shape.
fn samples(seed: u64, market: Market) {
    let mut state = market.open(seed);
    let mut bots: Vec<Heuristic> = (0..4).map(|i| Heuristic::new(seed + i)).collect();
    let mut legal = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut show = |shape: String, ask: &Ask| {
        if seen.contains(&shape) {
            return;
        }
        let questions: Vec<_> = ask
            .questions
            .iter()
            .map(|q| json!({"name": q.name, "instructions": q.instructions, "options": q.options}))
            .collect();
        let whole = json!({"state": ask.state, "questions": questions});
        println!(
            "==== {shape}, {} characters\n{}\n",
            whole.to_string().len(),
            serde_json::to_string_pretty(&whole).expect("a value always prints")
        );
        seen.push(shape);
    };
    loop {
        state.legal_into(&mut legal);
        if legal.is_empty() {
            break;
        }
        let me = state.decider() as usize;
        if let Decision::Ask(m) = menu::decide(&veil(&state, me), me, &legal) {
            let names: Vec<&str> = m.ask.questions.iter().map(|q| q.name.as_str()).collect();
            // A turn has as many shapes as there are things to afford; one with
            // the market in it shows the most.
            let turn = names.first() == Some(&"kind");
            if !turn || names.contains(&"offer") {
                let shape = if turn { "turn" } else { names[0] };
                show(shape.to_string(), &m.ask);
            }
        }
        let action = bots[me].choose(&state, &legal);
        if state.apply(action).is_err() {
            break;
        }
        for (i, o) in state.live_offers().iter().enumerate() {
            if let Some(q) = (0..4).find(|&q| state.may_accept(q, o) && state.holds(q, &o.want)) {
                let ask = menu::answer_offer(&veil(&state, q), q, i);
                show("answering an offer".into(), &ask);
            }
        }
        let mut all: Vec<&mut dyn Policy> = bots.iter_mut().map(|b| b as &mut dyn Policy).collect();
        settle_market(&mut state, &mut all);
    }
}
