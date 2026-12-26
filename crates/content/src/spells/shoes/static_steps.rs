use drago_macros::spell;

#[spell(
    key = "static_steps",
    name = "Scintille",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 20.0,
    school = Magic,
    targeting = Caster,
    look = Light,
    steps = repeat::<6>(0.5, circle(1.8), &[damage(13.0)]),
)]
pub struct StaticSteps {}
