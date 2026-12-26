use drago_macros::spell;

/// The caster and its allies walk through it.
#[spell(
    key = "fire_wall",
    name = "Muro di fuoco",
    cooldown = 18.0,
    cast_time = NORMAL,
    mana = 35.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Fire,
    steps = repeat::<50>(0.1, wall(5.0, 0.6), &[repel(1.0), inflict(Burning)]),
)]
pub struct FireWall {}
