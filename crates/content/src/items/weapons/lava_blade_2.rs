use crate::items::weapons::lava_blade::LavaBlade;
use drago_macros::item;

#[item(
    key = "lava_blade_2",
    tier = 2,
    like = LavaBlade,
    attack = melee(Physical, 62.0, 1.3),
    damage = 0.08
)]
pub struct LavaBlade2 {}
