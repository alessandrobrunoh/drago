use crate::items::helmets::plate_helmet::PlateHelmet;
use drago_macros::item;

#[item(
    key = "plate_helmet_2",
    tier = 2,
    like = PlateHelmet,
    health = 160.0,
    physical_defence = 18.0,
    magic_defence = 12.0
)]
pub struct PlateHelmet2 {}
