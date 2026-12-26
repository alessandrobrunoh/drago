use drago_macros::spell;

#[spell(
    key = "millstone",
    name = "Macina",
    cooldown = 40.0,
    cast_time = INSTANT,
    channel = 3.0,
    walk = Free,
    mana = 50.0,
    school = Physical,
    targeting = Caster,
    look = Slash,
    steps = repeat::<6>(0.5, circle(3.0), &[damage(100.0)]),
)]
pub struct Millstone {}
