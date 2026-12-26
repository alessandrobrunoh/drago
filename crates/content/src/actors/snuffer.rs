use drago_macros::enemy;

/// Goes from brazier to brazier to put them out, and hardly cares for the rest.
#[enemy(
    key = "snuffer",
    name = "Spegnitore",
    health = 240.0,
    mana = 80.0,
    mana_regen = 3.0,
    damage = 0.6,
    magic_defence = 20.0,
    speed = 3.4,
    attack = melee(Physical, 12.0, 1.2),
    spells = [Curse],
)]
pub struct Snuffer {}
