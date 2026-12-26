use crate::items::weapons::lava_lantern::LavaLantern;
use drago_macros::item;

#[item(
    key = "lava_lantern_3",
    tier = 3,
    like = LavaLantern,
    attack = bolts(46.0, 1.1, 7.0, Fire),
    damage = 0.17
)]
pub struct LavaLantern3 {}
