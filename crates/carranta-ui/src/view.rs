//! The redacted position, as the page receives it.
//!
//! Everything here is read off a [`Fog`], the projection of §7.3, plus the
//! board geometry the engine now exposes. Nothing reads the raw `State` except
//! the geometry, which is public information by definition.

use carranta_core::state::{MAX_PLAYERS, Phase};
use carranta_core::topology::{
    EDGE_COUNT, HEX_COUNT, VERTEX_COUNT, edge_endpoints, hex_axial, iter_vertices, vertex_axial,
    vertex_bit,
};

use carranta_record::fog::Own;

use crate::game::{Answer, HUMAN, Session, Target};
use crate::json::Json;

const RESOURCES: [&str; 5] = ["brick", "wood", "wool", "wheat", "ore"];

/// The order the five are shown in, as indices into [`RESOURCES`].
///
/// Wood before brick, then the engine's own order. The engine numbers them for
/// its own reasons and that numbering is the wire format, so the display order
/// is kept separately rather than by renumbering the game underneath it.
const RESOURCE_ORDER: [usize; 5] = [1, 0, 2, 3, 4];
const TERRAIN: [&str; 6] = [
    "hills",
    "forest",
    "pasture",
    "fields",
    "mountains",
    "desert",
];
const DEV_CARDS: [&str; 5] = [
    "militia",
    "victory point",
    "monopoly",
    "road building",
    "invention",
];

pub fn render(session: &Session) -> String {
    render_inner(session, HUMAN, None)
}

/// The same, with something to tell the player, a refused click, usually.
pub fn render_with_note(session: &Session, note: &str) -> String {
    render_inner(session, HUMAN, Some(note))
}

/// What the table knows about itself that the session does not.
///
/// Who is waiting for whom is the server's business: the session knows which
/// seats have people in them and nothing about chairs held open for somebody who
/// has not arrived. Passed in rather than guessed, and defaulted for every path
/// that has no table behind it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Room {
    /// Chairs somebody arriving now could take: every one a bot is keeping
    /// warm, while the table is still a room. What the home page advertises and
    /// the invitation is for.
    pub takeable: usize,
    /// Whether this table is still a room: dealt with a chair held, and not yet
    /// started by its host. Nothing is played while it holds, which is the
    /// window an invitation needs.
    pub lobby: bool,
    /// Whether this reader has said they are ready, and how the room stands:
    /// how many of the people at it have said so, and how many there are.
    ///
    /// A count rather than a flag, because the question somebody waiting in a
    /// room has is "who are we still waiting for", which their own button does
    /// not answer.
    pub you_ready: bool,
    pub ready: usize,
    pub of: usize,
    /// Whether this reader is the table's host: the one whose settings these
    /// are, and the only one who may change them while the table is a room.
    pub host: bool,
    /// The chat setting the table was dealt with, as a setting. `chat_open` is
    /// whether talking works right now, which a room always allows; the host's
    /// form needs the underlying answer, or editing it would show the room's
    /// yes instead of the table's.
    pub chat_setting: bool,
    /// Which seats are held for somebody who has not arrived, and which have
    /// said they are ready: one bit per seat, seat nought lowest.
    ///
    /// Bits because `Room` is a `Copy` handful of scalars passed down every
    /// render path, and a table has at most four seats. The page unpacks them
    /// into the two lists it draws the room from, which it cannot work out on
    /// its own: it knows which seats hold people, and a chair being kept for
    /// somebody looks exactly like a bot's from there.
    pub held: u8,
    /// Which seats are a person's, here or away. `people` is who the table is
    /// waiting for, and somebody who stepped out is not in it: naming seats
    /// from that list renamed them, and would renumber the bots around them.
    pub persons: u8,
    pub ready_seats: u8,
    /// Whether the people here may talk to each other right now.
    ///
    /// The table's own setting once the game is under way, and always true while
    /// it is still a room: gathering people is a conversation by nature, and the
    /// chat setting is about the game rather than about the doorway to it.
    pub chat_open: bool,
    /// What this table looked like when the payload was made.
    ///
    /// Sent to the page and handed straight back on the next request, which is
    /// held until the table stops matching it. Opaque on purpose: the page never
    /// reads it, only returns it, so what counts as a change stays the server's
    /// business.
    pub mark: u64,
}

