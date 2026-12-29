use drago_macros::item;

#[item(
    key = "bone_bow",
    name = "Arco d'osso",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = arrows(34.0, 1.0, 8.0),
    spells = [
        [PiercingArrow, TripleArrow, HeavyArrow],
        [SkyArrow, ExplosiveArrows, QuickHand, TetherArrow, HunterStep],
        [RibShot],
    ],
    recipe = [(Wood, 6), (Stone, 4)],
)]
pub struct BoneBow {}
