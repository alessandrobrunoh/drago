use drago_macros::item;

#[item(
    key = "nailer",
    name = "Sputachiodi",
    tier = 1,
    slot = Weapon,
    attack = arrows(50.0, 1.5, 8.0),
    spells = [
        [Quarrel, BarbedQuarrel, DoubleLatch],
        [Recoil, Snare, FlareBolt, Pavise, HotOil],
        [NailStorm],
    ],
    recipe = [(Ore, 9), (Wood, 3)],
)]
pub struct Nailer {}

#[item(
    key = "nailer_2",
    tier = 2,
    like = Nailer,
    attack = arrows(62.0, 1.5, 8.0),
    damage = 0.08
)]
pub struct Nailer2 {}

#[item(
    key = "nailer_3",
    tier = 3,
    like = Nailer,
    attack = arrows(74.0, 1.5, 8.0),
    damage = 0.17
)]
pub struct Nailer3 {}
