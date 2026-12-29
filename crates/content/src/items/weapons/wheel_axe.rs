use drago_macros::item;

#[item(
    key = "wheel_axe",
    name = "Ascia a ruota",
    weight = 7.0,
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
