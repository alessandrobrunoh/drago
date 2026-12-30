use drago_macros::spell;

/// Held while walking. The cooldown starts as it is pressed.
#[spell(
    key = "phalanx",
    name = "Falange",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 25.0,
    range = 0.0,
    targeting = Caster,
    look = Slash,
    channel = 5.0,
    walk = Free,
    steps = repeat::<10>(0.5, circle(3.5), &[grant(PhalanxGuard)]),
)]
pub struct Phalanx {}
