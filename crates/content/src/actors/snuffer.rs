use drago_macros::enemy;

/// Goes from brazier to brazier to put them out, and hardly cares for the rest.
#[enemy(
    key = "snuffer",
    name = "Spegnitore",
    health = 300.0,
    mana = 80.0,
    mana_regen = 3.0,
    damage = 0.5,
    magic_defence = 20.0,
    speed = 3.4,
    attack = melee(Physical, 15.0, 1.2),
    spells = [Curse],
    gold = between(4, 8),
    fame = 100,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct Snuffer {}
