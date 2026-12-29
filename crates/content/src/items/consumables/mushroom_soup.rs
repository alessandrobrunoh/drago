use drago_macros::consumable;

#[consumable(
    key = "mushroom_soup",
    name = "Zuppa di Funghi",
    slot = Food,
    weight = 1.0,
    gives = SoupFed,
)]
pub struct MushroomSoup {}
