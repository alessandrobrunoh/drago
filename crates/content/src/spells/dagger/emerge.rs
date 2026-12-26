use drago_macros::spell;

/// The caster is already at the end of the blink when the step runs.
#[spell(
    key = "emerge",
    name = "Comparsa",
    cooldown = 16.0,
    cast_time = INSTANT,
    motion = blink(4.0),
    mana = 30.0,
    school = Physical,
    targeting = Direction,
    look = Dark,
    steps = [hit(circle(1.8), &[damage(130.0)])],
)]
pub struct Emerge {}
