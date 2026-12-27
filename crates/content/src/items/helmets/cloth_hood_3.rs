use crate::items::helmets::cloth_hood::ClothHood;
use drago_macros::item;

#[item(
    key = "cloth_hood_3",
    tier = 3,
    like = ClothHood,
    health = 75.0,
    mana = 85.0,
    mana_regen = 0.9,
    healing = 0.13,
    physical_defence = 4.0,
    magic_defence = 13.0
)]
pub struct ClothHood3 {}
