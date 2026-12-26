use drago_macros::spell;

/// The cast is the warning, always as long. How often it comes depends on the
/// health of the heart, and is written in the rules.
#[spell(
    key = "heartbeat",
    name = "Battito di fuoco",
    cooldown = 1.0,
    cast_time = 1.4,
    interruptible = false,
    mana = 0.0,
    school = Magic,
    delivery = wave(11.0),
    targeting = Caster,
    range = 12.5,
    look = Fire,
    steps = [hit(Shape::Unit, &[damage(380.0), inflict(Burning)])],
)]
pub struct Heartbeat {}
