use drago_macros::item;

#[item(
    key = "runic_sabre",
    name = "Sciabola",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    category = RunicSabres,
    attack = melee(Physical, 39.0, 1.0).reaching(3.0),
    penetration = 0.1,
    spells = [[RunicSlice, RunicThrust], [RunicFlank, RunicFury, RunicWave, RunicOverhead], [RunicDance]],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct RunicSabre {}
