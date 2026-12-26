use drago_macros::spell;

#[spell(
    key = "lodestone",
    name = "Calamita",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(5.0), &[pull(5.0)])],
)]
pub struct Lodestone {}
