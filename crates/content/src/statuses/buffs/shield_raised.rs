use drago_macros::buff;

#[buff(
    key = "shield_raised",
    name = "Muraglia",
    duration = 3.0,
    stops_projectiles = true
)]
pub struct ShieldRaised {}
