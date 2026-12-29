use drago_macros::item;

#[item(
    key = "runic_recurve",
    name = "Arco ricurvo",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicBows,
    attack = arrows(34.0, 1.0, 8.0),
    penetration = 0.1,
    spells = [[RunicArrow, RunicRunningShot], [RunicBackflip, RunicFan, RunicExplosiveArrows, RunicTrap], [RunicDragonArrow]],
    recipe = [(Wood, 10)],
)]
pub struct RunicRecurve {}
