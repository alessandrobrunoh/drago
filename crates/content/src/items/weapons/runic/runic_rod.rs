use drago_macros::item;

#[item(
    key = "runic_rod",
    name = "Bastone da mago",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicStaves,
    attack = melee(Magic, 34.0, 1.1).reaching(7.0),
    spells = [
        [RunicOrb, RunicCircle],
        [RunicBarrier, RunicFireArt],
        [RunicMeteor],
    ],
    recipe = [(Wood, 6), (Ore, 4)],
)]
pub struct RunicRod {}
