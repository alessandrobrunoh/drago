use drago_macros::spell;

#[spell(
    key = "sprout",
    name = "Germoglio",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    targeting = Unit(Allied),
    range = 8.0,
    look = Leaf,
    steps = [hit(Shape::Unit, &[heal(24.0)])],
)]
pub struct Sprout {}
