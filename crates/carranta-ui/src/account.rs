//! Your account: the page behind your own name.
//!
//! Reached by clicking the name in the header, which is the one place on
//! every page that is already about you. What you have played comes first,
//! in the tabs a guest finds behind History, and then what you are called,
//! how you are signed in and the settings you deal by. The record is the corpus's own arithmetic filtered to one person, computed by
//! the same code that computes it for everybody, so this page can never
//! disagree with the across-games one.
//!
//! This page carries one small script and nothing more: the settings save
//! themselves when changed and the name saves itself when typed, because a
//! console that needs a save button pressed is a console that loses whatever
//! was set before somebody remembered to press it. The forms are still forms
//! and the server still answers posts, so the page degrades to Enter-to-save
//! without the script rather than to nothing.

use std::fmt::Write as _;

/// The table settings a person deals by, in lobby vocabulary.
///
/// Stored as the query string [`deal`] parses and carried here as fields so
/// the form can be prefilled and the stored line can be rebuilt from a posted
/// form, sanitised: whatever arrives, what is written is one of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Defaults {
    pub seats: u8,
    /// `turn`, `chess` or `off`.
    pub clock: String,
    pub clock_secs: u64,
    pub clock_inc: u64,
    pub discard_secs: u64,
    /// `slow`, `fast` or `instant`.
    pub pace: String,
    pub bank_exact: bool,
    pub log: bool,
    pub public: bool,
    pub chat: bool,
    /// Who plays the second, third and fourth chair when nobody takes it, as
    /// `trained@12`, or empty for whichever bot this server leads with.
    pub bots: [String; 3],
}

impl Default for Defaults {
    fn default() -> Self {
        Defaults {
            seats: 4,
            clock: "turn".to_string(),
            clock_secs: 60,
            clock_inc: 0,
            discard_secs: crate::game::DEFAULT_DISCARD_SECS,
            pace: "fast".to_string(),
            bank_exact: true,
            log: true,
            public: false,
            chat: false,
            bots: Default::default(),
        }
    }
}

impl Defaults {
    /// Read from a stored query string or a posted form, which are the same
    /// format. Anything absent or unparseable takes the server's default, and
    /// anything out of range is pulled back in, so a stored line is always one
    /// this build would have written.
    pub fn from_query(q: &str) -> Self {
        let get = |key: &str| -> Option<String> {
            q.split('&').find_map(|pair| {
                let (k, v) = pair.split_once('=')?;
                (k == key).then(|| v.to_string())
            })
        };
        let base = Defaults::default();
        let word = |key: &str, allowed: &[&str], or: String| -> String {
            match get(key) {
                Some(v) if allowed.contains(&v.as_str()) => v,
                _ => or,
            }
        };
        Defaults {
            seats: match get("seats").and_then(|v| v.parse().ok()) {
                Some(3) => 3,
                _ => 4,
            },
            clock: word("clock", &["turn", "chess", "off"], base.clock),
            clock_secs: get("clockSecs")
                .and_then(|v| v.parse().ok())
                .unwrap_or(base.clock_secs)
                .min(6000),
            clock_inc: get("clockInc")
                .and_then(|v| v.parse().ok())
                .unwrap_or(base.clock_inc)
                .min(600),
            discard_secs: get("discardSecs")
                .and_then(|v| v.parse().ok())
                .unwrap_or(base.discard_secs)
                .min(600),
            pace: word("pace", &["slow", "fast", "instant"], base.pace),
            bank_exact: get("bank").as_deref() != Some("rough"),
            log: get("log").as_deref() != Some("off"),
            public: get("visibility").as_deref() == Some("public"),
            chat: get("chat").as_deref() == Some("text"),
            bots: core::array::from_fn(|i| {
                let agent = get(&format!("bot{}", i + 1)).unwrap_or_default();
                let agent = crate::server::decode(&agent);
                // It goes back out into a query, so only what a name is made of.
                let plain = |c: char| c.is_ascii_alphanumeric() || "@.-_".contains(c);
                if agent.len() <= 64 && agent.chars().all(plain) {
                    agent
                } else {
                    String::new()
                }
            }),
        }
    }

