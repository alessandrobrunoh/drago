use drago_macros::spell;

/// Two seconds in which the cooldowns run five times as fast: a full one takes
/// about ten seconds away from each, itself included.
#[spell(
    key = "concentration",
    name = "Concentrazione",
    cooldown = 45.0,
    cast_time = INSTANT,
    channel = 2.0,
    mana = 0.0,
    targeting = Caster,
    look = Arcane,
    steps = repeat::<8>(0.25, Shape::Unit, &[grant(Focused)]),
)]
pub struct Concentration {}
