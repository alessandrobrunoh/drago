use drago_macros::spell;

/// The caster is already at the end of the blink when the step runs.
#[spell(
    key = "fire_leap",
    name = "Salto di fiamma",
    cooldown = 16.0,
    cast_time = INSTANT,
    motion = blink(4.5),
    mana = 30.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = [hit(circle(2.0), &[damage(95.0), inflict(Burning)])],
)]
pub struct FireLeap {}
