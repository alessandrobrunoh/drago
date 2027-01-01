use drago_macros::item;

/// For who lost every weapon: weak, but enough to beat a goblin. It has only one
/// tier and nobody else can ever have it. It takes no rune.
#[item(
    key = "wooden_sword",
    name = "Spada di legno",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 34.0, 1.0),
    spells = [
        [RunicStrike, RunicSpin],
        [RunicOverhead, RunicDance],
        [RunicHush],
    ],
    tradable = false,
    bound = true,
)]
pub struct WoodenSword {}
