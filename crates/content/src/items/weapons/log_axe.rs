use drago_macros::item;

#[item(
    key = "log_axe",
    name = "Ascia dei tronchi",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 48.0, 1.25),
    spells = [
        [Splinter, Notch, Stump],
        [RollingLog, Sap, Bark, LowCut, WoodFever],
        [Fell],
    ],
    recipe = [(Ore, 6), (Wood, 6)],
)]
pub struct LogAxe {}
