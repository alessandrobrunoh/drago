use drago_macros::buff;

#[buff(
    key = "feverish",
    name = "Febbre",
    duration = 6.0,
    dealt = 0.3,
    taken = 0.15
)]
pub struct Feverish {}
