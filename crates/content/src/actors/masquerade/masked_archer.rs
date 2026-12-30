use drago_macros::enemy;

/// It keeps its distance, and falls quickly.
#[enemy(
    key = "masked_archer",
    name = "Maschera con l'arco",
    health = 430.0,
    mana = 100.0,
    mana_regen = 2.5,
    damage = 0.4,
    speed = 3.6,
    attack = arrows(19.0, 1.0, 8.0),
    spells = [SkyArrow, QuickHand, TripleArrow, PiercingArrow],
    gold = between(8, 14),
    fame = 250,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct MaskedArcher {}
