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

#[item(
    key = "log_axe_2",
    tier = 2,
    like = LogAxe,
    attack = melee(Physical, 59.0, 1.25),
    damage = 0.08
)]
pub struct LogAxe2 {}

#[item(
    key = "log_axe_3",
    tier = 3,
    like = LogAxe,
    attack = melee(Physical, 71.0, 1.25),
    damage = 0.17
)]
pub struct LogAxe3 {}
