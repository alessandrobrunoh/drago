use crate::items::helmets::cloth_hood::ClothHood;
use drago_macros::item;

#[item(
    key = "cloth_hood_2",
    tier = 2,
    like = ClothHood,
    health = 55.0,
    mana = 60.0,
    mana_regen = 0.6,
    healing = 0.09,
    physical_defence = 3.0,
    magic_defence = 9.0
)]
pub struct ClothHood2 {}
