use drago_macros::spell;

#[spell(
    key = "broken_lantern",
    name = "Lanterna rotta",
    cooldown = 36.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Magic,
    targeting = Ground,
    range = 8.0,
    look = Fire,
    steps = repeat::<2>(0.9, circle(2.5), &[damage(300.0)]),
)]
pub struct BrokenLantern {}
