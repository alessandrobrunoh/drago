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
