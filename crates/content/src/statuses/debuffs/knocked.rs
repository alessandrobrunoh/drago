use drago_macros::debuff;

#[debuff(key = "knocked", name = "Travolto", duration = 1.0, stun = true)]
pub struct Knocked {}
