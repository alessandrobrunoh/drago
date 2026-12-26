use drago_macros::item;

#[item(
    key = "lava_blade",
    name = "Spadone di lava",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 50.0, 1.3),
    spells = [
        [Thrust, Slash, Riposte],
        [Cleave, Whirlwind, Onslaught, CrossedGuard, ThrownBlade],
        [LavaFlow],
    ],
    recipe = [(Ore, 10), (Wood, 2)],
)]
pub struct LavaBlade {}

#[item(
    key = "lava_blade_2",
    tier = 2,
    like = LavaBlade,
    attack = melee(Physical, 62.0, 1.3),
    damage = 0.08
)]
pub struct LavaBlade2 {}

#[item(
    key = "lava_blade_3",
    tier = 3,
    like = LavaBlade,
    attack = melee(Physical, 74.0, 1.3),
    damage = 0.17
)]
pub struct LavaBlade3 {}
