use drago_macros::spell;

#[spell(
    key = "hot_oil",
    name = "Olio bollente",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Fire,
    steps = [hit(cone(4.0, 70.0), &[damage(35.0), inflict(Hampered), inflict(Burning)])],
)]
pub struct HotOil {}
