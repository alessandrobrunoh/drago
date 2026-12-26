use drago_macros::spell;

#[spell(
    key = "rolling_log",
    name = "Tronco",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    steps = [hit(line(6.0, 2.0), &[damage(125.0), push(2.5)])],
)]
pub struct RollingLog {}
