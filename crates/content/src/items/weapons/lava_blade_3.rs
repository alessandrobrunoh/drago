use crate::items::weapons::lava_blade::LavaBlade;
use drago_macros::item;

#[item(
    key = "lava_blade_3",
    tier = 3,
    like = LavaBlade,
    attack = melee(Physical, 74.0, 1.3),
    damage = 0.17
)]
pub struct LavaBlade3 {}
