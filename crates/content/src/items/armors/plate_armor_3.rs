use crate::items::armors::plate_armor::PlateArmor;
use drago_macros::item;

#[item(
    key = "plate_armor_3",
    tier = 3,
    like = PlateArmor,
    health = 500.0,
    mana = 85.0,
    mana_regen = 1.3,
    damage = 0.06,
    healing = 0.06,
    physical_defence = 18.0,
    magic_defence = 18.0,
)]
pub struct PlateArmor3 {}
