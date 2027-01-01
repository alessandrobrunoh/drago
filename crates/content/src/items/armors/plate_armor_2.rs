use crate::items::armors::plate_armor::PlateArmor;
use drago_macros::item;

#[item(
    key = "plate_armor_2",
    tier = 2,
    like = PlateArmor,
    health = 380.0,
    mana = 60.0,
    mana_regen = 0.9,
    damage = 0.04,
    healing = 0.04,
    physical_defence = 13.0,
    magic_defence = 13.0,
)]
pub struct PlateArmor2 {}
