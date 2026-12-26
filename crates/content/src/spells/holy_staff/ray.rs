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
    steps = [hit(line(7.0, 1.0), &[damage(24.0), heal(18.0)])],
)]
pub struct Ray {}
