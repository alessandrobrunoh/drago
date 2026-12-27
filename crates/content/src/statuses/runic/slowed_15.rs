use drago_macros::debuff;

#[debuff(
    key = "runic_slowed_15",
    name = "Rallentato runico",
    duration = 2.0,
    speed = -0.15
)]
pub struct RunicSlowed15 {}
