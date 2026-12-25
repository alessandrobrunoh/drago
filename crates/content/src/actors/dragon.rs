use drago_macros::enemy;

/// Spells of its first half of health. The rest of the fight is in the rules.
#[enemy(
    key = "dragon",
    name = "Vharok, il Drago di Cenere",
    health = 8000.0,
    power = 1.2,
    speed = 2.5,
    radius = 1.4,
    spells = [FireBreath, TailSweep, Claw],
)]
pub struct Dragon {}
