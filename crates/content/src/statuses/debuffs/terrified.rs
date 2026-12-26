use drago_macros::debuff;

#[debuff(key = "terrified", name = "Atterrito", duration = 6.0, taken = 0.25)]
pub struct Terrified {}
