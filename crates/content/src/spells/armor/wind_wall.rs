use drago_macros::spell;

/// A wall that throws back the enemies who touch it, as long as the key is held.
#[spell(
    key = "wind_wall",
    name = "Muro di vento",
    cooldown = 30.0,
    cast_time = INSTANT,
    channel = 4.0,
    held = true,
    walk = Still,
    mana = 35.0,
    targeting = Direction,
    look = Frost,
    steps = ahead(repeat::<40>(0.1, wall(5.0, 0.6), &[repel(2.0)]), 1.5),
)]
pub struct WindWall {}
