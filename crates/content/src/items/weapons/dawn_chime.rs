use drago_macros::item;

#[item(
    key = "dawn_chime",
    name = "Campanella dell'alba",
    tier = 1,
    slot = Weapon,
    attack = bolts(22.0, 1.0, 7.0, Light),
    spells = [
        [HolyTouch, Light, Ray],
        [HolyCircle, HolyShield, LightChain, Dazzle, Penance],
        [FirstSong],
    ],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct DawnChime {}

#[item(
    key = "dawn_chime_2",
    tier = 2,
    like = DawnChime,
    attack = bolts(28.0, 1.0, 7.0, Light),
    healing = 0.1
)]
pub struct DawnChime2 {}

#[item(
    key = "dawn_chime_3",
    tier = 3,
    like = DawnChime,
    attack = bolts(34.0, 1.0, 7.0, Light),
    healing = 0.22
)]
pub struct DawnChime3 {}
