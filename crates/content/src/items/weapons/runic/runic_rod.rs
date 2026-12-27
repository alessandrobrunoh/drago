use drago_macros::item;

#[item(
    key = "runic_rod",
    name = "Verga runica",
    tier = 1,
    slot = Weapon,
    category = RunicStaves,
    attack = melee(Magic, 34.0, 1.1).reaching(7.0),
    spells = [[RunicOrb, RunicSpark], [RunicLeap, RunicCircle, RunicBarrier, RunicHalo], [RunicCataclysm]],
)]
pub struct RunicRod {}
