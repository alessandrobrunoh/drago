use drago_macros::enemy;

/// Hurts from far away and falls quickly.
#[enemy(
    key = "archer",
    name = "Arciere scheletro",
    health = 300.0,
    mana = 80.0,
    mana_regen = 2.0,
    damage = 0.5,
    speed = 3.0,
    attack = arrows(22.0, 1.2, 8.0),
    spells = [QuickHand, TripleArrow, Arrow],
    gold = between(5, 10),
    fame = 150,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(FireVial, 4.0), drop(HealingPotion, 3.0)],
)]
pub struct Archer {}
