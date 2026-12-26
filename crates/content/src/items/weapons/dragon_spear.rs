use drago_macros::item;

/// With the spells of the dragon, which leave no choice.
#[item(
    key = "dragon_spear",
    name = "Lancia del drago",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 30.0, 1.1).reaching(3.0),
    damage = 0.25,
    spells = [[Claw], [Scales], [FireBreath]],
)]
pub struct DragonSpear {}

#[item(
    key = "dragon_spear_2",
    tier = 2,
    like = DragonSpear,
    attack = melee(Physical, 36.0, 1.1).reaching(3.0),
    damage = 0.33
)]
pub struct DragonSpear2 {}

#[item(
    key = "dragon_spear_3",
    tier = 3,
    like = DragonSpear,
    attack = melee(Physical, 43.0, 1.1).reaching(3.0),
    damage = 0.42
)]
pub struct DragonSpear3 {}
