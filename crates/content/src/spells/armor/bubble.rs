use drago_macros::spell;

/// It stays where it was opened, whoever leaves it.
#[spell(
    key = "bubble",
    name = "Bolla protettiva",
    cooldown = 35.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Light,
    anchored = true,
    area_duration = 6.0,
    steps = repeat::<12>(0.5, circle(5.0), &[grant(Sheltered)]),
)]
pub struct Bubble {}
