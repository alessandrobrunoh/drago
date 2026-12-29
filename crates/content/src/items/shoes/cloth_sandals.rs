use drago_macros::item;

#[item(
    key = "cloth_sandals",
    name = "Sandali di stoffa",
    weight = 1.0,
    tier = 1,
    slot = Shoes,
    health = 25.0,
    mana = 30.0,
    healing = 0.04,
    physical_defence = 2.0,
    magic_defence = 6.0,
    speed = 0.05,
    spells = [LightStep, Tailwind, Gust],
    recipe = [(Wood, 5), (Stone, 1)],
)]
pub struct ClothSandals {}
