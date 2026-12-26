use drago_macros::spell;

#[spell(
    key = "barrier",
    name = "Barriera",
    cooldown = 28.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Light,
    steps = [hit(circle(5.0), &[grant(Warded.shielding(100.0).lasting(5.0))])],
)]
pub struct Barrier {}
