use drago_macros::item;

/// With the spells of the dragon, which leave no choice. The dragon's chest
/// gives only the scales to craft it.
#[item(
    key = "dragon_spear",
    name = "Lancia del drago",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 33.0, 1.1).reaching(3.0),
    damage = 0.65,
    spells = [[Claw], [Scales], [FireBreath]],
    recipe = [(DragonScale, 5), (Ore, 8), (Wood, 4)],
)]
pub struct DragonSpear {}

#[item(
    key = "dragon_spear_2",
    tier = 2,
    like = DragonSpear,
    attack = melee(Physical, 40.0, 1.1).reaching(3.0),
    damage = 0.78
)]
pub struct DragonSpear2 {}

#[item(
    key = "dragon_spear_3",
    tier = 3,
    like = DragonSpear,
    attack = melee(Physical, 47.0, 1.1).reaching(3.0),
    damage = 0.9
)]
pub struct DragonSpear3 {}
