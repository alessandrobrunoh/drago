use drago_macros::item;

/// For who heals the others. Alone it still has `Light` and its own healing.
#[item(
    key = "holy_staff",
    name = "Bastone sacro",
    weight = 4.0,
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
