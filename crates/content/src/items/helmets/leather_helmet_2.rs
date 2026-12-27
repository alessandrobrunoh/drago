use crate::items::helmets::leather_helmet::LeatherHelmet;
use drago_macros::item;

#[item(
    key = "leather_helmet_2",
    tier = 2,
    like = LeatherHelmet,
    health = 70.0,
    damage = 0.08,
    physical_defence = 5.0,
    magic_defence = 5.0
)]
pub struct LeatherHelmet2 {}
