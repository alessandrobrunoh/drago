use drago_macros::item;

#[item(
    key = "harpoon",
    name = "Arpione",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 26.0, 1.2).reaching(3.0),
    spells = [
        [SpearTip, ShaftSweep, DoubleTip],
        [Vault, Picket, Javelin, SpearRing, Skewer],
        [BigCatch],
    ],
    recipe = [(Wood, 6), (Ore, 6)],
)]
pub struct Harpoon {}

#[item(
    key = "harpoon_2",
    tier = 2,
    like = Harpoon,
    attack = melee(Physical, 32.0, 1.2).reaching(3.0),
    damage = 0.08
)]
pub struct Harpoon2 {}

#[item(
    key = "harpoon_3",
    tier = 3,
    like = Harpoon,
    attack = melee(Physical, 38.0, 1.2).reaching(3.0),
    damage = 0.17
)]
pub struct Harpoon3 {}
