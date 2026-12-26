use crate::items::weapons::hunting_harp::HuntingHarp;
use drago_macros::item;

#[item(
    key = "hunting_harp_2",
    tier = 2,
    like = HuntingHarp,
    attack = arrows(41.0, 1.0, 8.0),
    damage = 0.08
)]
pub struct HuntingHarp2 {}
