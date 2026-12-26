use drago_macros::spell;

#[spell(
    key = "wing_beat",
    name = "Colpo d'ala",
    cooldown = 10.0,
    cast_time = 0.35,
    mana = 15.0,
    targeting = Direction,
    look = Stone,
    steps = [hit(cone(4.0, 100.0), &[damage(25.0), inflict(Staggered)])],
)]
pub struct WingBeat {}
