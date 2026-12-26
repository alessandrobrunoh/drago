use crate::items::helmets::leather_helmet::LeatherHelmet;
use drago_macros::item;

#[item(
    key = "leather_helmet_3",
    tier = 3,
    like = LeatherHelmet,
    health = 95.0,
    damage = 0.12,
    physical_defence = 8.0,
    magic_defence = 8.0
)]
pub struct LeatherHelmet3 {}
