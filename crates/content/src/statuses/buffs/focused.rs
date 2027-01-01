use drago_macros::buff;

/// It is renewed as long as one stays concentrated, and ends right after.
#[buff(
    key = "focused",
    name = "Concentrato",
    duration = 0.27,
    cooldowns = -0.8,
    cleansable = false
)]
pub struct Focused {}
