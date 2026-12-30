//! Which people may seat a hosted model, and what it may cost (§9.4).
//!
//! Configured entirely from the environment, because that is where a host keeps
//! secrets, and off unless every part of it is there:
//!
//! - `TYPESAFE_API_KEY`: no key, no Jev.
//! - `CARRANTA_JEV_FOR`: the account ids that may seat it, separated by commas,
//!   or `*` for everybody. Empty is nobody: a key alone must not let any
//!   visitor spend its owner's money.
//! - `CARRANTA_JEV_DAILY`: dollars per UTC day, 1.00 unless said otherwise.
//! - `CARRANTA_JEV=off`: the switch, which leaves the rest in place.

use std::path::Path;
use std::sync::Arc;

use carranta_bot::net::Net;
use carranta_bot::policy_net::DeepNetPolicy;
use carranta_llm::jev::{self, Jev};
use carranta_llm::live::{RemoteSeat, Service};
use carranta_llm::menu::PROMPT_VERSION;

/// Shuffled copies of each question, as in the arena that measured it.
const ORDERS: usize = 2;

/// A hosted model this server can put in a chair.
pub struct Model {
    service: Arc<Service>,
    /// `None` is everybody.
    allowed: Option<Vec<String>>,
}

impl Model {
    pub fn new(service: Arc<Service>, allowed: Option<Vec<String>>) -> Self {
        Model { service, allowed }
    }

    /// Read the configuration. `Ok(None)` is off, and an error is a
    /// configuration that says on and cannot be: the server starts without the
    /// model either way, since a typo in one bot's settings is no reason to
    /// close everybody's tables.
    pub fn configured(
        get: impl Fn(&str) -> Option<String>,
        dir: &Path,
    ) -> Result<Option<Self>, String> {
        let said = |name: &str| get(name).map(|v| v.trim().to_string()).unwrap_or_default();
        let key = said("TYPESAFE_API_KEY");
        if key.is_empty() || said("CARRANTA_JEV").eq_ignore_ascii_case("off") {
            return Ok(None);
        }
        if let Some(why) = jev::key_problem(&key) {
            return Err(format!("TYPESAFE_API_KEY cannot be used: {why}"));
        }
        let people: Vec<String> = said("CARRANTA_JEV_FOR")
            .split(',')
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty())
            .collect();
        if people.is_empty() {
            return Err("CARRANTA_JEV_FOR names nobody who may seat it".into());
        }
        let daily = match said("CARRANTA_JEV_DAILY").as_str() {
            "" => 1.0,
            v => v
                .parse::<f64>()
                .ok()
                .filter(|d| d.is_finite() && *d > 0.0)
                .ok_or("CARRANTA_JEV_DAILY is not a number of dollars")?,
        };
        let service = Service::new(daily, Some(dir.join("jev.spend")), move |budget| {
            Arc::new(Jev::new(
                jev::URL,
                &key,
                jev::MODEL,
                ORDERS,
                jev::PRICE,
                budget,
            ))
        });
        let allowed = (!people.iter().any(|p| p == "*")).then_some(people);
        Ok(Some(Model { service, allowed }))
    }

    /// The identity a game file records: the model, and the version of what it
    /// is told, since a changed prompt is a changed player.
    pub fn agent(&self) -> String {
        format!("llm-{}@{PROMPT_VERSION}", jev::MODEL)
    }

    pub fn label(&self) -> String {
        "Jev".to_string()
    }

    pub fn is_for(&self, principal: &str) -> bool {
        match &self.allowed {
            None => !principal.is_empty(),
            Some(ids) => ids.iter().any(|p| p == principal),
        }
    }

    /// A chair for it. `stand_in` is the champion that decides when it cannot,
    /// with the name a reader knows it by; without one the house bot does.
    pub fn seat(&self, seed: u64, stand_in: Option<(&Net, &str)>) -> RemoteSeat {
        let seat = RemoteSeat::new(self.service.clone(), &self.agent(), seed);
        match stand_in {
            Some((net, name)) => {
                seat.with_stand_in(Box::new(DeepNetPolicy::new(net.clone(), seed)), name)
            }
            None => seat,
        }
    }

    /// Dollars spent today, and the most that may be.
    pub fn spending(&self) -> (f64, f64) {
        self.service.spending()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pairs: &[(&str, &str)]) -> Result<Option<Model>, String> {
        let dir = std::env::temp_dir().join("carranta-no-such-directory");
        Model::configured(
            |k| {
                pairs
                    .iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| v.to_string())
            },
            &dir,
        )
    }

    #[test]
    fn a_key_alone_opens_it_to_nobody() {
        assert!(read(&[]).unwrap().is_none());
        assert!(read(&[("CARRANTA_JEV_FOR", "*")]).unwrap().is_none());
        assert!(read(&[("TYPESAFE_API_KEY", "k")]).is_err());
        let m = read(&[("TYPESAFE_API_KEY", "k"), ("CARRANTA_JEV_FOR", " me, you ")])
            .unwrap()
            .unwrap();
        assert!(m.is_for("me") && m.is_for("you") && !m.is_for("them") && !m.is_for(""));
        assert_eq!(m.spending(), (0.0, 1.0));
        let all = read(&[("TYPESAFE_API_KEY", "k"), ("CARRANTA_JEV_FOR", "*")])
            .unwrap()
            .unwrap();
        assert!(all.is_for("anybody") && !all.is_for(""));
    }

    #[test]
    fn the_switch_and_the_mistakes_leave_it_off() {
        let on = [("TYPESAFE_API_KEY", "k"), ("CARRANTA_JEV_FOR", "me")];
        let with = |k, v| read(&[on[0], on[1], (k, v)]);
        assert!(with("CARRANTA_JEV", "off").unwrap().is_none());
        for bad in ["0", "-1", "lots", "NaN", "inf"] {
            assert!(with("CARRANTA_JEV_DAILY", bad).is_err(), "{bad}");
        }
        assert_eq!(
            with("CARRANTA_JEV_DAILY", "2.5")
                .unwrap()
                .unwrap()
                .spending()
                .1,
            2.5
        );
        let said = read(&[("TYPESAFE_API_KEY", "se cret"), on[1]])
            .err()
            .unwrap();
        assert!(!said.contains("cret"), "the key is never repeated");
    }
}
