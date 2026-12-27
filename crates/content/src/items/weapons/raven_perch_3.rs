use crate::items::weapons::raven_perch::RavenPerch;
use drago_macros::item;

#[item(
    key = "raven_perch_3",
    tier = 3,
    like = RavenPerch,
    attack = bolts(53.0, 1.3, 7.0, Dark),
    damage = 0.17
)]
pub struct RavenPerch3 {}
