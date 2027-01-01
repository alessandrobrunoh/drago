use drago_macros::buff;

#[buff(
    key = "rushing",
    name = "Corsa",
    duration = 5.0,
    speed = 0.8,
    cooldowns = -0.33
)]
pub struct Rushing {}
