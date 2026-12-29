use drago_macros::item;

#[item(
    key = "lava_blade",
    name = "Spadone di lava",
    weight = 7.0,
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
