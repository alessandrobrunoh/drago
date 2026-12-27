use crate::items::armors::leather_jacket::LeatherJacket;
use drago_macros::item;

#[item(
    key = "leather_jacket_2",
    tier = 2,
    like = LeatherJacket,
    health = 140.0,
    damage = 0.15,
    physical_defence = 9.0,
    magic_defence = 9.0
)]
pub struct LeatherJacket2 {}
