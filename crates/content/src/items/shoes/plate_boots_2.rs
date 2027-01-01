use crate::items::shoes::plate_boots::PlateBoots;
use drago_macros::item;

#[item(
    key = "plate_boots_2",
    tier = 2,
    like = PlateBoots,
    health = 150.0,
    mana = 30.0,
    damage = 0.02,
    healing = 0.02,
    physical_defence = 6.0,
    magic_defence = 6.0,
    speed = 0.07,
)]
pub struct PlateBoots2 {}
