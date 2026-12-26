use drago_macros::enemy;

/// Heals and shields the others, as long as its mana lasts.
#[enemy(
    key = "shaman",
    name = "Sciamano",
    health = 550.0,
    mana = 100.0,
    mana_regen = 3.0,
    damage = 0.75,
    healing = 0.6,
    magic_defence = 25.0,
    speed = 2.8,
    attack = bolts(35.0, 1.3, 6.0, Dark),
    spells = [Heal, HolyShield, Curse],
    gold = between(8, 15),
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0)],
)]
pub struct Shaman {}
