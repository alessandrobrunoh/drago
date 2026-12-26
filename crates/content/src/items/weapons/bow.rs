use drago_macros::item;

#[item(
    key = "bow",
    name = "Arco",
    tier = 1,
    slot = Weapon,
    attack = arrows(24.0, 1.0, 8.0),
    spells = [
        [PiercingArrow, TripleArrow, HeavyArrow],
        [SkyArrow, ExplosiveArrows, QuickHand, TetherArrow, HunterStep],
        [ArrowRain],
    ],
    recipe = [(Wood, 10)],
)]
pub struct Bow {}

#[item(
    key = "bow_2",
    tier = 2,
    like = Bow,
    attack = arrows(29.0, 1.0, 8.0),
    damage = 0.08
)]
pub struct Bow2 {}

#[item(
    key = "bow_3",
    tier = 3,
    like = Bow,
    attack = arrows(35.0, 1.0, 8.0),
    damage = 0.17
)]
pub struct Bow3 {}
