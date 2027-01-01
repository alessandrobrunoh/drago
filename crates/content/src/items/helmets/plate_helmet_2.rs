use crate::items::helmets::plate_helmet::PlateHelmet;
use drago_macros::item;

#[item(
    key = "plate_helmet_2",
    tier = 2,
    like = PlateHelmet,
    health = 150.0,
    mana = 45.0,
    mana_regen = 0.6,
    damage = 0.025,
    healing = 0.025,
    physical_defence = 7.0,
    magic_defence = 7.0,
)]
pub struct PlateHelmet2 {}
