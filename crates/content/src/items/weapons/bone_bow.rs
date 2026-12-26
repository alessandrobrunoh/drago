use drago_macros::item;

#[item(
    key = "bone_bow",
    name = "Arco d'osso",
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

#[item(
    key = "bone_bow_2",
    tier = 2,
    like = BoneBow,
    attack = arrows(41.0, 1.0, 8.0),
    damage = 0.08
)]
pub struct BoneBow2 {}

#[item(
    key = "bone_bow_3",
    tier = 3,
    like = BoneBow,
    attack = arrows(49.0, 1.0, 8.0),
    damage = 0.17
)]
pub struct BoneBow3 {}
