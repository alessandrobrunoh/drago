use drago_macros::spell;

#[spell(
    key = "arrow_rain",
    name = "Pioggia di frecce",
    cooldown = 9.0,
    cast_time = NORMAL,
    mana = 15.0,
    targeting = Ground,
    range = 8.0,
    look = Arrow,
    steps = repeat::<3>(0.5, circle(2.5), &[damage(45.0)]),
)]
pub struct ArrowRain {}
