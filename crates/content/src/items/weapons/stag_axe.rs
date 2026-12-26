use drago_macros::item;

#[item(
    key = "stag_axe",
    name = "Ascia del cervo",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 42.0, 1.1),
    spells = [
        [Splinter, Notch, Stump],
        [RollingLog, Sap, Bark, LowCut, WoodFever],
        [StagRush],
    ],
    recipe = [(Ore, 7), (Wood, 5)],
)]
pub struct StagAxe {}

#[item(
    key = "stag_axe_2",
    tier = 2,
    like = StagAxe,
    attack = melee(Physical, 52.0, 1.1),
    damage = 0.08
)]
pub struct StagAxe2 {}

#[item(
    key = "stag_axe_3",
    tier = 3,
    like = StagAxe,
    attack = melee(Physical, 63.0, 1.1),
    damage = 0.17
)]
pub struct StagAxe3 {}
