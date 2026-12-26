use crate::items::shoes::plate_boots::PlateBoots;
use drago_macros::item;

#[item(
    key = "plate_boots_3",
    tier = 3,
    like = PlateBoots,
    health = 145.0,
    physical_defence = 26.0,
    magic_defence = 17.0
)]
pub struct PlateBoots3 {}
