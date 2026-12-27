use drago_macros::debuff;

#[debuff(
    key = "runic_weakened",
    name = "Indebolito runico",
    duration = 2.0,
    dealt = -0.15
)]
pub struct RunicWeakened {}
