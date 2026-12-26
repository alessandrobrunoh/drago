use drago_macros::item;

#[item(
    key = "plate_armor",
    name = "Corazza di piastre",
    tier = 1,
    slot = Armor,
    health = 300.0,
    physical_defence = 24.0,
    magic_defence = 16.0,
    spells = [StoneSkin, Spikes, ProtectionCircle],
    recipe = [(Ore, 12), (Stone, 4)],
)]
pub struct PlateArmor {}

#[item(
    key = "plate_armor_2",
    tier = 2,
    like = PlateArmor,
    health = 420.0,
    physical_defence = 36.0,
    magic_defence = 24.0
)]
pub struct PlateArmor2 {}

#[item(
    key = "plate_armor_3",
    tier = 3,
    like = PlateArmor,
    health = 560.0,
    physical_defence = 50.0,
    magic_defence = 34.0
)]
pub struct PlateArmor3 {}
