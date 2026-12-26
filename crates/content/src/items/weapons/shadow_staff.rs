use drago_macros::item;

#[item(
    key = "shadow_staff",
    name = "Bastone d'ombra",
    tier = 1,
    slot = Weapon,
    attack = bolts(21.0, 1.1, 7.0, Dark),
    spells = [
        [BlackEmber, Stain, Leech],
        [EvilEye, Hollow, BlackMist, Theft, ShadeChain],
        [Eclipse],
    ],
    recipe = [(Ore, 4), (Wood, 7)],
)]
pub struct ShadowStaff {}

#[item(
    key = "shadow_staff_2",
    tier = 2,
    like = ShadowStaff,
    attack = bolts(26.0, 1.1, 7.0, Dark),
    damage = 0.08
)]
pub struct ShadowStaff2 {}

#[item(
    key = "shadow_staff_3",
    tier = 3,
    like = ShadowStaff,
    attack = bolts(32.0, 1.1, 7.0, Dark),
    damage = 0.17
)]
pub struct ShadowStaff3 {}
