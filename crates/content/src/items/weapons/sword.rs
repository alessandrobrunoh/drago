use drago_macros::item;

#[item(
    key = "sword",
    name = "Spada",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 39.0, 1.0),
    spells = [
        [Thrust, Slash, Riposte],
        [Cleave, Whirlwind, Onslaught, CrossedGuard, ThrownBlade],
        [FuriousBlade],
    ],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct Sword {}
