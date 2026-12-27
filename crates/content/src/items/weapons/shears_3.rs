use crate::items::weapons::shears::Shears;
use drago_macros::item;

#[item(
    key = "shears_3",
    tier = 3,
    like = Shears,
    attack = melee(Physical, 52.0, 0.9),
    damage = 0.17
)]
pub struct Shears3 {}
