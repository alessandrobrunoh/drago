use drago_macros::spell;

#[spell(
    key = "regeneration",
    name = "Rigenerazione",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Light,
    steps = [hit(circle(5.0), &[grant(Regenerating)])],
)]
pub struct Regeneration {}
