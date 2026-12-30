//! Big battles between players that the computer plays: the field, the armies,
//! their callers and the head of each fighter. It draws nothing, so the example
//! `clash`, the numbers and the browser fight the same battle.

pub mod army;
pub mod battle;
mod brain;
pub mod caller;
pub mod field;
pub mod headless;
/// It measures time, which the browser does not give to the rules.
#[cfg(not(target_arch = "wasm32"))]
pub mod numbers;
pub mod roster;
pub mod spells;
pub mod tally;

pub use battle::Clash;
