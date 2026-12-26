use drago_macros::item;

#[item(
    key = "icicle",
    name = "Stalattite",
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

#[item(
    key = "icicle_2",
    tier = 2,
    like = Icicle,
    attack = bolts(42.0, 1.3, 7.0, Frost),
    damage = 0.08
)]
pub struct Icicle2 {}

#[item(
    key = "icicle_3",
    tier = 3,
    like = Icicle,
    attack = bolts(50.0, 1.3, 7.0, Frost),
    damage = 0.17
)]
pub struct Icicle3 {}
