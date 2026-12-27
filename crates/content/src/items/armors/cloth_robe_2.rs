use crate::items::armors::cloth_robe::ClothRobe;
use drago_macros::item;

#[item(
    key = "cloth_robe_2",
    tier = 2,
    like = ClothRobe,
    health = 110.0,
    mana = 120.0,
    mana_regen = 1.2,
    healing = 0.18,
    physical_defence = 6.0,
    magic_defence = 18.0
)]
pub struct ClothRobe2 {}
