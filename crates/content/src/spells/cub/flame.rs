use drago_macros::spell;

/// Half of the dragon's `FireBreath`, and it does not burn.
#[spell(
    key = "flame",
    name = "Fiammata",
    cooldown = 20.0,
    cast_time = SLOW,
    mana = 25.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = repeat::<4>(0.4, cone(6.0, 55.0), &[damage(45.0)]),
)]
pub struct Flame {}