    /// The query string [`deal`] parses, in the vocabulary the lobby posts.
    pub fn to_query(&self) -> String {
        let mut q = format!(
            "seats={}&clock={}&clockSecs={}&clockInc={}&discardSecs={}&pace={}&bank={}&log={}&visibility={}&chat={}",
            self.seats,
            self.clock,
            self.clock_secs,
            self.clock_inc,
            self.discard_secs,
            self.pace,
            if self.bank_exact { "exact" } else { "rough" },
            if self.log { "on" } else { "off" },
            if self.public { "public" } else { "private" },
            if self.chat { "text" } else { "off" },
        );
        for (i, agent) in self.bots.iter().enumerate() {
            if !agent.is_empty() {
                let _ = write!(q, "&bot{}={agent}", i + 1);
            }
        }
        q
    }

    /// The same, with any bot this server no longer has, or this person may
    /// not pick, back to the default rather than to the house bot.
    pub fn with_bots_from(mut self, roster: &[(String, String)]) -> Self {
        for agent in &mut self.bots {
            if !roster.iter().any(|(a, _)| a == agent) {
                agent.clear();
            }
        }
        self
    }
}

use crate::analysis::player_number;
use crate::home::Who;
use crate::people::Aliases;
use crate::report::{CSS, ICON};
use crate::store::Saved;

/// The page, for the signed-in person `principal`.
///
/// `history` is every saved game; the record keeps only the ones this person
/// sat in, resolved through the claims, so games played as a guest before the
/// account existed count exactly the way the rating already counts them.
///
/// `mine` and `lines` are what [`crate::history`] draws its two tabs from.
/// `roster` is who this person may seat, the default first.
/// `settings` opens the page on the account itself rather than on the games,
/// for a form that has just come back from being saved.
#[allow(clippy::too_many_arguments)]
pub fn page(
    history: &[Saved],
    mine: &[Saved],
    lines: &[crate::analysis::MineLine],
    settings: bool,
    aliases: &dyn Aliases,
    principal: &str,
    who: &Who,
    defaults: &Defaults,
    roster: &[(String, String)],
    public: bool,
    jev: Option<(f64, f64)>,
) -> String {
    let called = who.name.trim();

    let mut b = String::new();
    let _ = write!(
        b,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>Your account · Carranta</title>{ICON}\
         <style>{CSS}{games}{EXTRA}</style></head><body>\
         {head}<main>",
        games = crate::history::EXTRA,
        head = crate::report::masthead_as("your account", &[], "account", who),
    );

    // The deck: one card the width of the window, the lobby's own shape, with
    // the tabs riding a radio the way the front page's deals do, because
    // this page keeps the no-script rule and needs nothing more. The card
    // holds to the window's height and the panes scroll inside it, so the
    // frame never leaves the screen however long a record grows.
    let (games, account) = if settings {
        ("", " checked")
    } else {
        (" checked", "")
    };
    let _ = write!(
        b,
        "<div class=\"deck\">\
         <input class=\"tabPick\" type=\"radio\" name=\"tab\" id=\"tabOverview\" \
         tabindex=\"-1\">\
         <input class=\"tabPick\" type=\"radio\" name=\"tab\" id=\"tabGames\" \
         tabindex=\"-1\"{games}>\
         <input class=\"tabPick\" type=\"radio\" name=\"tab\" id=\"tabAccount\" \
         tabindex=\"-1\"{account}>\
         <input class=\"tabPick\" type=\"radio\" name=\"tab\" id=\"tabDealing\" \
         tabindex=\"-1\">\
         <nav class=\"tabs\">\
         <label for=\"tabOverview\">Overview</label>\
         <label for=\"tabGames\">Games</label>\
         <label for=\"tabAccount\">Account</label>\
         <label for=\"tabDealing\">Defaults</label>\
         </nav>",
    );

    b.push_str(&crate::history::panes(
        history, mine, lines, aliases, principal,
    ));

    // ---- the Account pane ---------------------------------------------------
    b.push_str("<div class=\"pane paneAccount\">");
    b.push_str(&row(
        "Name",
        "What new tables call you. Finished games keep the name you had then.",
        &format!(
            "<form class=\"rename\" method=\"post\" action=\"/account/name\">\
             <input name=\"name\" value=\"{}\" maxlength=\"40\" aria-label=\"Name\" \
             placeholder=\"what the table should call you\"></form>",
            esc(called),
        ),
    ));
    let on = |yes: bool| if yes { " checked" } else { "" };
    let mut profile = format!(
        "<form class=\"privacy autosave\" method=\"post\" action=\"/account/privacy\">\
         <div class=\"pills\">\
         <input type=\"radio\" name=\"profile\" value=\"private\" \
         id=\"profile-private\"{}>\
         <label class=\"pill\" for=\"profile-private\">private</label>\
         <input type=\"radio\" name=\"profile\" value=\"public\" \
         id=\"profile-public\"{}>\
         <label class=\"pill\" for=\"profile-public\">public</label>\
         </div></form>",
        on(!public),
        on(public),
    );
    if public && !called.is_empty() {
        let _ = write!(
            profile,
            "<a class=\"aside\" href=\"/player/{}\">See your public page</a>",
            esc(called),
        );
    }
    b.push_str(&row(
        "Profile",
        "A public profile lets anybody see your games and results. It never \
         shows your email address or anything from Google.",
        &profile,
    ));
    if let Some((spent, daily)) = jev {
        b.push_str(&row(
            "Jev",
            "You can give Jev a chair at your tables. Past the daily limit, our \
             strongest bot plays its moves until midnight UTC.",
            &format!("<span class=\"figure\">${spent:.2} of ${daily:.2} used today</span>"),
        ));
    }
    // An id and not a secret: it is what the game files already record, and
    // whoever runs this server needs it to say which account may do what.
    b.push_str(&row(
        "Account id",
        "For when somebody running this site needs to know which account is yours.",
        &format!(
            "<code class=\"figure\">{}</code>",
            esc(&aliases.resolve(principal))
        ),
    ));
    b.push_str(&row(
        "Signed in with Google",
        "We keep an id from Google, and not your email address, name or \
         picture. Signing out keeps your account and its games.",
        "<form class=\"headOut\" method=\"post\" action=\"/signout\">\
         <button class=\"go small quiet\" type=\"submit\">Sign out</button></form>",
    ));
    b.push_str("</div>");

    // ---- the Defaults pane -------------------------------------
    b.push_str("<div class=\"pane paneDealing\">");
    b.push_str(&dealing(defaults, roster));
    b.push_str("</div>");

    b.push_str("</div></main>");
    b.push_str(SAVES_ITSELF);
    b.push_str("</body></html>");
    b
}

