use drago_macros::spell;

#[spell(
    key = "dazzle",
    name = "Abbaglio",
    cooldown = 14.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Magic,
    targeting = Direction,
    look = Light,
    steps = [hit(cone(4.5, 70.0), &[damage(65.0), inflict(Blinded)])],
)]
pub struct Dazzle {}
