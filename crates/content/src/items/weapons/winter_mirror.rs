use drago_macros::item;

#[item(
    key = "winter_mirror",
    name = "Specchio d'inverno",
    tier = 1,
    slot = Weapon,
    attack = bolts(18.0, 1.0, 7.0, Frost),
    spells = [
        [IceShard, Rime, Snowball],
        [IceSheet, WinterBreath, IceCocoon, Shatter, Snowfall],
        [Reflection],
    ],
    recipe = [(Ore, 7), (Stone, 4)],
)]
pub struct WinterMirror {}

#[item(
    key = "winter_mirror_2",
    tier = 2,
    like = WinterMirror,
    attack = bolts(22.0, 1.0, 7.0, Frost),
    damage = 0.08
)]
pub struct WinterMirror2 {}

#[item(
    key = "winter_mirror_3",
    tier = 3,
    like = WinterMirror,
    attack = bolts(27.0, 1.0, 7.0, Frost),
    damage = 0.17
)]
pub struct WinterMirror3 {}
