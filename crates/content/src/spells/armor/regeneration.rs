use drago_macros::spell;

#[spell(
    key = "regeneration",
    name = "Rigenerazione",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Light,
    steps = repeat::<5>(1.0, Shape::Unit, &[heal(50.0)]),
)]
pub struct Regeneration {}
