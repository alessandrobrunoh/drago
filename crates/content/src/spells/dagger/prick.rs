use drago_macros::spell;

#[spell(
    key = "prick",
    name = "Puntura",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.0,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(36.0)])],
)]
pub struct Prick {}
