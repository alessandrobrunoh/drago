use drago_macros::spell;

/// The enemies close to the tank hit half as hard.
#[spell(
    key = "daunting_aura",
    name = "Aura opprimente",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 0.0,
    range = 0.0,
    targeting = Caster,
    look = Dark,
    walk = Free,
    toggle = Toggle { mana_per_second: 5.0, every: 0.5, cooldown: 25.0, duration: 6.0 },
    note = "I nemici nell'area infliggono il 50% di danni in meno",
    steps = [hit(circle(3.5), &[inflict(Cowed)])],
)]
pub struct DauntingAura {}
