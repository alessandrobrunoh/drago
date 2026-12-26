use drago_macros::item;

#[item(
    key = "banner_spear",
    name = "Lancia dell'alfiere",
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

#[item(
    key = "banner_spear_2",
    tier = 2,
    like = BannerSpear,
    attack = melee(Physical, 39.0, 1.1).reaching(3.0),
    health = 75.0
)]
pub struct BannerSpear2 {}

#[item(
    key = "banner_spear_3",
    tier = 3,
    like = BannerSpear,
    attack = melee(Physical, 48.0, 1.1).reaching(3.0),
    health = 110.0
)]
pub struct BannerSpear3 {}
