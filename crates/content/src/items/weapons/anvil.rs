use drago_macros::item;

#[item(
    key = "anvil",
    name = "Incudine",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 27.0, 1.4),
    physical_defence = 10.0,
    threat = 0.2,
    spells = [
        [HeavyBlow, Shockwave, Dent],
        [Chain, Stomp, BrokenGround, IronVoice, Rebound],
        [Forging],
    ],
    recipe = [(Ore, 12), (Wood, 3)],
)]
pub struct Anvil {}

#[item(
    key = "anvil_2",
    tier = 2,
    like = Anvil,
    attack = melee(Physical, 33.0, 1.4),
    physical_defence = 15.0
)]
pub struct Anvil2 {}

#[item(
    key = "anvil_3",
    tier = 3,
    like = Anvil,
    attack = melee(Physical, 40.0, 1.4),
    physical_defence = 21.0
)]
pub struct Anvil3 {}
