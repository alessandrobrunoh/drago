use drago_macros::debuff;

/// For the enemies in the corridor.
#[debuff(key = "arcane_drag", name = "Risacca", duration = 1.2, speed = -0.3)]
pub struct ArcaneDrag {}
