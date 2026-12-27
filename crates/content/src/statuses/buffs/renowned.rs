use drago_macros::buff;

// What is used.

/// An hour of play.
#[buff(
    key = "renowned",
    name = "Fama dell'eroe",
    duration = 3600.0,
    fame = 0.5,
    cleansable = false,
    persist_death = true
)]
pub struct Renowned {}
