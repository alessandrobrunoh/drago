use drago_macros::spell;

/// It ends when the prey walks away, or when somebody stuns who drinks.
#[spell(
    key = "drain",
    name = "Suzione",
    cooldown = 7.0,
    cast_time = NORMAL,
    channel = 2.0,
    mana = 10.0,
    school = Physical,
    targeting = Direction,
    look = Dark,
    steps = repeat::<5>(0.45, cone(2.6, 70.0), &[damage(50.0), feed(36.0)]),
)]
pub struct Drain {}
