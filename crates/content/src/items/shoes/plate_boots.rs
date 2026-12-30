use drago_macros::item;

#[item(
    key = "plate_boots",
    name = "Stivali di piastre",
    weight = 6.0,
    tier = 1,
    slot = Shoes,
    health = 75.0,
    physical_defence = 12.0,
    magic_defence = 8.0,
    threat = 0.05,
    spells = [HeavyStep, Charge, Furrow, Phalanx],
    recipe = [(Ore, 6), (Stone, 2)],
)]
pub struct PlateBoots {}
