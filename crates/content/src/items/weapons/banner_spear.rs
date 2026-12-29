use drago_macros::item;

#[item(
    key = "banner_spear",
    name = "Lancia dell'alfiere",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 32.0, 1.1).reaching(3.0),
    health = 50.0,
    spells = [
        [SpearTip, ShaftSweep, DoubleTip],
        [Vault, Picket, Javelin, SpearRing, Skewer],
        [Standard],
    ],
    recipe = [(Wood, 8), (Ore, 4)],
)]
pub struct BannerSpear {}
