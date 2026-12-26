use drago_macros::spell;

/// Each beat closes it again for a little more than a beat, so it opens as soon
/// as the caster walks away.
#[spell(
    key = "chrysalis",
    name = "Crisalide",
    cooldown = 32.0,
    cast_time = INSTANT,
    channel = 2.5,
    interruptible = false,
    mana = 30.0,
    targeting = Caster,
    look = Leaf,
    steps = repeat::<5>(0.5, Shape::Unit, &[grant(Enclosed), heal(21.0)]),
)]
pub struct Chrysalis {}
