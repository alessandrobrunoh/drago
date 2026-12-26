use drago_macros::spell;

#[spell(
    key = "dew_trail",
    name = "Rugiada",
    cooldown = 22.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Frost,
    steps = repeat::<8>(0.5, circle(2.0), &[heal(14.0)]),
)]
pub struct DewTrail {}
