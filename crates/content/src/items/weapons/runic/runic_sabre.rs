use drago_macros::item;

#[item(
    key = "runic_sabre",
    name = "Spada",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicSabres,
    attack = melee(Physical, 40.0, 1.0).reaching(3.0),
    spells = [
        [RunicStrike, RunicSpin],
        [RunicOverhead, RunicDance],
        [RunicHush],
    ],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct RunicSabre {}
