use crate::items::shoes::cloth_sandals::ClothSandals;
use drago_macros::item;

#[item(
    key = "cloth_sandals_2",
    tier = 2,
    like = ClothSandals,
    health = 35.0,
    mana = 45.0,
    healing = 0.06,
    physical_defence = 3.0,
    magic_defence = 9.0,
    speed = 0.06
)]
pub struct ClothSandals2 {}
