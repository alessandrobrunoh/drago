use crate::items::shoes::plate_boots::PlateBoots;
use drago_macros::item;

#[item(
    key = "plate_boots_3",
    tier = 3,
    like = PlateBoots,
    health = 200.0,
    mana = 45.0,
    damage = 0.03,
    healing = 0.03,
    physical_defence = 8.0,
    magic_defence = 8.0,
    speed = 0.09,
)]
pub struct PlateBoots3 {}
