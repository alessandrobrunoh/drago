use drago_macros::enemy;

/// Eats the dead dragon from the inside, in groups. It leaps from far away and
/// falls after a few blows: who steps aside at the right moment has it at hand.
#[enemy(
    key = "grub",
    name = "Larva di brace",
    health = 215.0,
    mana = 40.0,
    mana_regen = 3.0,
    damage = 0.5,
    speed = 3.6,
    attack = melee(Physical, 21.0, 1.1).reaching(1.5),
    spells = [Pounce],
    gold = between(2, 5),
    fame = 60,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct Grub {}