/// Whether this person sat in this game.
pub(crate) fn sat(saved: &Saved, aliases: &dyn Aliases, me: u64) -> bool {
    saved
        .setup
        .chairs
        .iter()
        .any(|c| c.is_person() && player_number(&aliases.resolve(&c.who)) == me)
}

/// The last half year of play, one cell a day, the way a contribution graph
/// draws it: weeks as columns, Monday at the top, today in the last column.
///
/// Drawn from the games' own dealt stamps, which is the one clock the store
/// already keeps. Server time, since the page has no script to ask a browser
/// what day it thinks it is; a game dealt near midnight may land a cell off
/// from the player's own calendar, which is what every such graph accepts.
pub(crate) fn activity(history: &[Saved], aliases: &dyn Aliases, me: u64) -> String {
    const WEEKS: usize = 26;
    let today = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
        / 86_400_000) as i64;
    // Day zero of the epoch was a Thursday; Monday-first columns.
    let weekday = |day: i64| (((day + 3) % 7) + 7) % 7;
    let last_monday = today - weekday(today);
    let first = last_monday - (WEEKS as i64 - 1) * 7;

    let mut counts = std::collections::HashMap::new();
    for saved in history {
        if !sat(saved, aliases, me) {
            continue;
        }
        let day = (saved.dealt / 86_400_000) as i64;
        if day >= first {
            *counts.entry(day).or_insert(0u32) += 1;
        }
    }
    let played: u32 = counts.values().sum();

    let mut b = String::from("<section><h2>Activity</h2>");
    let _ = write!(
        b,
        "<p class=\"blurb\">{played} {} in the last half year.</p>",
        if played == 1 { "game" } else { "games" },
    );
    b.push_str("<div class=\"weeks\">");
    for w in 0..WEEKS as i64 {
        b.push_str("<div class=\"week\">");
        for d in 0..7 {
            let day = first + w * 7 + d;
            if day > today {
                b.push_str("<span class=\"day off\"></span>");
                continue;
            }
            let n = counts.get(&day).copied().unwrap_or(0);
            let level = match n {
                0 => 0,
                1 => 1,
                2..=3 => 2,
                4..=6 => 3,
                _ => 4,
            };
            let (y, m, dd) = ymd(day);
            let _ = write!(
                b,
                "<span class=\"day l{level}\" title=\"{n} {} on {y:04}-{m:02}-{dd:02}\"></span>",
                if n == 1 { "game" } else { "games" },
            );
        }
        b.push_str("</div>");
    }
    b.push_str("</div>");
    b.push_str(
        "<p class=\"scale\">none<span class=\"day l1\"></span>\
         <span class=\"day l2\"></span><span class=\"day l3\"></span>\
         <span class=\"day l4\"></span>plenty</p>",
    );
    b.push_str("</section>");
    b
}

