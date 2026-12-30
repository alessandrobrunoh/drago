use drago_macros::buff;

/// Standing on consecrated ground.
#[buff(
    key = "consecrated",
    name = "Consacrato",
    duration = 0.7,
    physical_defence = 0.5,
    magic_defence = 0.5
)]
pub struct Consecrated {}
