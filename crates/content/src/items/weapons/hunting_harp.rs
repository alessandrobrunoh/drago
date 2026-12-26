use drago_macros::item;

#[item(
    key = "hunting_harp",
    name = "Arpa da caccia",
    tier = 1,
    slot = Weapon,
    attack = arrows(34.0, 1.0, 8.0),
    spells = [
        [PiercingArrow, TripleArrow, HeavyArrow],
        [SkyArrow, ExplosiveArrows, QuickHand, TetherArrow, HunterStep],
        [Chord],
    ],
    recipe = [(Wood, 7), (Ore, 3)],
)]
pub struct HuntingHarp {}

#[item(
    key = "hunting_harp_2",
    tier = 2,
    like = HuntingHarp,
    attack = arrows(41.0, 1.0, 8.0),
    damage = 0.08
)]
pub struct HuntingHarp2 {}

#[item(
    key = "hunting_harp_3",
    tier = 3,
    like = HuntingHarp,
    attack = arrows(49.0, 1.0, 8.0),
    damage = 0.17
)]
pub struct HuntingHarp3 {}
