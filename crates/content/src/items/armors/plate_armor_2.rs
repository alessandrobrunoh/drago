use crate::items::armors::plate_armor::PlateArmor;
use drago_macros::item;

#[item(
    key = "plate_armor_2",
    tier = 2,
    like = PlateArmor,
    health = 320.0,
    physical_defence = 36.0,
    magic_defence = 24.0
)]
pub struct PlateArmor2 {}
