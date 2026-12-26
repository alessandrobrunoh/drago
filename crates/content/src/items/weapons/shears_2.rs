use crate::items::weapons::shears::Shears;
use drago_macros::item;

#[item(
    key = "shears_2",
    tier = 2,
    like = Shears,
    attack = melee(Physical, 42.0, 0.9),
    damage = 0.08
)]
pub struct Shears2 {}
