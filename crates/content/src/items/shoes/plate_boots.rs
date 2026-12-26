use drago_macros::item;

#[item(
    key = "plate_boots",
    name = "Stivali di piastre",
    tier = 1,
    slot = Shoes,
    health = 100.0,
    physical_defence = 12.0,
    magic_defence = 8.0,
    spells = [Sprint, Charge, HeavyStep],
    recipe = [(Ore, 6), (Stone, 2)],
)]
pub struct PlateBoots {}

#[item(
    key = "plate_boots_2",
    tier = 2,
    like = PlateBoots,
    health = 140.0,
    physical_defence = 18.0,
    magic_defence = 12.0
)]
pub struct PlateBoots2 {}

#[item(
    key = "plate_boots_3",
    tier = 3,
    like = PlateBoots,
    health = 190.0,
    physical_defence = 26.0,
    magic_defence = 17.0
)]
pub struct PlateBoots3 {}