/// Days since the epoch to a calendar date, the civil-from-days arithmetic,
/// here so a tooltip can name a day without the workspace growing a calendar
/// dependency for one line of text.
pub(crate) fn ymd(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// One setting: what it is and what it does on the left, its control on the
/// right, and a hairline before the next.
fn row(title: &str, about: &str, control: &str) -> String {
    format!(
        "<div class=\"row\"><div class=\"what\"><h3>{title}</h3><p>{about}</p></div>\
         <div class=\"how\">{control}</div></div>"
    )
}

/// The standard values a new table of yours starts from, with the lobby's own
/// controls, so the person who set a table up an hour ago recognises them.
///
/// The pills are radios wearing labels, the trick the tabs already use. The
/// form saves itself when anything changes; there is no button to forget. The
/// clock's numbers show only for the clock that uses them, and are posted
/// either way, so changing the clock and back loses nothing.
fn dealing(d: &Defaults, roster: &[(String, String)]) -> String {
    let pills = |name: &str, options: &[(&str, &str, bool)]| {
        let mut b = String::from("<div class=\"pills\">");
        for (value, label, checked) in options {
            let _ = write!(
                b,
                "<input type=\"radio\" name=\"{name}\" value=\"{value}\" \
                 id=\"{name}-{value}\"{}><label class=\"pill\" \
                 for=\"{name}-{value}\">{label}</label>",
                if *checked { " checked" } else { "" },
            );
        }
        b.push_str("</div>");
        b
    };
    let amount = |class: &str, name: &str, value: u64, max: u32, unit: &str| {
        format!(
            "<label class=\"amount {class}\"><input type=\"number\" name=\"{name}\" \
             value=\"{value}\" min=\"0\" max=\"{max}\"><span class=\"unit\">{unit}</span></label>"
        )
    };
    let mut b = String::from(
        "<p class=\"lead\">New tables start with these settings. You can still \
         change them for each table before the game starts.</p>\
         <form class=\"dealing autosave\" method=\"post\" action=\"/account/table\">",
    );
    b.push_str(&row(
        "Players",
        "How many play, people and bots together.",
        &pills(
            "seats",
            &[
                ("4", "4 players", d.seats == 4),
                ("3", "3 players", d.seats == 3),
            ],
        ),
    ));
    // The default is the first of the roster, and chosen by choosing nothing,
    // so it goes on being the strongest when a stronger one arrives.
    let first = roster.first().map_or("House bot", |(_, label)| label);
    let mut chairs = String::from("<div class=\"chairs\">");
    for (i, chosen) in d.bots.iter().enumerate() {
        let n = i + 1;
        let _ = write!(
            chairs,
            "<label class=\"chair{n}\"><span class=\"unit\">Player {}</span>\
             <select name=\"bot{n}\"><option value=\"\">Our best: {}</option>",
            n + 1,
            esc(first),
        );
        for (agent, label) in roster.iter().skip(1) {
            let _ = write!(
                chairs,
                "<option value=\"{}\"{}>{}</option>",
                esc(agent),
                if agent == chosen { " selected" } else { "" },
                esc(label),
            );
        }
        chairs.push_str("</select></label>");
    }
    chairs.push_str("</div>");
    b.push_str(&row(
        "Bots",
        "Who plays each chair nobody takes. “Our best” changes when we add a \
         stronger bot.",
        &chairs,
    ));
    b.push_str(&row(
        "Visibility",
        "Public tables are listed for anybody to join. Private ones need your link.",
        &pills(
            "visibility",
            &[
                ("private", "private", !d.public),
                ("public", "public", d.public),
            ],
        ),
    ));
    b.push_str(&row(
        "Bot speed",
        "How long bots take over their moves.",
        &pills(
            "pace",
            &[
                ("slow", "slow", d.pace == "slow"),
                ("fast", "fast", d.pace == "fast"),
                ("instant", "instant", d.pace == "instant"),
            ],
        ),
    ));
    b.push_str(&row(
        "Chat",
        "Whether players can write to each other.",
        &pills(
            "chat",
            &[("off", "no chat", !d.chat), ("text", "text", d.chat)],
        ),
    ));
    b.push_str(&row(
        "Turn clock",
        "A limit for each turn, or a chess clock for the whole game that gains \
         a little time after every turn.",
        &format!(
            "{}{}{}",
            pills(
                "clock",
                &[
                    ("turn", "per turn", d.clock == "turn"),
                    ("chess", "chess clock", d.clock == "chess"),
                    ("off", "no clock", d.clock == "off"),
                ],
            ),
            amount("timed", "clockSecs", d.clock_secs, 6000, "seconds"),
            amount(
                "gains",
                "clockInc",
                d.clock_inc,
                600,
                "seconds back per turn"
            ),
        ),
    ));
    b.push_str(&row(
        "Discard time",
        "How long everybody has to discard on a seven. 0 means no limit.",
        &amount("", "discardSecs", d.discard_secs, 600, "seconds"),
    ));
    b.push_str(&row(
        "Bank",
        "Show exactly how many cards the bank has left, or only how big each stack looks.",
        &pills(
            "bank",
            &[
                ("exact", "exact count", d.bank_exact),
                ("rough", "stack size", !d.bank_exact),
            ],
        ),
    ));
    b.push_str(&row(
        "Log",
        "Keep a list of every move on screen, or play from memory.",
        &pills(
            "log",
            &[
                ("on", "keep a log", d.log),
                ("off", "play from memory", !d.log),
            ],
        ),
    ));
    b.push_str("</form>");
    b
}

/// The one script the page carries: forms that save themselves.
///
/// A change on the dealing form posts it whole; typing in the rename posts it
/// after the typing pauses. Failures are silent because the next change posts
/// everything again: the form is the state and the server stores whatever the
/// last post said.
const SAVES_ITSELF: &str = "<script>\
document.querySelectorAll('form.autosave').forEach(f=>\
f.addEventListener('change',()=>\
fetch(f.action,{method:'POST',body:new URLSearchParams(new FormData(f))})));\
const r=document.querySelector('.rename');\
if(r){const i=r.querySelector('input');let t;\
const save=()=>fetch(r.action,{method:'POST',body:new URLSearchParams(new FormData(r))});\
i.addEventListener('input',()=>{clearTimeout(t);t=setTimeout(save,600)});\
r.addEventListener('submit',e=>{e.preventDefault();save();});}\
</script>";

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const EXTRA: &str = "
#tabAccount:checked ~ .tabs label[for=\"tabAccount\"],
#tabDealing:checked ~ .tabs label[for=\"tabDealing\"] {
  background: var(--primary); color: var(--primary-foreground); }
