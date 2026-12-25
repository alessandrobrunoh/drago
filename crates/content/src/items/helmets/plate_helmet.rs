use drago_macros::item;

#[item(
    key = "plate_helmet",
    name = "Elmo di piastre",
    slot = Helmet,
    health = 150.0,
    spells = [Purify, WarCry],
)]
pub struct PlateHelmet {}
