use drago_macros::spell;

#[spell(
    key = "pounce",
    name = "Balzo vorace",
    cooldown = 6.0,
    cast_time = HEAVY,
    motion = dash(4.5, 0.3),
    stand = 0.7,
    mana = 10.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [first_touched(&[damage(110.0), inflict(Hampered)])],
)]
pub struct Pounce {}
