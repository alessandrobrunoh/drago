use drago_macros::item;

#[item(
    key = "plate_armor",
    name = "Corazza di piastre",
    tier = 1,
    slot = Armor,
    health = 230.0,
    physical_defence = 24.0,
    magic_defence = 16.0,
    threat = 0.15,
    spells = [StoneSkin, Spikes, Lodestone, PlateBurst, Bulwark],
    recipe = [(Ore, 12), (Stone, 4)],
)]
pub struct PlateArmor {}

#[item(
    key = "plate_armor_2",
    tier = 2,
    like = PlateArmor,
    health = 320.0,
    physical_defence = 36.0,
    magic_defence = 24.0
)]
pub struct PlateArmor2 {}

#[item(
    key = "plate_armor_3",
    tier = 3,
    like = PlateArmor,
    health = 430.0,
    physical_defence = 50.0,
    magic_defence = 34.0
)]
pub struct PlateArmor3 {}
