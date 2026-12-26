use drago_macros::item;

#[item(
    key = "wheel_axe",
    name = "Ascia a ruota",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 39.0, 1.0),
    spells = [
        [Splinter, Notch, Stump],
        [RollingLog, Sap, Bark, LowCut, WoodFever],
        [Millstone],
    ],
    recipe = [(Ore, 8), (Wood, 4)],
)]
pub struct WheelAxe {}

#[item(
    key = "wheel_axe_2",
    tier = 2,
    like = WheelAxe,
    attack = melee(Physical, 48.0, 1.0),
    damage = 0.08
)]
pub struct WheelAxe2 {}

#[item(
    key = "wheel_axe_3",
    tier = 3,
    like = WheelAxe,
    attack = melee(Physical, 57.0, 1.0),
    damage = 0.17
)]
pub struct WheelAxe3 {}
