use drago_macros::item;

#[item(
    key = "icicle",
    name = "Stalattite",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(34.0, 1.3, 7.0, Frost),
    spells = [
        [IceShard, Rime, Snowball],
        [IceSheet, WinterBreath, IceCocoon, Shatter, Snowfall],
        [Spire],
    ],
    recipe = [(Ore, 4), (Stone, 7)],
)]
pub struct Icicle {}
