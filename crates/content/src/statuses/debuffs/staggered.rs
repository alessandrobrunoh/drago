use drago_macros::debuff;

#[debuff(key = "staggered", name = "Sbilanciato", duration = 2.5, speed = -0.35)]
pub struct Staggered {}
