use drago_macros::item;

#[item(
    key = "bellows",
    name = "Mantice",
    tier = 1,
    slot = Weapon,
    attack = arrows(50.0, 1.5, 8.0),
    spells = [
        [Quarrel, BarbedQuarrel, DoubleLatch],
        [Recoil, Snare, FlareBolt, Pavise, HotOil],
        [ForgeGust],
    ],
    recipe = [(Wood, 6), (Ore, 6)],
)]
pub struct Bellows {}

#[item(
    key = "bellows_2",
    tier = 2,
    like = Bellows,
    attack = arrows(62.0, 1.5, 8.0),
    damage = 0.08
)]
pub struct Bellows2 {}

#[item(
    key = "bellows_3",
    tier = 3,
    like = Bellows,
    attack = arrows(74.0, 1.5, 8.0),
    damage = 0.17
)]
pub struct Bellows3 {}
