use drago_macros::enemy;

/// Hurts from far away and falls quickly.
#[enemy(
    key = "archer",
    name = "Arciere scheletro",
    health = 420.0,
    mana = 80.0,
    mana_regen = 2.0,
    damage = 0.75,
    speed = 3.0,
    attack = arrows(40.0, 1.2, 8.0),
    spells = [QuickHand, TripleArrow, Arrow],
)]
pub struct Archer {}
