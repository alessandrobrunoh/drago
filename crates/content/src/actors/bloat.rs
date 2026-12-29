use drago_macros::enemy;

/// Slow, and full of burning bile. When it is about to die it swells and bursts:
/// see `dungeons/dead_dragon.rs` in the rules. One either kills it before the
/// end, or goes away in time.
#[enemy(
    key = "bloat",
    name = "Vescica ardente",
    health = 430.0,
    mana = 80.0,
    mana_regen = 3.0,
    damage = 0.55,
    physical_defence = 20.0,
    speed = 1.8,
    attack = melee(Physical, 20.0, 1.6),
    radius = 0.5,
    spells = [Bile],
    gold = between(5, 10),
    fame = 150,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct Bloat {}
