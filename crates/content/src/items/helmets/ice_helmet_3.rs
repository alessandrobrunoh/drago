use crate::items::helmets::ice_helmet::IceHelmet;
use drago_macros::item;

#[item(
    key = "ice_helmet_3",
    tier = 3,
    like = IceHelmet,
    health = 75.0,
    mana = 85.0,
    mana_regen = 0.9,
    healing = 0.13,
    physical_defence = 4.0,
    magic_defence = 13.0
)]
pub struct IceHelmet3 {}
