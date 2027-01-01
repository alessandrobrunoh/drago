use drago_macros::spell;

#[spell(
    key = "rush",
    name = "Corsa",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 10.0,
    targeting = Caster,
    look = Leaf,
    steps = [hit(Shape::Unit, &[grant(Rushing)])],
)]
pub struct Rush {}
