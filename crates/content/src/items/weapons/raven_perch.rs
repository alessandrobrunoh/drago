use drago_macros::item;

#[item(
    key = "raven_perch",
    name = "Trespolo dei corvi",
    tier = 1,
    slot = Weapon,
    attack = bolts(25.0, 1.3, 7.0, Dark),
    spells = [
        [BlackEmber, Stain, Leech],
        [EvilEye, Hollow, BlackMist, Theft, ShadeChain],
        [Flock],
    ],
    recipe = [(Ore, 3), (Wood, 9)],
)]
pub struct RavenPerch {}

#[item(
    key = "raven_perch_2",
    tier = 2,
    like = RavenPerch,
    attack = bolts(31.0, 1.3, 7.0, Dark),
    damage = 0.08
)]
pub struct RavenPerch2 {}

#[item(
    key = "raven_perch_3",
    tier = 3,
    like = RavenPerch,
    attack = bolts(38.0, 1.3, 7.0, Dark),
    damage = 0.17
)]
pub struct RavenPerch3 {}
