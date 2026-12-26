use crate::items::weapons::icicle::Icicle;
use drago_macros::item;

#[item(
    key = "icicle_2",
    tier = 2,
    like = Icicle,
    attack = bolts(42.0, 1.3, 7.0, Frost),
    damage = 0.08
)]
pub struct Icicle2 {}
