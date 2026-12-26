use drago_macros::spell;

#[spell(
    key = "vine_whip",
    name = "Frusta di liana",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Direction,
    look = Leaf,
    steps = [hit(line(5.0, 1.2), &[damage(72.0)])],
)]
pub struct VineWhip {}
