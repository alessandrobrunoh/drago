use drago_macros::item;

/// For who lost every weapon: weak, but enough to beat a goblin. It has only one
/// tier and nobody else can ever have it.
#[item(
    key = "wooden_sword",
    name = "Spada di legno",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 34.0, 1.0),
    spells = [
        [Thrust, Slash, Riposte],
        [Cleave, Whirlwind, Onslaught, CrossedGuard, ThrownBlade],
        [FuriousBlade],
    ],
    tradable = false,
    bound = true,
)]
pub struct WoodenSword {}
