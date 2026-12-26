use drago_macros::spell;

/// A tongue that brings its prey to the mouth.
#[spell(
    key = "grasp",
    name = "Lingua vorace",
    cooldown = 9.0,
    cast_time = 0.6,
    mana = 10.0,
    school = Physical,
    delivery = projectile(12.0, 0.6),
    targeting = Direction,
    range = 7.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(80.0), pull(7.0)])],
)]
pub struct Grasp {}
