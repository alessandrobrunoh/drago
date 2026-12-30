use drago_macros::spell;

/// Placed where the caster stands, and left there.
#[spell(
    key = "hallowed_ground",
    name = "Terreno consacrato",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 25.0,
    range = 0.0,
    targeting = Caster,
    anchored = true,
    look = Light,
    area_duration = 6.0,
    steps = repeat::<12>(0.5, circle(3.5), &[grant(Consecrated)]),
)]
pub struct HallowedGround {}
