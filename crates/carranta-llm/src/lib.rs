//! Hosted models as players, measured offline and seated live (§9.4).
//!
//! The pieces, in the order a decision passes through them:
//!
//! - [`veil`] removes everything the seat may not know, before anything else
//!   looks at the position.
//! - [`menu`] turns the legal moves into questions with described options, and
//!   turns the answers back into a legal move.
//! - [`brain`] is the port a provider implements, and [`jev`] is the first one.
//! - [`policy`] is the seat: it asks, and plays the house bot's move when no
//!   usable answer comes back.
//! - [`arena`] plays the games and reports them.
//!
//! - [`racer`] is a trained bot that opens by the estimate the questions are
//!   built on, with no model in it.
//! - [`planner`] is a network that judges whole turns, in the search it was
//!   trained for, and [`playouts`] has it play its best plans on first.
//! - [`luck`] says how much of a result was the dice, the steals and the cards.
//! - [`memory`] is what a seat can work out of the others' hidden cards by
//!   remembering what it saw.
//! - [`live`] is the seat the server uses instead of [`policy`]: the server
//!   moves its bots while holding one lock over every table, so there a
//!   question goes out on a thread of its own and nothing waits for it.

pub mod arena;
mod aside;
pub mod brain;
pub mod jev;
pub mod live;
pub mod luck;
pub mod memory;
pub mod menu;
pub mod planner;
pub mod playouts;
pub mod policy;
mod race;
pub mod racer;
mod reach;
pub mod veil;

pub use race::race_opening;
