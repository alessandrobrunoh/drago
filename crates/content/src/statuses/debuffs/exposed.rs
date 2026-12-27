use drago_macros::debuff;

#[debuff(key = "exposed", name = "Scoperto", duration = 5.0, taken = 0.2)]
pub struct Exposed {}
