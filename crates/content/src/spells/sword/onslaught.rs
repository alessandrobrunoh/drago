use drago_macros::spell;

#[spell(
    key = "onslaught",
    name = "Assalto",
    cooldown = 12.0,
    cast_time = INSTANT,
    motion = dash(4.0, 0.2),
    stand = 0.1,
    mana = 25.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [first_touched(&[damage(125.0), inflict(Wounded)])],
)]
pub struct Onslaught {}
