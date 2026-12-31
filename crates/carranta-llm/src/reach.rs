//! What a setup road is likely to reach once everybody has placed.
//!
//! The best open place in a direction is often gone by the time the setup is
//! over: it is the best one for the others too. So the rest of the setup is
//! played out first, and the model is told what is left. Measured on 250
//! boards, this took Jev's openings from 23.4% to 24.9% of games won, where the
//! openings of the field it met are worth 25%.

use carranta_bot::{Heuristic, Policy};
use carranta_core::Action;
use carranta_core::state::{Phase, State};
use carranta_core::topology::{edge_endpoints, edges_at, endpoints_of, iter_vertices, vertex_bit};
use serde_json::{Value, json};

use crate::menu::{spot, spot_pips};

/// Further than this is not within easy reach.
const MORE_ROADS: u8 = 2;

pub(crate) fn setting_up(s: &State) -> bool {
    matches!(
        s.phase,
        Phase::SetupSettlement { .. } | Phase::SetupRoad { .. }
    )
}

/// Let the house bot place for everybody until `done`, or the setup ends.
///
/// The house bot and not a champion: it stands for sensible players in general.
/// Guessing with the very network the opponents play would measure how well the
/// guess fits them, which is a mistake already made once.
pub(crate) fn play_out(s: &mut State, done: impl Fn(&State) -> bool) {
    let mut house = Heuristic::new(1);
    let mut legal = Vec::new();
    while setting_up(s) && !done(s) {
        s.legal_into(&mut legal);
        let a = house.choose(s, &legal);
        if s.apply(a).is_err() {
            return;
        }
    }
}

/// The open places a road leads to, with how many more roads each one needs.
///
/// Walked outward from the road's far end, never through somebody else's
/// building or over a road already laid.
fn beyond(s: &State, me: usize, e: u8) -> Vec<(u8, u8)> {
    let open = s.settlement_spots(me, true);
    let mut seen = s.buildings(me);
    let mut edge = edge_endpoints(e)
        .into_iter()
        .map(vertex_bit)
        .fold(0, |x, y| x | y)
        & !seen;
    let mut found = Vec::new();
    for more in 0..=MORE_ROADS {
        found.extend(iter_vertices(edge & open).map(|v| (v, more)));
        seen |= edge;
        edge = iter_vertices(edge & !s.blocking(me))
            .map(|v| endpoints_of(edges_at(v) & !s.all_roads()))
            .fold(0, |x, y| x | y)
            & !seen;
    }
    found
}

/// The places a setup road is likely to have within reach after the setup, the
/// nearest first and the most productive first among those.
pub(crate) fn after_setup(s: &State, me: usize, e: u8) -> Value {
    let mut next = *s;
    if next.apply(Action::PlaceRoad(e)).is_err() {
        return json!([]);
    }
    play_out(&mut next, |_| false);
    let mut found = beyond(&next, me, e);
    found.sort_by_key(|&(v, more)| (more, std::cmp::Reverse(spot_pips(&next, v)), v));
    found
        .iter()
        .map(|&(v, more)| {
            let mut x = spot(&next, me, v);
            x["more_roads_needed"] = json!(more);
            x
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{Decision, decide};
    use crate::veil::veil;
    use carranta_core::state::TradeMode;

    #[test]
    fn a_setup_road_is_told_what_is_left_and_nothing_else_is() {
        let (mut roads, mut listed) = (0, 0);
        for seed in 0..4 {
            let mut s = State::new(4, seed).with_trade_mode(TradeMode::Full);
            let mut house = Heuristic::new(seed);
            let mut legal = Vec::new();
            for _ in 0..60 {
                s.legal_into(&mut legal);
                let me = s.decider() as usize;
                let road = matches!(s.phase, Phase::SetupRoad { .. });
                if let Decision::Ask(m) = decide(&veil(&s, me), me, &legal) {
                    let q = &m.ask.questions[0];
                    assert_eq!(road, q.instructions.contains("likely_within_reach"));
                    for o in &q.options {
                        let left = o.get("likely_within_reach_after_setup");
                        assert_eq!(road, left.is_some());
                        for p in left.into_iter().flat_map(|l| l.as_array().unwrap()) {
                            // The settlement beside it closes the road's far end.
                            let more = p["more_roads_needed"].as_u64().unwrap();
                            assert!((1..=u64::from(MORE_ROADS)).contains(&more));
                            assert!(p["total_rolls_per_36"].is_u64());
                            listed += 1;
                        }
                    }
                    roads += usize::from(road);
                }
                let a = house.choose(&s, &legal);
                s.apply(a).unwrap();
            }
        }
        assert!(roads > 20 && listed > 20, "{roads} roads, {listed} places");
    }
}
