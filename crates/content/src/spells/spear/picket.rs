use drago_macros::spell;

#[spell(
    key = "picket",
    name = "Picchetto",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Ground,
    range = 6.0,
    look = Stone,
    steps = [hit(wall(5.0, 1.0), &[damage(105.0), inflict(Rooted)])],
)]
pub struct Picket {}
