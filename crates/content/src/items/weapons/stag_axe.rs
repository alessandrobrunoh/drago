use drago_macros::item;

#[item(
    key = "stag_axe",
    name = "Ascia del cervo",
    weight = 7.0,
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
