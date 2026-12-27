use crate::items::weapons::raven_perch::RavenPerch;
use drago_macros::item;

#[item(
    key = "raven_perch_2",
    tier = 2,
    like = RavenPerch,
    attack = bolts(43.0, 1.3, 7.0, Dark),
    damage = 0.08
)]
pub struct RavenPerch2 {}
