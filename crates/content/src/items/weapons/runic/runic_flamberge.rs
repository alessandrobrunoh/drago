use drago_macros::item;

/// It took the place of the maces: who wears plate keeps the enemies on itself.
#[item(
    key = "runic_flamberge",
    name = "Flamberga",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    category = RunicSabres,
    attack = melee(Physical, 39.0, 1.0).reaching(3.0),
    threat = 0.2,
    spells = [[RunicSlice, RunicThrust], [RunicFlank, RunicFury, RunicWave, RunicOverhead], [RunicTidalPull]],
    recipe = [(Ore, 10), (Wood, 2)],
)]
pub struct RunicFlamberge {}
