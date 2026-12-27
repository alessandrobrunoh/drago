use drago_macros::debuff;

#[debuff(
    key = "runic_burning",
    name = "Bruciatura runica",
    duration = 4.0,
    school = Magic,
    tick = [damage(6.0)],
    max_stacks = 3
)]
pub struct RunicBurning {}
