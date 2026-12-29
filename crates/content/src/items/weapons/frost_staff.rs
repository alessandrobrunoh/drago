use drago_macros::item;

#[item(
    key = "frost_staff",
    name = "Bastone di gelo",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = bolts(28.0, 1.1, 7.0, Frost),
    spells = [
        [IceShard, Rime, Snowball],
        [IceSheet, WinterBreath, IceCocoon, Shatter, Snowfall],
        [Avalanche],
    ],
    recipe = [(Ore, 3), (Wood, 8)],
)]
pub struct FrostStaff {}
