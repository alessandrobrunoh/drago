use drago_macros::spell;

#[spell(
    key = "drip",
    name = "Goccia",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.0,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(38.0), inflict(Bleeding)])],
)]
pub struct Drip {}
