use drago_macros::item;

/// Little damage and a lot of control: it is worth what the others do with it.
#[item(
    key = "mace",
    name = "Mazza",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 31.0, 1.2),
    health = 60.0,
    physical_defence = 6.0,
    threat = 0.2,
    spells = [
        [HeavyBlow, Shockwave, Dent],
        [Chain, Stomp, BrokenGround, IronVoice, Rebound],
        [Earthquake],
    ],
    recipe = [(Ore, 9), (Wood, 3)],
)]
pub struct Mace {}

#[item(
    key = "mace_2",
    tier = 2,
    like = Mace,
    attack = melee(Physical, 38.0, 1.2),
    health = 90.0,
    physical_defence = 9.0
)]
pub struct Mace2 {}

#[item(
    key = "mace_3",
    tier = 3,
    like = Mace,
    attack = melee(Physical, 46.0, 1.2),
    health = 130.0,
    physical_defence = 13.0
)]
pub struct Mace3 {}
