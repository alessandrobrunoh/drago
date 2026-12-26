use drago_macros::item;

#[item(
    key = "crossbow",
    name = "Balestra",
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

#[item(
    key = "crossbow_2",
    tier = 2,
    like = Crossbow,
    attack = arrows(62.0, 1.5, 8.0),
    damage = 0.08
)]
pub struct Crossbow2 {}

#[item(
    key = "crossbow_3",
    tier = 3,
    like = Crossbow,
    attack = arrows(74.0, 1.5, 8.0),
    damage = 0.17
)]
pub struct Crossbow3 {}
