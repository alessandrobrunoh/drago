use crate::items::weapons::hunting_harp::HuntingHarp;
use drago_macros::item;

#[item(
    key = "hunting_harp_3",
    tier = 3,
    like = HuntingHarp,
    attack = arrows(49.0, 1.0, 8.0),
    damage = 0.17
)]
pub struct HuntingHarp3 {}
