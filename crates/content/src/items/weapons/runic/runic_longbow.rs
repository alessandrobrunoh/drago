use drago_macros::item;

#[item(
    key = "runic_longbow",
    name = "Arco lungo",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicBows,
    attack = arrows(34.0, 1.0, 8.0),
    spells = [[RunicArrow, RunicRunningShot], [RunicBackflip, RunicFan, RunicExplosiveArrows, RunicTrap], [RunicSkyRain]],
    recipe = [(Wood, 6), (Stone, 4)],
)]
pub struct RunicLongbow {}
