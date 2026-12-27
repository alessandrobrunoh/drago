use drago_macros::buff;

/// Waiting for the blow.
#[buff(
    key = "countering",
    name = "Controtempo",
    duration = 1.0,
    parries = 0.6
)]
pub struct Countering {}