#tabAccount:checked ~ .paneAccount { display: block; }
#tabDealing:checked ~ .paneDealing { display: block; }
/* Air inside the scroll container, so a focus ring is drawn rather than
   shaved off at the pane's edge. */
.pane { padding: 4px 6px; }
/* Settings, one to a row: what it is on the left, the control on the right,
   every control starting on the same line. */
.lead { color: var(--muted-foreground); font-size: 14px; margin: .8rem 0 1rem; }
.row { display: grid; grid-template-columns: minmax(0, 22rem) minmax(0, 1fr);
       gap: .6rem clamp(20px, 4vw, 64px); align-items: center;
       padding: 1.05rem 0; border-top: 1px solid var(--border); }
.paneAccount > .row:first-child { border-top: 0; }
.row h3 { font: 600 15px/1.3 Figtree, system-ui, sans-serif;
          color: var(--foreground); margin: 0 0 .2rem; }
.row p { font-size: 13px; line-height: 1.45; color: var(--muted-foreground); margin: 0; }
.how { display: flex; flex-wrap: wrap; align-items: center; gap: .6rem 1rem; }
.how form { margin: 0; }
.figure { font-size: 14px; color: var(--foreground); }
.aside { font-size: 14px; color: var(--primary); text-underline-offset: .15em; }
@media (max-width: 720px) { .row { grid-template-columns: 1fr; } }
.rename { width: min(22em, 100%); }
.rename input, .amount input {
  font: 400 15px Figtree, system-ui, sans-serif; color: var(--foreground);
  background: var(--background); border: 1px solid var(--border);
  border-radius: var(--radius-md); padding: .5em .7em; box-sizing: border-box; }
