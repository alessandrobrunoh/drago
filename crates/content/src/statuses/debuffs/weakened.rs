use drago_macros::debuff;

#[debuff(
    key = "weakened",
    name = "Indebolito",
    duration = 2.5,
    dealt = -0.15,
    speed = -0.25,
)]
pub struct Weakened {}
