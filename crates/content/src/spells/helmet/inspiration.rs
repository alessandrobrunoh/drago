use drago_macros::spell;

#[spell(
    key = "inspiration",
    name = "Ispirazione",
    cooldown = 40.0,
    cast_time = INSTANT,
    mana = 0.0,
    targeting = Caster,
    look = Frost,
    max_targets = 10,
    steps = [hit(circle(6.0), &[restore_mana(50.0)])],
)]
pub struct Inspiration {}
