use drago_macros::spell;

#[spell(
    key = "ray",
    name = "Raggio",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Direction,
    look = Light,
    steps = [hit(line(7.0, 1.0), &[damage(55.0), heal(14.0)])],
)]
pub struct Ray {}
