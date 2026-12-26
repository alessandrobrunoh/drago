use drago_macros::debuff;

#[debuff(key = "chilled", name = "Gelato", duration = 3.0, speed = -0.4)]
pub struct Chilled {}
