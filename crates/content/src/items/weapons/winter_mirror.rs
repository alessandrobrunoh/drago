use drago_macros::item;

#[item(
    key = "winter_mirror",
    name = "Specchio d'inverno",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(25.0, 1.0, 7.0, Frost),
    spells = [
        [IceShard, Rime, Snowball],
        [IceSheet, WinterBreath, IceCocoon, Shatter, Snowfall],
        [Reflection],
    ],
    recipe = [(Ore, 7), (Stone, 4)],
)]
pub struct WinterMirror {}
