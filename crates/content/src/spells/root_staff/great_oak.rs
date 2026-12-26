use drago_macros::spell;

#[spell(
    key = "great_oak",
    name = "Quercia",
    cooldown = 38.0,
    cast_time = SLOW,
    mana = 50.0,
    targeting = Ground,
    range = 7.0,
    look = Leaf,
    steps = [hit(circle(3.5), &[inflict(Rooted), heal(135.0)])],
)]
pub struct GreatOak {}
