use drago_macros::spell;

#[spell(
    key = "arrow_rain",
    name = "Pioggia di frecce",
    cooldown = 25.0,
    cast_time = NORMAL,
    mana = 40.0,
    school = Physical,
    is_arrow = true,
    targeting = Ground,
    range = 8.0,
    look = Arrow,
    steps = repeat::<6>(0.4, circle(3.0), &[damage(125.0)]),
)]
pub struct ArrowRain {}
