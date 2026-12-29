use drago_macros::enemy;

/// Resists the most, and slows down who comes close.
#[enemy(
    key = "goblin",
    name = "Goblin",
    health = 400.0,
    mana = 60.0,
    mana_regen = 2.0,
    damage = 0.5,
    physical_defence = 30.0,
    speed = 3.2,
    attack = melee(Physical, 25.0, 1.2),
    spells = [StunningBlow, HeavyBlow, Slash],
    gold = between(4, 8),
    fame = 100,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(MushroomSoup, 3.0), drop(HunterStew, 3.0), drop(FrostBread, 3.0)],
)]
pub struct Goblin {}
