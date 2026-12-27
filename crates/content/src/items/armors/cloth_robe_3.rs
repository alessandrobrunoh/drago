use crate::items::armors::cloth_robe::ClothRobe;
use drago_macros::item;

#[item(
    key = "cloth_robe_3",
    tier = 3,
    like = ClothRobe,
    health = 150.0,
    mana = 170.0,
    mana_regen = 1.7,
    healing = 0.25,
    physical_defence = 9.0,
    magic_defence = 26.0
)]
pub struct ClothRobe3 {}
