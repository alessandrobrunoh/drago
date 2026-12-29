use drago_macros::enemy;

/// Great sword and plate: it goes for whoever comes close to its companions.
#[enemy(
    key = "masked_guard",
    name = "Maschera con lo spadone",
    health = 740.0,
    mana = 100.0,
    mana_regen = 2.5,
    damage = 0.4,
    physical_defence = 30.0,
    magic_defence = 20.0,
    speed = 3.4,
    attack = melee(Physical, 17.0, 1.2),
    spells = [StoneSkin, Stomp, Charge, HeavyBlow],
    gold = between(8, 14),
    fame = 250,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct MaskedGuard {}
