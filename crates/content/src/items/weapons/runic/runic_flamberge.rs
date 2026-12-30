use drago_macros::item;

#[item(
    key = "runic_flamberge",
    name = "Flamberga",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    category = RunicSabres,
    attack = melee(Physical, 39.0, 1.0).reaching(3.0),
    spells = [[RunicSlice, RunicThrust], [RunicFlank, RunicFury, RunicWave, RunicOverhead], [RunicTidalPull]],
    recipe = [(Ore, 10), (Wood, 2)],
)]
pub struct RunicFlamberge {}
