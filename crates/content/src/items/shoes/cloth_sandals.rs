use drago_macros::item;

#[item(
    key = "cloth_sandals",
    name = "Sandali di stoffa",
    tier = 1,
    slot = Shoes,
    health = 25.0,
    mana = 30.0,
    healing = 0.04,
    physical_defence = 2.0,
    magic_defence = 6.0,
    speed = 0.05,
    spells = [LightStep, Tailwind, Gust, DewTrail, StaticSteps],
    recipe = [(Wood, 5), (Stone, 1)],
)]
pub struct ClothSandals {}

#[item(
    key = "cloth_sandals_2",
    tier = 2,
    like = ClothSandals,
    health = 35.0,
    mana = 45.0,
    healing = 0.06,
    physical_defence = 3.0,
    magic_defence = 9.0,
    speed = 0.06
)]
pub struct ClothSandals2 {}

#[item(
    key = "cloth_sandals_3",
    tier = 3,
    like = ClothSandals,
    health = 50.0,
    mana = 65.0,
    healing = 0.09,
    physical_defence = 4.0,
    magic_defence = 13.0,
    speed = 0.07
)]
pub struct ClothSandals3 {}
