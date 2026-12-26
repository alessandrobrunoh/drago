use drago_macros::spell;

/// The smoke goes with who carries it.
#[spell(
    key = "smoke_screen",
    name = "Fumogeno",
    cooldown = 26.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Dark,
    steps = repeat::<8>(0.5, circle(3.0), &[inflict(Blinded.lasting(0.7))]),
)]
pub struct SmokeScreen {}
