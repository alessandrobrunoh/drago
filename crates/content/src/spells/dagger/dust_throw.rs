use drago_macros::spell;

#[spell(
    key = "dust_throw",
    name = "Polvere negli occhi",
    cooldown = 16.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    steps = [hit(cone(3.5, 90.0), &[damage(45.0), inflict(Silenced.lasting(1.5))])],
)]
pub struct DustThrow {}
