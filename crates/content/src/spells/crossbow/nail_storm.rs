use drago_macros::spell;

#[spell(
    key = "nail_storm",
    name = "Raffica di chiodi",
    cooldown = 32.0,
    cast_time = NORMAL,
    channel = 2.4,
    walk = Slowed(0.6),
    mana = 50.0,
    school = Physical,
    targeting = Direction,
    look = Arrow,
    steps = repeat::<12>(0.2, cone(6.0, 48.0), &[damage(48.0)]),
)]
pub struct NailStorm {}
