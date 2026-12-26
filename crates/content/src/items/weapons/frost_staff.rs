use drago_macros::item;

#[item(
    key = "frost_staff",
    name = "Bastone di gelo",
    tier = 1,
    slot = Weapon,
    attack = bolts(20.0, 1.1, 7.0, Frost),
    spells = [
        [IceShard, Rime, Snowball],
        [IceSheet, WinterBreath, IceCocoon, Shatter, Snowfall],
        [Avalanche],
    ],
    recipe = [(Ore, 3), (Wood, 8)],
)]
pub struct FrostStaff {}

#[item(
    key = "frost_staff_2",
    tier = 2,
    like = FrostStaff,
    attack = bolts(25.0, 1.1, 7.0, Frost),
    damage = 0.08
)]
pub struct FrostStaff2 {}

#[item(
    key = "frost_staff_3",
    tier = 3,
    like = FrostStaff,
    attack = bolts(30.0, 1.1, 7.0, Frost),
    damage = 0.17
)]
pub struct FrostStaff3 {}
