use drago_macros::buff;

#[buff(
    key = "nimble",
    name = "Mano veloce",
    duration = 5.0,
    attack_speed = 1.0
)]
pub struct Nimble {}
