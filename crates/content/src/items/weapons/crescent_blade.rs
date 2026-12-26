use drago_macros::item;

#[item(
    key = "crescent_blade",
    name = "Lama mezzaluna",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 35.0, 0.9),
    spells = [
        [Thrust, Slash, Riposte],
        [Cleave, Whirlwind, Onslaught, CrossedGuard, ThrownBlade],
        [MoonTide],
    ],
    recipe = [(Ore, 9), (Wood, 2)],
)]
pub struct CrescentBlade {}

#[item(
    key = "crescent_blade_2",
    tier = 2,
    like = CrescentBlade,
    attack = melee(Physical, 43.0, 0.9),
    damage = 0.08
)]
pub struct CrescentBlade2 {}

#[item(
    key = "crescent_blade_3",
    tier = 3,
    like = CrescentBlade,
    attack = melee(Physical, 52.0, 0.9),
    damage = 0.17
)]
pub struct CrescentBlade3 {}
