use crate::items::helmets::plate_helmet::PlateHelmet;
use drago_macros::item;

#[item(
    key = "plate_helmet_3",
    tier = 3,
    like = PlateHelmet,
    health = 200.0,
    mana = 60.0,
    mana_regen = 0.9,
    damage = 0.04,
    healing = 0.04,
    physical_defence = 10.0,
    magic_defence = 10.0,
)]
pub struct PlateHelmet3 {}