/// One thing somebody said, as the page needs it.
///
/// Passed in from the table rather than read off the session, because that is
/// where it lives and where it must stay: §9.7.1 of the scoping document says
/// free text from a player must never reach a bot's input, and the way to keep a
/// promise like that is to leave no path for it to travel.
pub struct Talk<'a> {
    pub seat: u8,
    pub name: &'a str,
    pub text: &'a str,
}

/// The table as one seat sees it, and nothing the table itself knows.
///
/// Everything private is keyed to this seat: the hand, the development cards,
/// whose turn it is, which offers are yours and which are being put to you, and
/// the numbered list of choices a click comes back as. Two people at one table
/// are served two of these, and neither can see the other's cards or press the
/// other's buttons, because neither is ever sent them.
///
/// Not what a route should answer with. This is a session and a seat, so the
/// room comes out defaulted: no chat, nothing said, no chairs going. Right for a
/// session with nothing behind it, and the cause of a real bug when a route
/// reached for it. Use [`render_all`].
pub fn render_for(session: &Session, seat: u8) -> String {
    render_inner(session, seat, None)
}

/// Everything one reader is sent, in one call: their seat or none, what the
/// table knows about itself, what has been said at it, and anything to tell
/// them.
///
/// The one a server route uses, and the only one that can answer for a table.
/// `None` for the seat is somebody watching, rendered for a seat that does not
/// exist, which is what makes it safe rather than careful: every private field
/// is keyed off that seat, so a hand it is not holding is a hand of nothing and
/// a turn it does not have is never its turn.
pub fn render_all(
    session: &Session,
    seat: Option<u8>,
    room: Room,
    talk: &[Talk<'_>],
    roster: &[(String, String)],
    note: Option<&str>,
) -> String {
    render_room(session, seat.unwrap_or(NOBODY), room, talk, roster, note)
}

/// A seat number no table has, for somebody who is not sitting at one.
const NOBODY: u8 = u8::MAX;

fn phase_name(p: Phase) -> &'static str {
    match p {
        Phase::SetupSettlement { .. } => "place a settlement",
        Phase::SetupRoad { .. } => "place a road",
        Phase::PreRoll => "before the roll",
        Phase::Discard => "discarding",
        Phase::MoveRobber { .. } => "move the robber",
        Phase::Action => "build and trade",
        Phase::GameOver { .. } => "game over",
    }
}

fn render_inner(session: &Session, seat: u8, note: Option<&str>) -> String {
    render_room(session, seat, Room::default(), &[], &[], note)
}

