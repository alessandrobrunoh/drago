use crate::items::helmets::ice_helmet::IceHelmet;
use drago_macros::item;

#[item(
    key = "ice_helmet_2",
    tier = 2,
    like = IceHelmet,
    health = 55.0,
    mana = 60.0,
    mana_regen = 0.6,
    healing = 0.09,
    physical_defence = 3.0,
    magic_defence = 9.0
)]
pub struct IceHelmet2 {}
