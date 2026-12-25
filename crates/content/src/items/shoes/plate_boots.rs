use drago_macros::item;

#[item(
    key = "plate_boots",
    name = "Stivali di piastre",
    slot = Shoes,
    health = 100.0,
    spells = [Sprint, FrostField],
)]
pub struct PlateBoots {}
