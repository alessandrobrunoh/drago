use drago_macros::item;

#[item(
    key = "raven_perch",
    name = "Trespolo dei corvi",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(35.0, 1.3, 7.0, Dark),
    spells = [
        [BlackEmber, Stain, Leech],
        [EvilEye, Hollow, BlackMist, Theft, ShadeChain],
        [Flock],
    ],
    recipe = [(Ore, 3), (Wood, 9)],
)]
pub struct RavenPerch {}
