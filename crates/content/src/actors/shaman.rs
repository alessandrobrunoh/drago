use drago_macros::enemy;

/// Heals and shields the others, as long as its mana lasts.
#[enemy(
    key = "shaman",
    name = "Sciamano",
    health = 380.0,
    mana = 100.0,
    mana_regen = 3.0,
    damage = 0.5,
    healing = 0.4,
    magic_defence = 25.0,
    speed = 2.8,
    attack = bolts(20.0, 1.3, 6.0, Dark),
    spells = [Heal, HolyShield, Curse],
)]
pub struct Shaman {}
