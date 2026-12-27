use crate::items::armors::plate_armor::PlateArmor;
use drago_macros::item;

#[item(
    key = "plate_armor_3",
    tier = 3,
    like = PlateArmor,
    health = 430.0,
    physical_defence = 50.0,
    magic_defence = 34.0
)]
pub struct PlateArmor3 {}
