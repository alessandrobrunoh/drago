use drago_macros::debuff;

#[debuff(key = "cursed", name = "Maledetto", duration = 5.0, taken = 0.2)]
pub struct Cursed {}
