use drago_macros::spell;

#[spell(
    key = "caltrops",
    name = "Chiodi sparsi",
    cooldown = 22.0,
    cast_time = INSTANT,
    mana = 25.0,
    school = Physical,
    targeting = Ground,
    range = 6.0,
    look = Stone,
    steps = repeat::<10>(0.5, circle(2.5), &[damage(13.0), inflict(Hampered.lasting(1.0))]),
)]
pub struct Caltrops {}
