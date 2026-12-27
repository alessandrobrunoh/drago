use drago_macros::spell;

#[spell(
    key = "purity",
    name = "Purezza",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Light,
    max_targets = 10,
    steps = [hit(circle(6.0), &[cleanse()])],
)]
pub struct Purity {}
