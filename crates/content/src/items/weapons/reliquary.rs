use drago_macros::item;

#[item(
    key = "reliquary",
    name = "Reliquiario",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(28.0, 1.2, 7.0, Light),
    spells = [
        [HolyTouch, Light, Ray],
        [HolyCircle, HolyShield, LightChain, Dazzle, Penance],
        [Vow],
    ],
    recipe = [(Ore, 5), (Stone, 5)],
)]
pub struct Reliquary {}
