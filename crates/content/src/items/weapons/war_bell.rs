use drago_macros::item;

#[item(
    key = "war_bell",
    name = "Campana di guerra",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 28.0, 1.1),
    health = 60.0,
    magic_defence = 6.0,
    threat = 0.2,
    spells = [
        [HeavyBlow, Shockwave, Dent],
        [Chain, Stomp, BrokenGround, IronVoice, Rebound],
        [Toll],
    ],
    recipe = [(Ore, 10), (Wood, 2)],
)]
pub struct WarBell {}