.rename input { width: 100%; }
.pills { display: inline-flex; flex-wrap: wrap; gap: 4px; background: var(--background);
         border-radius: var(--radius-md); padding: 4px; }
.pills input { position: absolute; width: 1px; height: 1px; opacity: 0; }
.pill { font: 600 14px Figtree, system-ui, sans-serif; cursor: pointer;
        color: var(--muted-foreground); padding: .45em 1em;
        border-radius: var(--radius-md); }
.pills input:checked + .pill { background: var(--primary);
                               color: var(--primary-foreground); }
.pills input:focus-visible + .pill { outline: 2px solid var(--foreground);
                                     outline-offset: 2px; }
.amount { display: inline-flex; align-items: center; gap: .6em; }
.amount input { width: 5.5em; }
.amount .unit { font-size: 14px; color: var(--muted-foreground); }
.chairs { display: grid; gap: .5rem; min-width: 0; }
.chairs label { display: flex; align-items: center; gap: .8em; min-width: 0; }
.chairs .unit { flex: none; width: 4.6em; font-size: 14px; color: var(--muted-foreground); }
.chairs select {
  font: 400 15px Figtree, system-ui, sans-serif; color: var(--foreground);
  background: var(--background); border: 1px solid var(--border);
  border-radius: var(--radius-md); padding: .5em .7em; width: 23em; min-width: 0; }
