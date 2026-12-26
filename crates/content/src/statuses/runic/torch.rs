use drago_macros::debuff;

#[debuff(
    key = "runic_torch",
    name = "Torcia",
    duration = 4.0,
    school = Magic,
    tick = [damage(20.0)],
    every = 1.0,
    aura_radius = 2.0,
    aura_tick = [damage(20.0)],
    aura_every = 1.0
)]
pub struct RunicTorch {}
