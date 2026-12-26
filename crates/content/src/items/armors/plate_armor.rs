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
