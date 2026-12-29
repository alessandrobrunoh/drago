use drago_macros::item;

/// The spells of the dragon come first, then those of the other spears. The
/// dragon's chest gives only the scales to craft it.
#[item(
    key = "dragon_spear",
    name = "Lancia del drago",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 33.0, 1.1).reaching(3.0),
    damage = 0.65,
    spells = [
        [Claw, SpearTip, DoubleTip],
        [Scales, Vault, Javelin, SpearRing, Skewer],
        [FireBreath],
    ],
    recipe = [(DragonScale, 5), (Ore, 8), (Wood, 4)],
)]
pub struct DragonSpear {}
