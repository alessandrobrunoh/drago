use drago_macros::debuff;

#[debuff(key = "taunted", name = "Provocato", duration = 3.0, taunt = true)]
pub struct Taunted {}