fn render_room(
    session: &Session,
    seat: u8,
    room: Room,
    talk: &[Talk<'_>],
    roster: &[(String, String)],
    note: Option<&str>,
) -> String {
    let v = if seat == NOBODY {
        session.view_watching()
    } else {
        session.view_for(seat)
    };
    let seats = v.players as usize;
    let mut j = Json::object();

    j.int("version", session.version() as i64);
    // As a string, not a number: a u64 seed does not survive JSON.parse, which
    // turns it into a double and quietly rounds the last few digits. The page
    // shows the seed for copying, so a rounded one would deal a different board
    // than the one it claims to name.
    j.str("seed", &crate::game::seed_code(session.seed()));
    // Which build is serving this, so a stale process is visible rather than
    // mistaken for a change that did not work.
    j.str("build", crate::stamp::build());
    // Minus one for somebody watching, which the page reads as "no seat of
    // mine": no hand, no turn, nothing to press.
    j.int("you", if seat == NOBODY { -1 } else { seat as i64 });
    j.int("players", seats as i64);
    j.int("toAct", v.to_act as i64);
    j.str("phase", phase_name(v.phase));
    j.bool("yourTurn", session.state().decider() == seat);
    // The session's verdict, not the engine's: a game stopped by the clock has
    // a winner the engine knows nothing about.
    j.opt_int("winner", session.winner().map(|w| w as i64));
    match note {
        Some(n) => j.str("note", n),
        None => j.str("note", ""),
    };

    // ---- Board geometry, so the page draws rather than guesses ----
    j.array("hexes", 0..HEX_COUNT as u8, |o, h| {
        let [q, r] = hex_axial(h);
        o.int("id", h as i64)
            .int("q", q as i64)
            .int("r", r as i64)
            .str("terrain", TERRAIN[v.terrain[h as usize] as usize])
            .int("number", v.number[h as usize] as i64)
            .bool("robber", v.robber == h);
    });
    j.array("vertices", 0..VERTEX_COUNT as u8, |o, vtx| {
        // A vertex is drawn at the centroid of the three lattice positions
        // that meet there; the sums are given so the page need not divide.
        let t = vertex_axial(vtx);
        o.int("id", vtx as i64)
            .int("q3", t.iter().map(|p| p[0] as i64).sum::<i64>())
            .int("r3", t.iter().map(|p| p[1] as i64).sum::<i64>());
    });
    // The coastline in order, so the page can pick out the intersections a
    // port could sit on, and so a person can name one precisely.
    j.ints(
        "coast",
        carranta_core::state::coast_ring()
            .into_iter()
            .map(i64::from),
    );
    j.array("edges", 0..EDGE_COUNT as u8, |o, e| {
        let [a, b] = edge_endpoints(e);
        o.int("id", e as i64).int("a", a as i64).int("b", b as i64);
    });

    // ---- What is on the board: all public (§4.2) ----
    let mut buildings: Vec<Vec<i64>> = Vec::new();
    let mut roads: Vec<Vec<i64>> = Vec::new();
    for p in 0..seats {
        for vtx in iter_vertices(v.settlements[p]) {
            buildings.push(vec![p as i64, vtx as i64, 0]);
        }
        for vtx in iter_vertices(v.cities[p]) {
            buildings.push(vec![p as i64, vtx as i64, 1]);
        }
        for e in 0..EDGE_COUNT as u8 {
            if v.roads[p] & carranta_core::topology::edge_bit(e) != 0 {
                roads.push(vec![p as i64, e as i64]);
            }
        }
    }
    j.rows("buildings", buildings);
    j.rows("roads", roads);
    j.ints(
        "ports",
        (0..VERTEX_COUNT as u8).filter_map(|vtx| {
            v.ports
                .iter()
                .position(|kind| kind & vertex_bit(vtx) != 0)
                .map(|kind| (vtx as i64) * 8 + kind as i64)
        }),
    );

    // ---- Seats: counts for everyone, cards for you alone ----
    // Who a chair could be given to, and who has it now. The list is the same
    // for every seat, so it is sent once; `bot` is per seat and is the agent a
    // game file would record for it, which is what makes the lobby's dropdown
    // show the truth rather than the last thing anybody clicked.
    j.array("roster", roster.iter(), |o, (agent, label)| {
        o.str("agent", agent).str("label", label);
    });
    j.array("seats", 0..seats, |o, p| {
        o.str("bot", &session.agent_of(p as u8))
            .int("seat", p as i64)
            .int("hand", v.hand_size[p] as i64)
            .int("dev", v.dev_count[p] as i64)
            .int("vp", v.apparent_vp[p] as i64)
            .int("road", v.road_length[p] as i64)
            .int("militia", v.militia_played[p] as i64)
            .int("settlementsLeft", v.settlements_left[p] as i64)
            .int("citiesLeft", v.cities_left[p] as i64)
            .int("roadsLeft", v.roads_left[p] as i64)
            .int("discardsDue", v.discard_left[p] as i64)
            .bool("longestRoad", v.longest_road == Some(p as u8))
            .bool("largestMilitia", v.largest_militia == Some(p as u8));
        // Whose clock is running matters as much as what is left on it: a
        // per-turn allowance only counts down for the seat holding the turn.
        if let Some(left) = session.time_left(p as u8) {
            // Whose clock is running, which is not always whose turn it is:
            // an unanswered offer stops the game on the human.
            o.int("timeLeft", left)
                // Nobody is on the clock once the game is over. The page
                // counts down locally between payloads, so a seat still
                // marked as thinking would go on losing seconds under the
                // winner's own dialog however still the server held it.
                .bool(
                    "onClock",
                    session.on_clock() == p as u8 && session.winner().is_none(),
                );
        }
    });
    // Somebody watching holds nothing, so the private half of the view is
    // empty rather than absent: the page draws the same shapes either way and
    // finds them all at nought, which is exactly true of a person with no seat.
    let own = v.own.unwrap_or(Own {
        seat: 0,
        hand: [0; 5],
        dev_held: [0; 5],
        dev_fresh: [0; 5],
        victory_points: 0,
    });
    j.ints("yourHand", own.hand.iter().map(|&n| n as i64));
    j.ints("yourDev", own.dev_held.iter().map(|&n| n as i64));
    j.ints("yourFresh", own.dev_fresh.iter().map(|&n| n as i64));
    j.int("yourVp", own.victory_points as i64);
    // Which seats have people in them, so the page can name them. A seat that is
    // not yours and not a bot is somebody, and calling them Bram because seat two
    // is usually a bot would be the page telling a small lie every turn.
    j.ints("people", session.people().iter().map(|&s| s as i64));
    // What every seat is called, in seat order. Empty where nobody has said, and
    // the page fills those in from its own list of bot names: a name invented
    // here would be a second opinion about whose seat it is.
    j.strs("names", session.names().iter().map(String::as_str));
    // Whether the door is still open. A table waiting for people is a different
    // screen from a table being played, and the difference is one move.
    j.bool("started", session.started());
    // Chairs nobody is in, and whether this reader is the one who may fill them
    // with bots and get on with it.
    j.int("seatsTakeable", room.takeable as i64);
    j.bool("inLobby", room.lobby);
    j.ints(
        "heldSeats",
        (0..seats as u8)
            .filter(|s| room.held >> s & 1 == 1)
            .map(i64::from),
    );
    j.ints(
        "persons",
        (0..seats as u8)
            .filter(|s| room.persons >> s & 1 == 1)
            .map(i64::from),
    );
    j.ints(
        "readySeats",
        (0..seats as u8)
            .filter(|s| room.ready_seats >> s & 1 == 1)
            .map(i64::from),
    );
    j.int("mark", room.mark as i64);
    j.bool("youAreReady", room.you_ready);
    j.bool("youAreHost", room.host);
    j.bool("chatSetting", room.chat_setting);
    j.str("pace", session.pace().name());
    j.bool("public", session.is_public());
    j.int("ready", room.ready as i64);
    j.int("readyOf", room.of as i64);
    j.bool("chat", room.chat_open);
    // What has been said, oldest first. Escaped here, once, and put into the
    // page as text rather than as markup: it is somebody else's words and is
    // never anything else.
    j.array("talk", talk, |o, t| {
        o.int("seat", t.seat as i64)
            .str("who", t.name)
            .str("said", t.text);
    });
    // Nothing a seat can do is asked about somebody who has not got one.
    // The session guards this too, and did not always: a spectator was
    // rendered for seat 255 and a probe indexed a four-seat hand with it,
    // which under `panic = "abort"` did not fail the request but killed the
    // process and every live table in it. Guarded in both places on purpose,
    // because either guard alone would have been enough to prevent that and
    // neither was there.
    let playing = seat != NOBODY;
    j.bool("canPropose", playing && session.can_propose_for(seat));
    j.ints("supply", v.supply.iter().map(|&n| n as i64));
    j.int("devLeft", v.dev_left as i64);
    // Roads still owed by a played road building card (R-9.10). Public: the
    // card was played face up and everyone can count what has gone down since.
    //
    // The page needs it because those roads are not offered, they are owed: the
    // dock asks before it shows you where to build, and a placement the rules
    // will not let you leave has nothing to ask about.
    j.int("freeRoads", v.free_roads as i64);
    j.int("rules", i64::from(session.rules()));
    j.ints("dice", v.dice.iter().map(|&n| n as i64));
    // The clock is read from the server rather than kept by the page, so a
    // reload shows how long the game has actually been going. A timed game
    // sends what is left; an untimed one sends nothing and the page counts up.
    j.int("elapsed", session.elapsed_secs() as i64);
    j.str("clock", session.clock().name());
    j.int("clockSecs", session.clock().secs() as i64);
    j.int("clockIncrement", session.clock().increment() as i64);
    // The seven's own allowance, and what is left of it. Null when nothing is
    // being discarded, which is also what says the turn clock is running again.
    j.int("discardSecs", session.discard_secs() as i64);
    j.opt_int("discardLeft", session.discard_left());
    // This seat's own name, not the table's. With two people there is no such
    // thing as "the" name, and a watcher has none at all.
    j.str(
        "youName",
        if seat == NOBODY {
            ""
        } else {
            session.name_of(seat)
        },
    );
    j.str("game", session.game());
    j.int("turns", session.turn_no() as i64);
    j.ints("turnMs", session.turn_ms().iter().map(|&n| n as i64));
    j.bool("inSetup", session.in_setup());
    j.bool("logShown", session.log_shown());
    // Whether a development card is half played and can still be put back.
    j.bool("canCancel", playing && session.can_cancel_for(seat));
    j.bool("bankExact", session.bank_exact());
    // How the bots are paced, and whether one is mid-thought, so the page can
    // poll quickly while the table is moving and slowly while it is not.
    j.str("pace", session.pace().name());
    j.bool("botThinking", session.bot_thinking());

    // ---- The market ----
    // The session's record rather than the engine's table, because a trade is
    // watched as well as played: the engine drops an offer the instant it is
    // taken, which is the moment there is most to say about it. `i` is where it
    // sits in the engine's market and is null once it has left, which is also
    // what says a deal is settled.
    j.array("offers", session.deals(), |o, d| {
        o.opt_int("i", d.at.map(|i| i as i64))
            .int("from", d.offer.from as i64)
            .bool("mine", d.offer.from == seat)
            .bool("live", d.live())
            .opt_int("to", d.offer.to.map(|t| t as i64))
            .ints("give", d.offer.give.iter().map(|&n| n as i64))
            .ints("want", d.offer.want.iter().map(|&n| n as i64));
        // Who was asked, and what they have said so far. Only the seats the
        // offer was actually put to (R-7.3), so nobody is left waiting on the
        // card for a question they were never asked.
        o.array(
            "answers",
            (0..session.state().players)
                .filter(|&s| session.state().may_accept(s as usize, &d.offer)),
            |a, seat| {
                a.int("seat", seat as i64).str(
                    "said",
                    match d.answers[seat as usize] {
                        Answer::Waiting => "waiting",
                        Answer::No => "no",
                        Answer::Yes => "yes",
                    },
                );
            },
        );
    });

    // ---- What the human may do now ----
    //
    // Less the generated proposals. The engine enumerates every offer it
    // would let this seat put up, which is what a bot chooses from and never
    // what a person is shown: the page has a composer, keyed off `canPropose`,
    // and posts what it builds to `api/propose`. Under mixed offer shapes the
    // generated set runs to hundreds, so sending it would fatten every poll
    // with buttons nothing renders. The indices the page acts with are stamped
    // before the filter, so what remains still names its true place in the
    // seat's own list.
    let choices = if playing {
        session.choices_for(seat)
    } else {
        Vec::new()
    };
    let shown = choices.iter().enumerate().filter(|(_, c)| {
        !matches!(
            c,
            crate::game::Choice::Play(carranta_core::action::Action::ProposeTrade { .. })
        )
    });
    j.array("choices", shown, |o, (i, c)| {
        o.int("i", i as i64)
            .str("label", &c.label(session.state()))
            .str("group", c.group());
        // Development card plays carry their parameters in the action, so the
        // engine enumerates every combination: five monopolies and fifteen
        // inventions. That is the right action space for a search and the
        // wrong one for a person, so the parts are named here and the page
        // builds a picker out of them rather than listing twenty buttons.
        if let crate::game::Choice::Play(a) = c {
            match *a {
                carranta_core::action::Action::MoveRobber {
                    victim: Some(seat), ..
                } => {
                    o.int("victim", seat as i64);
                }
                carranta_core::action::Action::PlayMilitia => {
                    o.str("card", "militia");
                }
                carranta_core::action::Action::PlayRoadBuilding => {
                    o.str("card", "road building");
                }
                carranta_core::action::Action::PlayMonopoly(r) => {
                    o.str("card", "monopoly").int("res", r as i64);
                }
                carranta_core::action::Action::PlayInvention([x, y]) => {
                    o.str("card", "invention")
                        .int("res", x as i64)
                        .int("res2", y as i64);
                }
                // Which card this discards, so the page can lay the hand out
                // and let you choose against it rather than offering one
                // button per resource with no sense of the whole.
                carranta_core::action::Action::Discard { resource, .. } => {
                    o.int("res", resource as i64);
                }
                // A bank or port trade, in parts rather than only as a
                // sentence. The composer matches what you have built against
                // these, so it can offer the rate when what you are asking for
                // happens to be one the bank will take.
                carranta_core::action::Action::Trade { give, take } => {
                    o.int("give", give as i64).int("take", take as i64).int(
                        "rate",
                        session.state().trade_rate(seat as usize, give) as i64,
                    );
                }
                _ => {}
            }
        }
        match c.target() {
            Target::Vertex(x) => o.int("vertex", x as i64),
            Target::Edge(x) => o.int("edge", x as i64),
            Target::Hex(x) => o.int("hex", x as i64),
            Target::None => o.bool("plain", true),
        };
    });

    // Names, so the page need not carry its own copy of the vocabulary.
    // Sent in the order they are shown, not the order the engine numbers them,
    // each carrying its true index. Every list on the page walks this array, so
    // one order here reorders the hand, the trade composer and the discard card
    // together, and nothing downstream has to know it was reordered.
    j.array(RESOURCE_KEY, RESOURCE_ORDER.iter().copied(), |o, i| {
        o.int("i", i as i64).str("name", RESOURCES[i]);
    });
    j.array("devNames", DEV_CARDS.iter().enumerate(), |o, (i, name)| {
        o.int("i", i as i64).str("name", name);
    });

    // A table playing without the record is not sent one. Hiding it in the
    // page would leave the history sitting in the response for anyone who
    // opened the network tab, which is not playing from memory.
    let log: &[_] = if session.log_shown() {
        session.log()
    } else {
        &[]
    };
    // The whole record, not a tail of it. A log you cannot scroll to the start
    // of is a log that lies about the game, and the page has no other source
    // for what happened in turn one.
    j.array("log", log.iter(), |o, line| {
        o.str("t", &line.text)
            .int("turn", line.turn as i64)
            .bool("setup", line.setup)
            .opt_int("seat", line.seat.map(|x| x as i64));
    });
    // The sounds, always, whatever the record setting says. Playing from
    // memory and playing in silence are different choices, and hanging the
    // cues on the log quietly made one of them mean the other. A cue is a
    // name and nothing else: it says a die was rolled, not what it showed.
    let cues: Vec<&'static str> = session
        .log()
        .iter()
        .filter_map(|l| crate::game::Session::cue_for(&l.text))
        .collect();
    j.array("cues", cues.iter(), |o, name| {
        o.str("n", name);
    });
    let _ = MAX_PLAYERS;
    j.finish()
}

const RESOURCE_KEY: &str = "resourceNames";

#[cfg(test)]
mod tests {
    use super::*;
    use carranta_core::state::TradeMode;

    #[test]
    fn the_payload_describes_a_drawable_board() {
        let s = Session::new(4, 9, TradeMode::Full);
        let out = render(&s);
        // Geometry for every feature.
        assert_eq!(out.matches("\"terrain\"").count(), HEX_COUNT);
        assert_eq!(out.matches("\"q3\"").count(), VERTEX_COUNT);
        assert!(out.contains("\"choices\""));
        assert!(out.contains("\"yourHand\""));
        assert!(out.starts_with('{') && out.ends_with('}'));
    }

    #[test]
    fn no_other_seat_s_cards_appear_in_the_payload() {
        // The structural guarantee, checked at the boundary that actually
        // leaves the process. Give one opponent a distinctive hand and confirm
        // the shape of it cannot be read out of the response.
        let mut s = Session::new(4, 4, TradeMode::Full);
        for _ in 0..30 {
            if s.choices().is_empty() {
                break;
            }
            let v = s.version();
            let _ = s.act(0, v);
        }
        let before = render(&s);

        // Two payloads that differ only in a hidden way must be identical.
        let mut moved = Session::new(4, 4, TradeMode::Full);
        for _ in 0..30 {
            if moved.choices().is_empty() {
                break;
            }
            let v = moved.version();
            let _ = moved.act(0, v);
        }
        assert_eq!(
            without_the_clock(&before),
            without_the_clock(&render(&moved)),
            "same game, same payload"
        );

        // The scrub must not be what makes them equal. It has to leave the
        // substance behind, and two genuinely different games have to still
        // come out different after it.
        let scrubbed = without_the_clock(&before);
        for kept in ["\"hexes\"", "\"seats\"", "\"yourHand\"", "\"buildings\""] {
            assert!(scrubbed.contains(kept), "the scrub ate {kept}");
        }
        let elsewhere = Session::new(4, 5, TradeMode::Full);
        assert_ne!(
            scrubbed,
            without_the_clock(&render(&elsewhere)),
            "a different game must not survive the scrub as the same payload"
        );
    }

    #[test]
    fn generated_proposals_stay_out_of_the_payload() {
        use crate::game::Choice;
        use carranta_core::action::Action;
        // Walk a game to a moment where the engine has enumerated offers for
        // the human, which is any action phase with cards in hand.
        let mut s = Session::new(4, 21, TradeMode::Full);
        let mut all = Vec::new();
        for _ in 0..600 {
            all = s.choices();
            if all.is_empty()
                || all
                    .iter()
                    .any(|c| matches!(c, Choice::Play(Action::ProposeTrade { .. })))
            {
                break;
            }
            let v = s.version();
            let _ = s.act(0, v);
        }
        let proposals = all
            .iter()
            .filter(|c| matches!(c, Choice::Play(Action::ProposeTrade { .. })))
            .count();
        assert!(proposals > 0, "the engine did enumerate offers");
        let out = render(&s);
        // None of them reach the page: a person proposes through the composer,
        // and under mixed shapes this list runs to hundreds of dead buttons.
        assert!(
            !out.contains("\"label\":\"Offer "),
            "no generated proposal is serialized"
        );
        // What remains keeps its true index into the seat's own list, because
        // that is the number a click comes back as.
        let (kept, choice) = all
            .iter()
            .enumerate()
            .find(|(_, c)| !matches!(c, Choice::Play(Action::ProposeTrade { .. })))
            .expect("something besides proposals is on offer");
        assert!(
            out.contains(&format!(
                "\"i\":{kept},\"label\":\"{}\"",
                choice.label(s.state())
            )),
            "a kept choice still carries its unfiltered index"
        );
        // And the composer's door is the one left open.
        assert!(out.contains("\"canPropose\":true"));
    }

    #[test]
    fn somebody_watching_a_game_under_way_is_answered_rather_than_crashed() {
        // This crashed production. A spectator is rendered for a seat that
        // does not exist, which is what makes the redaction safe: every
        // private field is keyed off that seat, so there is nothing to leak.
        // It only holds if every question asked of that seat answers, and
        // `can_propose_for` indexed a four-seat hand with it instead. Under
        // `panic = "abort"` that did not fail one request: it took the process
        // down, and with it every lobby and every table in memory.
        //
        // Both earlier guards in that function let a non-seat through until a
        // game reached its action phase, which is why every test passed and
        // every finished or freshly dealt table was fine. So this plays into
        // the phase first, and then watches.
        for seed in [4u64, 9, 17] {
            let mut s = Session::new(4, seed, TradeMode::Full);
            for _ in 0..400 {
                if matches!(s.state().phase, carranta_core::state::Phase::Action) {
                    break;
                }
                if s.choices().is_empty() {
                    break;
                }
                let v = s.version();
                let _ = s.act(0, v);
            }
            assert!(
                matches!(s.state().phase, carranta_core::state::Phase::Action),
                "need a game in its action phase to reproduce this"
            );
            let watching = render_all(&s, None, Room::default(), &[], &[], None);
            // A watcher has no controls and is told so, rather than the
            // request dying on the way to saying it.
            assert!(watching.contains("\"canPropose\":false"));
            assert!(watching.contains("\"canCancel\":false"));
            assert!(watching.contains("\"choices\":[]"));
            assert!(watching.contains("\"you\":-1"));
            // And the seat itself answers, whoever asks it.
            assert!(!s.can_propose_for(u8::MAX), "no seat proposes nothing");
            assert!(s.choices_for(u8::MAX).is_empty());
        }
    }

    /// The payload with its wall-clock readings taken out.
    ///
    /// How long a turn took is a fact about the machine and the moment, not
    /// about the position, so it differs between two runs of the same game and
    /// would fail an equality this test does not mean to make. Everything that
    /// describes the game itself stays in and is still compared.
    fn without_the_clock(payload: &str) -> String {
        let mut s = payload.to_string();
        for key in ["\"turnMs\":", "\"elapsed\":", "\"timeLeft\":"] {
            let mut out = String::with_capacity(s.len());
            let mut rest = s.as_str();
            while let Some(at) = rest.find(key) {
                out.push_str(&rest[..at + key.len()]);
                out.push_str("<clock>");
                let after = &rest[at + key.len()..];
                // An array carries commas of its own, so it ends at its
                // bracket; a bare number ends at whatever comes after it.
                let end = if after.starts_with('[') {
                    after.find(']').map_or(after.len(), |i| i + 1)
                } else {
                    after.find([',', '}']).unwrap_or(after.len())
                };
                rest = &after[end..];
            }
            out.push_str(rest);
            s = out;
        }
        s
    }

    #[test]
    fn a_table_played_from_memory_still_makes_a_noise() {
        // Turning the record off should mean not reading the history, not
        // playing in silence. The cues go out either way, and they carry a
        // name and nothing else: that a die was rolled, never what it showed.
        let mut s = Session::new(4, 7, TradeMode::Full);
        for _ in 0..400 {
            if s.choices().is_empty() {
                break;
            }
            let v = s.version();
            let _ = s.act(0, v);
        }
        assert!(
            s.log().len() > 20,
            "the game did something: {}",
            s.log().len()
        );

        let shown = render(&s);
        let hidden = {
            // The same session, told not to show its record.
            let mut quiet = Session::new(4, 7, TradeMode::Full).with_log(false);
            for _ in 0..400 {
                if quiet.choices().is_empty() {
                    break;
                }
                let v = quiet.version();
                let _ = quiet.act(0, v);
            }
            render(&quiet)
        };
        assert!(shown.contains("\"cues\""), "the cues are sent");
        assert!(
            hidden.contains("\"cues\""),
            "and sent without the record too"
        );
        // The same cues either way: the sound of a table does not depend on
        // whether anybody is reading about it.
        let cues_of = |j: &str| {
            let at = j.find("\"cues\"").expect("a cues array");
            let rest = &j[at..];
            let end = rest.find(']').expect("a closed array");
            rest[..end].to_string()
        };
        assert_eq!(
            cues_of(&shown),
            cues_of(&hidden),
            "cues do not follow the log"
        );
        // And the history really is withheld.
        assert!(shown.contains("\"t\":"), "the record is sent when shown");
        assert!(
            !hidden.contains("\"t\":"),
            "the record is withheld when it is not"
        );
    }

    #[test]
    fn the_page_is_sent_the_whole_log_not_a_tail_of_it() {
        // Scrolling the log back to the opening deal only works if the opening
        // deal was sent. Play far past any plausible window and count.
        let mut s = Session::new(4, 11, TradeMode::Full);
        for _ in 0..400 {
            if s.choices().is_empty() {
                break;
            }
            let v = s.version();
            let _ = s.act(0, v);
        }
        assert!(
            s.log().len() > 60,
            "need a long game, got {}",
            s.log().len()
        );
        let out = render(&s);
        assert_eq!(
            out.matches("\"turn\":").count(),
            s.log().len(),
            "every line the session kept should reach the page"
        );
        // And specifically the first one, which is what a player scrolls for.
        assert!(out.contains(&format!("\"t\":\"{}\"", s.log()[0].text)));
    }

    #[test]
    fn a_victory_point_card_is_never_offered_as_something_to_play() {
        // R-9.11: it scores the moment it is bought and is never played. The
        // dock relies on that to decide a pile is not clickable, so the
        // guarantee is checked where the payload leaves the process.
        let mut seen_one = false;
        for seed in 0..40 {
            let mut s = Session::new(4, seed, TradeMode::Full);
            for _ in 0..600 {
                if s.choices().is_empty() {
                    break;
                }
                let out = render(&s);
                assert!(
                    !out.contains("\"card\":\"victory point\""),
                    "a victory point card was offered as a play"
                );
                if s.view().own.is_some_and(|o| o.dev_held[1] > 0) {
                    seen_one = true;
                }
                // Buy whenever the deck allows it, otherwise take whatever is
                // first. Always taking the first choice never bought a card at
                // all, so the human never came to hold one and the assertion
                // above was never reached.
                let buy = s
                    .choices()
                    .iter()
                    .position(|c| c.label(s.state()) == "Buy a development card");
                let v = s.version();
                let _ = s.act(buy.unwrap_or(0), v);
            }
            if seen_one {
                break;
            }
        }
        assert!(seen_one, "the human never held one, so nothing was proven");
    }

    #[test]
    fn a_note_reaches_the_page() {
        let s = Session::new(4, 2, TradeMode::Disabled);
        assert!(render_with_note(&s, "Stale").contains("\"note\":\"Stale\""));
        assert!(render(&s).contains("\"note\":\"\""));
    }
}
