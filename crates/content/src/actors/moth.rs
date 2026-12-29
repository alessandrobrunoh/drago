use drago_macros::enemy;

/// Weak and fast, never alone. It throws itself on who is in the light.
#[enemy(
    key = "moth",
    name = "Falenina",
    health = 150.0,
    mana = 30.0,
    mana_regen = 2.0,
    damage = 0.5,
    speed = 3.9,
    attack = melee(Physical, 14.0, 0.9),
    radius = 0.3,
    spells = [DustPuff],
    gold = between(1, 3),
    fame = 40,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct Moth {}
