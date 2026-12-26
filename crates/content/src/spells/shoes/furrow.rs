use drago_macros::spell;

#[spell(
    key = "furrow",
    name = "Solco",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Direction,
    look = Stone,
    // Three seconds on the ground. Each slow lasts a little more than a step.
    steps = repeat::<7>(0.5, line(6.0, 1.5), &[inflict(Hampered.lasting(0.7))]),
)]
pub struct Furrow {}
