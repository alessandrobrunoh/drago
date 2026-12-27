use crate::items::shoes::plate_boots::PlateBoots;
use drago_macros::item;

#[item(
    key = "plate_boots_2",
    tier = 2,
    like = PlateBoots,
    health = 110.0,
    physical_defence = 18.0,
    magic_defence = 12.0
)]
pub struct PlateBoots2 {}
