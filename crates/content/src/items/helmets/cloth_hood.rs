use drago_macros::item;

#[item(
    key = "cloth_hood",
    name = "Cappuccio di stoffa",
    tier = 1,
    slot = Helmet,
    health = 40.0,
    mana = 40.0,
    mana_regen = 0.4,
    healing = 0.06,
    physical_defence = 2.0,
    magic_defence = 6.0,
    spells = [Purity, Inspiration, ArcaneShield, KindledMind, LifeThread],
    recipe = [(Wood, 6), (Stone, 1)],
)]
pub struct ClothHood {}

#[item(
    key = "cloth_hood_2",
    tier = 2,
    like = ClothHood,
    health = 55.0,
    mana = 60.0,
    mana_regen = 0.6,
    healing = 0.09,
    physical_defence = 3.0,
    magic_defence = 9.0
)]
pub struct ClothHood2 {}

#[item(
    key = "cloth_hood_3",
    tier = 3,
    like = ClothHood,
    health = 75.0,
    mana = 85.0,
    mana_regen = 0.9,
    healing = 0.13,
    physical_defence = 4.0,
    magic_defence = 13.0
)]
pub struct ClothHood3 {}
