use drago_macros::item;

#[item(
    key = "harpoon",
    name = "Arpione",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 36.0, 1.2).reaching(3.0),
    spells = [
        [SpearTip, ShaftSweep, DoubleTip],
        [Vault, Picket, Javelin, SpearRing, Skewer],
        [BigCatch],
    ],
    recipe = [(Wood, 6), (Ore, 6)],
)]
pub struct Harpoon {}
