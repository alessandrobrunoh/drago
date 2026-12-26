use crate::items::helmets::plate_helmet::PlateHelmet;
use drago_macros::item;

#[item(
    key = "plate_helmet_3",
    tier = 3,
    like = PlateHelmet,
    health = 215.0,
    physical_defence = 26.0,
    magic_defence = 17.0
)]
pub struct PlateHelmet3 {}
