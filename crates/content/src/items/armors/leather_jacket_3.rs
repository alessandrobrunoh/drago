use crate::items::armors::leather_jacket::LeatherJacket;
use drago_macros::item;

#[item(
    key = "leather_jacket_3",
    tier = 3,
    like = LeatherJacket,
    health = 190.0,
    damage = 0.21,
    physical_defence = 13.0,
    magic_defence = 13.0
)]
pub struct LeatherJacket3 {}
