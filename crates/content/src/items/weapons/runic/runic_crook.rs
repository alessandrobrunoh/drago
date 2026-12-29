use drago_macros::item;

#[item(
    key = "runic_crook",
    name = "Pastorale",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicStaves,
    attack = melee(Magic, 34.0, 1.1).reaching(7.0),
    spells = [[RunicOrb, RunicSpark], [RunicLeap, RunicCircle, RunicBarrier, RunicHalo], [RunicGrip]],
)]
pub struct RunicCrook {}
