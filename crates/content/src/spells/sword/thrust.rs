use drago_macros::spell;

#[spell(
    key = "thrust",
    name = "Affondo",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(55.0), inflict(Wounded)])],
)]
pub struct Thrust {}
