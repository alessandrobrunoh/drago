use drago_macros::buff;

/// It depends on who wears the helmet, not on who heals well.
#[buff(
    key = "half_shield",
    name = "Scudo vitale",
    duration = 5.0,
    health_shield = 0.5
)]
pub struct HalfShield {}
