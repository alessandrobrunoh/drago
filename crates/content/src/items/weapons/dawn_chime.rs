use drago_macros::item;

#[item(
    key = "dawn_chime",
    name = "Campanella dell'alba",
    weight = 4.0,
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
