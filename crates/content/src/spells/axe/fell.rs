use drago_macros::spell;

#[spell(
    key = "fell",
    name = "Abbattere",
    cooldown = 38.0,
    cast_time = SLOW,
    mana = 50.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    steps = [hit(line(5.5, 1.6), &[damage(360.0), inflict(Stunned.lasting(1.8))])],
)]
pub struct Fell {}
