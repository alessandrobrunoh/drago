use drago_macros::item;

#[item(
    key = "shadow_staff",
    name = "Bastone d'ombra",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(29.0, 1.1, 7.0, Dark),
    spells = [
        [BlackEmber, Stain, Leech],
        [EvilEye, Hollow, BlackMist, Theft, ShadeChain],
        [Eclipse],
    ],
    recipe = [(Ore, 4), (Wood, 7)],
)]
pub struct ShadowStaff {}
