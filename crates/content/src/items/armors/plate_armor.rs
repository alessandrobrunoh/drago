use drago_macros::item;

#[item(
    key = "plate_armor",
    name = "Corazza di piastre",
    slot = Armor,
    health = 300.0,
    spells = [StoneSkin, Regeneration],
)]
pub struct PlateArmor {}
