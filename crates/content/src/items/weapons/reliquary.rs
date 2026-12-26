use drago_macros::item;

#[item(
    key = "reliquary",
    name = "Reliquiario",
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

#[item(
    key = "reliquary_2",
    tier = 2,
    like = Reliquary,
    attack = bolts(35.0, 1.2, 7.0, Light),
    healing = 0.1
)]
pub struct Reliquary2 {}

#[item(
    key = "reliquary_3",
    tier = 3,
    like = Reliquary,
    attack = bolts(42.0, 1.2, 7.0, Light),
    healing = 0.22
)]
pub struct Reliquary3 {}
