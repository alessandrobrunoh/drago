use drago_macros::item;

/// Little damage and a lot of control: it is worth what the others do with it.
#[item(
    key = "mace",
    name = "Mazza",
    weight = 7.0,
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
