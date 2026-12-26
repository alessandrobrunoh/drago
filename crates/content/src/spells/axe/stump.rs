use drago_macros::spell;

#[spell(
    key = "stump",
    name = "Ceppo",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Caster,
    look = Slash,
    steps = [hit(circle(2.2), &[damage(60.0)])],
)]
pub struct Stump {}
