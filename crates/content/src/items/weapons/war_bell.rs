use drago_macros::item;

#[item(
    key = "war_bell",
    name = "Campana di guerra",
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

#[item(
    key = "war_bell_2",
    tier = 2,
    like = WarBell,
    attack = melee(Physical, 34.0, 1.1),
    health = 90.0,
    magic_defence = 9.0
)]
pub struct WarBell2 {}

#[item(
    key = "war_bell_3",
    tier = 3,
    like = WarBell,
    attack = melee(Physical, 41.0, 1.1),
    health = 130.0,
    magic_defence = 13.0
)]
pub struct WarBell3 {}
