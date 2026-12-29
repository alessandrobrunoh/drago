use drago_macros::item;

#[item(
    key = "bow",
    name = "Arco",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    attack = arrows(34.0, 1.0, 8.0),
    spells = [
        [PiercingArrow, TripleArrow, HeavyArrow],
        [SkyArrow, ExplosiveArrows, QuickHand, TetherArrow, HunterStep],
        [ArrowRain],
    ],
    recipe = [(Wood, 10)],
)]
pub struct Bow {}
