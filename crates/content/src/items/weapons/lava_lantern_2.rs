use crate::items::weapons::lava_lantern::LavaLantern;
use drago_macros::item;

#[item(
    key = "lava_lantern_2",
    tier = 2,
    like = LavaLantern,
    attack = bolts(38.0, 1.1, 7.0, Fire),
    damage = 0.08
)]
pub struct LavaLantern2 {}
