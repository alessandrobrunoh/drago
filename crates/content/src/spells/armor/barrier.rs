use drago_macros::spell;

#[spell(
    key = "barrier",
    name = "Velo",
    cooldown = 28.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Light,
    max_targets = 10,
    steps = [hit(circle(5.0), &[grant(Warded.shielding(80.0).lasting(5.0))])],
)]
pub struct Barrier {}
