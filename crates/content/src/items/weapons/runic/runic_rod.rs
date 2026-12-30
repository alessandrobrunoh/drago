use drago_macros::item;

#[item(
    key = "runic_rod",
    name = "Verga",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicStaves,
    attack = melee(Magic, 34.0, 1.1).reaching(7.0),
    spells = [[RunicOrb, RunicSpark], [RunicLeap, RunicCircle, RunicBarrier, RunicHalo], [RunicCataclysm]],
    recipe = [(Ore, 4), (Wood, 7)],
)]
pub struct RunicRod {}
