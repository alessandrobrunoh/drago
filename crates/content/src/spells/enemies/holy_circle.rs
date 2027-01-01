use drago_macros::spell;

#[spell(
    key = "holy_circle",
    name = "Cerchio sacro",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 35.0,
    targeting = Ground,
    range = 7.0,
    look = Light,
    // The blessing comes first, so it works on the first healing too.
    steps = repeat::<6>(1.0, circle(3.0), &[grant(Blessed), heal(30.0)]),
)]
pub struct HolyCircle {}
