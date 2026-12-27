use drago_macros::buff;

#[buff(
    key = "furious",
    name = "Lama furiosa",
    duration = 8.0,
    dealt = 0.5,
    attack_speed = 0.5
)]
pub struct Furious {}
