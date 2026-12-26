use drago_macros::spell;

#[spell(
    key = "wing_beat",
    name = "Colpo d'ala",
    cooldown = 10.0,
    cast_time = NORMAL,
    mana = 15.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    steps = [hit(cone(4.0, 100.0), &[damage(80.0), inflict(Staggered)])],
)]
pub struct WingBeat {}
