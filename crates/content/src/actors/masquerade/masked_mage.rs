use drago_macros::enemy;

/// Its circles on the ground move people away from where they want to stay.
#[enemy(
    key = "masked_mage",
    name = "Maschera con il bastone di fuoco",
    health = 430.0,
    mana = 130.0,
    mana_regen = 3.0,
    damage = 0.4,
    magic_defence = 15.0,
    speed = 3.5,
    attack = bolts(17.0, 1.1, 7.0, Fire),
    spells = [Meteor, FireTongue, FirePool, Fireball],
    gold = between(8, 14),
    fame = 250,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct MaskedMage {}
