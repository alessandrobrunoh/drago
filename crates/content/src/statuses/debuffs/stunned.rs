use drago_macros::debuff;

#[debuff(key = "stunned", name = "Stordito", duration = 1.5, stun = true)]
pub struct Stunned {}
