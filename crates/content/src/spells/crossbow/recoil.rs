use drago_macros::spell;

#[spell(
    key = "recoil",
    name = "Rinculo",
    cooldown = 12.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    steps = [hit(cone(4.0, 80.0), &[damage(130.0), push(2.5)])],
)]
pub struct Recoil {}
