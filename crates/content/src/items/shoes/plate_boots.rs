use drago_macros::item;

#[item(
    key = "plate_boots",
    name = "Scarpe",
    weight = 2.0,
    tier = 1,
    slot = Shoes,
    health = 110.0,
    mana = 20.0,
    damage = 0.01,
    healing = 0.01,
    physical_defence = 4.0,
    magic_defence = 4.0,
    speed = 0.05,
    spells = [Roll, Rush],
    recipe = [(Ore, 3), (Wood, 4)],
)]
pub struct PlateBoots {}
