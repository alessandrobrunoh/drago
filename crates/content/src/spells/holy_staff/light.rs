use drago_macros::spell;

#[spell(
    key = "light",
    name = "Luce",
    cooldown = RHYTHM,
    cast_time = QUICK,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Light,
    steps = [hit(Shape::Unit, &[damage(46.0)])],
)]
pub struct Light {}
