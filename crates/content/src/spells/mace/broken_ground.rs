use drago_macros::spell;

#[spell(
    key = "broken_ground",
    name = "Terra rotta",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 30.0,
    school = Physical,
    targeting = Ground,
    range = 6.0,
    look = Stone,
    // Every beat adds it: 400 for who stays inside.
    threat = 80.0,
    // The slow lasts a little more than a beat.
    steps = repeat::<5>(0.6, circle(2.5), &[damage(30.0), inflict(Hampered.lasting(0.8))]),
)]
pub struct BrokenGround {}
