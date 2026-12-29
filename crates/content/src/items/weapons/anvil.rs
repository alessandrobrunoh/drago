use drago_macros::item;

#[item(
    key = "anvil",
    name = "Incudine",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 38.0, 1.4),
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
