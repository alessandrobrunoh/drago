use drago_macros::enemy;

/// It kept the lamp until its eyes were gone. Slow and strong, it only hears:
/// who stands still next to it is safe, in the light as in the dark.
#[enemy(
    key = "keeper",
    name = "Guardiano cieco",
    health = 575.0,
    mana = 80.0,
    mana_regen = 2.0,
    damage = 0.55,
    physical_defence = 25.0,
    speed = 2.7,
    attack = melee(Physical, 30.0, 1.4).reaching(2.3),
    spells = [StunningBlow, Chain, HeavyBlow],
    gold = between(8, 15),
    fame = 250,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct Keeper {}
