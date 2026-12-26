use drago_macros::spell;

#[spell(
    key = "splinter",
    name = "Scheggia",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(2.75, 85.0), &[damage(30.0), inflict(Wounded)])],
)]
pub struct Splinter {}
