use drago_macros::spell;

#[spell(
    key = "evil_eye",
    name = "Malocchio",
    cooldown = 14.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 8.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(130.0), inflict(Cursed)])],
)]
pub struct EvilEye {}
