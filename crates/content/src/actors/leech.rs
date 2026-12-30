use drago_macros::enemy;

/// Pulls people to its mouth and gets its health back from theirs. Its tongue
/// can be dodged, and who walks away stops the meal.
#[enemy(
    key = "leech",
    name = "Sanguisuga",
    health = 350.0,
    mana = 80.0,
    mana_regen = 3.0,
    damage = 0.5,
    healing = 0.7,
    magic_defence = 20.0,
    speed = 2.7,
    attack = melee(Physical, 22.0, 1.4),
    spells = [Drain, Grasp],
    gold = between(5, 10),
    fame = 150,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct Leech {}
