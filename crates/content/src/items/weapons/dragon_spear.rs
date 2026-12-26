use drago_macros::item;

/// The spells of the dragon come first, then those of the other spears. The
/// dragon's chest gives only the scales to craft it.
#[item(
    key = "dragon_spear",
    name = "Lancia del drago",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 30.0, 1.1).reaching(3.0),
    damage = 0.45,
    spells = [
        [Claw, SpearTip, DoubleTip],
        [Scales, Vault, Javelin, SpearRing, Skewer],
        [FireBreath],
    ],
    recipe = [(DragonScale, 5), (Ore, 8), (Wood, 4)],
)]
pub struct DragonSpear {}

#[item(
    key = "dragon_spear_2",
    tier = 2,
    like = DragonSpear,
    attack = melee(Physical, 36.0, 1.1).reaching(3.0),
    damage = 0.55
)]
pub struct DragonSpear2 {}

#[item(
    key = "dragon_spear_3",
    tier = 3,
    like = DragonSpear,
    attack = melee(Physical, 43.0, 1.1).reaching(3.0),
    damage = 0.65
)]
pub struct DragonSpear3 {}
