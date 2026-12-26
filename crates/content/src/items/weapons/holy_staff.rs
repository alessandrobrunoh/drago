use drago_macros::item;

/// For who heals the others. Alone it still has `Light` and its own healing.
#[item(
    key = "holy_staff",
    name = "Bastone sacro",
    tier = 1,
    slot = Weapon,
    attack = bolts(25.0, 1.1, 7.0, Light),
    spells = [
        [HolyTouch, Light, Ray],
        [HolyCircle, HolyShield, LightChain, Dazzle, Penance],
        [Miracle],
    ],
    recipe = [(Ore, 3), (Wood, 7)],
)]
pub struct HolyStaff {}

#[item(
    key = "holy_staff_2",
    tier = 2,
    like = HolyStaff,
    attack = bolts(31.0, 1.1, 7.0, Light),
    healing = 0.1
)]
pub struct HolyStaff2 {}

#[item(
    key = "holy_staff_3",
    tier = 3,
    like = HolyStaff,
    attack = bolts(38.0, 1.1, 7.0, Light),
    healing = 0.22
)]
pub struct HolyStaff3 {}
