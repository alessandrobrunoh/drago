use drago_macros::spell;

#[spell(
    key = "holy_circle",
    name = "Cerchio sacro",
    cooldown = 30.0,
    cast_time = NORMAL,
    targeting = Ground,
    range = 6.0,
    look = Light,
    steps = repeat::<5>(1.0, circle(3.0), &[damage(70.0), heal(60.0)]),
)]
pub struct HolyCircle {}