.dealing:has(#seats-3:checked) .chair3,
.how:has(#clock-off:checked) .timed,
.how:not(:has(#clock-chess:checked)) .gains { display: none; }
";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Session;
    use crate::people::NoAliases;
    use crate::store::{game_id, Chair, Setup};
    use carranta_core::state::TradeMode;

    fn roster() -> Vec<(String, String)> {
        [("trained@12", "Neat 12"), ("house@1", "House bot")]
            .map(|(a, l)| (a.to_string(), l.to_string()))
            .to_vec()
    }

    fn signed_in(name: &str) -> Who {
        Who {
            offered: true,
            signed_in: true,
            name: name.to_string(),
        }
    }

    fn played(seed: u64, key: &str, name: &str) -> Saved {
        let mut s = Session::new(4, seed, TradeMode::Full);
        for _ in 0..2000 {
            let v = s.version();
            if s.choices().is_empty() || s.act(0, v).is_err() {
                break;
            }
        }
        let (seats, dealt, mode) = s.table();
        Saved {
            id: game_id(seed),
            seats,
            seed: dealt,
            mode,
            rules: carranta_core::state::RULES_VERSION,
            name: String::new(),
            by: String::new(),
            dealt: seed,
            winner: s.winner(),
            setup: Setup {
                chairs: vec![
                    Chair::person(key, name),
                    Chair::bot(),
                    Chair::bot(),
                    Chair::bot(),
                ],
                ..Default::default()
            },
            moves: s.moves().to_vec(),
            times: s.times().to_vec(),
        }
    }

    #[test]
    fn the_page_is_the_name_the_provider_and_the_record() {
        let history = vec![played(11, "egonkey000000000", "Egon")];
        let html = page(
            &history,
            &history,
            &[],
            false,
            &NoAliases,
            "egonkey000000000",
            &signed_in("Egon"),
            &Defaults::default(),
            &roster(),
            false,
            None,
        );
        assert!(html.contains("value=\"Egon\""), "the name, editable");
        assert!(html.contains("action=\"/account/name\""));
        assert!(html.contains("action=\"/signout\""));
        assert!(html.contains("id=\"tabAccount\""), "the account tab");
        assert!(html.contains("id=\"tabDealing\""), "the settings tab");
        assert!(
            !html.contains("id=\"tabPrivacy\""),
            "privacy is a section of Account, not a tab"
        );
        assert!(
            html.contains("id=\"profile-private\" checked"),
            "private is where everybody starts"
        );
        assert!(html.contains("class=\"weeks\""), "the activity graph");
        assert!(html.contains("What your games add up to"), "the record");
        assert!(html.contains("Your games"), "and the list");
        assert!(html.contains("id=\"tabGames\" tabindex=\"-1\" checked"));
        assert_eq!(
            html.matches("<script").count(),
            1,
            "one script, the self-saving forms, and nothing else"
        );
        assert!(!html.contains("Save table defaults"), "no button to forget");
    }

    #[test]
    fn somebody_else_s_games_are_not_your_record() {
        let history = vec![played(12, "somebodyelse00000", "Frida")];
        let html = page(
            &history,
            &history,
            &[],
            false,
            &NoAliases,
            "egonkey000000000",
            &signed_in("Egon"),
            &Defaults::default(),
            &roster(),
            false,
            None,
        );
        assert!(
            html.contains("0 games in the last half year"),
            "the activity counts nothing rather than borrowing somebody's games"
        );
    }

    #[test]
    fn defaults_survive_the_trip_through_their_query_string() {
        let d = Defaults {
            seats: 3,
            clock: "chess".to_string(),
            clock_secs: 300,
            clock_inc: 5,
            discard_secs: 25,
            pace: "instant".to_string(),
            bank_exact: false,
            log: false,
            public: true,
            chat: true,
            bots: [String::new(), "house@1".into(), "gone@4".into()],
        };
        assert_eq!(Defaults::from_query(&d.to_query()), d, "exact round trip");
        // Junk is not stored: whatever arrives, what is written is a line this
        // build would have written itself.
        let mangled =
            Defaults::from_query("seats=11&clock=sundial&discardSecs=9999&pace=ludicrous");
        assert_eq!(mangled.seats, 4);
        assert_eq!(mangled.clock, "turn");
        assert_eq!(mangled.discard_secs, 600, "clamped, not trusted");
        assert_eq!(mangled.pace, "fast");
        let posted = Defaults::from_query("bot1=house%401&bot2=a%26public%3Dyes&bot3=");
        assert_eq!(posted.bots, ["house@1", "", ""], "decoded, and only names");
        let kept = d.clone().with_bots_from(&roster());
        assert_eq!(
            kept.bots,
            ["", "house@1", ""],
            "a bot that left is not asked for"
        );
        // The page carries the form, prefilled.
        let html = page(
            &[],
            &[],
            &[],
            false,
            &NoAliases,
            "egonkey000000000",
            &signed_in("Egon"),
            &d,
            &roster(),
            true,
            None,
        );
        assert!(html.contains("action=\"/account/table\""));
        assert!(html.contains("name=\"seats\" value=\"3\" id=\"seats-3\" checked"));
        assert!(html.contains("Our best: Neat 12"));
        assert_eq!(html.matches("value=\"house@1\" selected").count(), 1);
        assert!(html.contains("name=\"clock\" value=\"chess\" id=\"clock-chess\" checked"));
    }

    #[test]
    fn a_hostile_name_is_escaped_everywhere_it_appears() {
        let html = page(
            &[],
            &[],
            &[],
            false,
            &NoAliases,
            "egonkey000000000",
            &signed_in("<script>alert(1)</script>"),
            &Defaults::default(),
            &roster(),
            false,
            None,
        );
        assert!(!html.contains("<script>alert"));
        assert!(html.contains("&lt;script&gt;"));
    }
}
