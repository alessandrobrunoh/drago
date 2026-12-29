use drago_macros::enemy;

/// Sword in hand: it hurts, and has little to defend itself with.
#[enemy(
    key = "masked_blade",
    name = "Maschera con la spada",
    health = 570.0,
    mana = 100.0,
    mana_regen = 2.5,
    damage = 0.45,
    physical_defence = 15.0,
    magic_defence = 10.0,
    speed = 3.7,
    attack = melee(Physical, 22.0, 1.0),
    spells = [FuriousBlade, Cleave, Adrenaline, Thrust],
    gold = between(8, 14),
    fame = 250,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct MaskedBlade {}
