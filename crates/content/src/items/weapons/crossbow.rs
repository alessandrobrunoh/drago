use drago_macros::item;

#[item(
    key = "crossbow",
    name = "Balestra",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = arrows(50.0, 1.5, 8.0),
    spells = [
        [Quarrel, BarbedQuarrel, DoubleLatch],
        [Recoil, Snare, FlareBolt, Pavise, HotOil],
        [SiegeQuarrel],
    ],
    recipe = [(Wood, 8), (Ore, 4)],
)]
pub struct Crossbow {}
