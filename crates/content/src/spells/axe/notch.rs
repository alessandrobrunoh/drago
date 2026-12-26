use drago_macros::spell;

#[spell(
    key = "notch",
    name = "Tacca",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(36.0), inflict(Pierced)])],
)]
pub struct Notch {}
