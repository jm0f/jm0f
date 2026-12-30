//! The port a hosted model implements.
//!
//! A provider is handed a position and some multiple choice questions, and
//! gives back a probability for every option. A decision model answers in that
//! shape natively. A model that writes text will put all of its weight on the
//! option it named, and nothing downstream has to know the difference.

use serde_json::Value;

/// One multiple choice question.
#[derive(Clone, Debug)]
pub struct Question {
    pub name: String,
    pub instructions: String,
    /// A description per option. An option is known by its index here, never by
    /// anything the model writes.
    pub options: Vec<Value>,
}

/// Everything sent for one decision.
#[derive(Clone, Debug)]
pub struct Ask {
    pub state: Value,
    pub questions: Vec<Question>,
}

/// What came back.
#[derive(Clone, Debug)]
pub struct Reply {
    /// Per question, per option.
    pub weights: Vec<Vec<f64>>,
    pub tokens: u64,
}

/// Why nothing usable came back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// This decision is lost and the next may be fine: a timeout, an overload.
    Miss(String),
    /// Every later call will fail too, or must not be made: a bad key, a
    /// request the service rejects, the budget reached.
    Stop(String),
}

pub trait Brain: Send + Sync {
    /// `salt` varies the order options are shown in, so that a replayed run
    /// asks the same questions in the same order.
    fn answer(&self, ask: &Ask, salt: u64) -> Result<Reply, Fault>;

    /// Dollars committed so far, including calls whose bill is unknown.
    fn spent(&self) -> f64 {
        0.0
    }
}
