use drago_macros::spell;

#[spell(
    key = "whirlwind",
    name = "Turbine",
    cooldown = 25.0,
    cast_time = NORMAL,
    mana = 35.0,
    targeting = Caster,
    look = Slash,
    steps = repeat::<5>(0.4, circle(3.0), &[damage(70.0)]),
)]
pub struct Whirlwind {}
