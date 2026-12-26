use drago_macros::item;

#[item(
    key = "sword",
    name = "Spada",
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

#[item(
    key = "sword_2",
    tier = 2,
    like = Sword,
    attack = melee(Physical, 47.0, 1.0),
    damage = 0.08
)]
pub struct Sword2 {}

#[item(
    key = "sword_3",
    tier = 3,
    like = Sword,
    attack = melee(Physical, 57.0, 1.0),
    damage = 0.17
)]
pub struct Sword3 {}
