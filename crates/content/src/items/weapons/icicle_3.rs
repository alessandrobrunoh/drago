use crate::items::weapons::icicle::Icicle;
use drago_macros::item;

#[item(
    key = "icicle_3",
    tier = 3,
    like = Icicle,
    attack = bolts(50.0, 1.3, 7.0, Frost),
    damage = 0.17
)]
pub struct Icicle3 {}
