use drago_macros::spell;

#[spell(
    key = "snowfall",
    name = "Nevicata",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 30.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Frost,
    steps = repeat::<6>(0.8, circle(3.0), &[damage(10.0), inflict(Chilled.lasting(1.2))]),
)]
pub struct Snowfall {}
