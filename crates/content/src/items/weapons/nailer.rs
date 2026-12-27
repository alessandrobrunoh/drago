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
