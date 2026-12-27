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
