use crate::items::shoes::cloth_sandals::ClothSandals;
use drago_macros::item;

#[item(
    key = "cloth_sandals_3",
    tier = 3,
    like = ClothSandals,
    health = 50.0,
    mana = 65.0,
    healing = 0.09,
    physical_defence = 4.0,
    magic_defence = 13.0,
    speed = 0.07
)]
pub struct ClothSandals3 {}
