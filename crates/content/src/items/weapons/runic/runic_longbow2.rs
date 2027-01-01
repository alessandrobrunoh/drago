use crate::items::weapons::runic::runic_longbow::RunicLongbow;
use drago_macros::item;

#[item(
    key = "runic_longbow_2",
    tier = 2,
    like = RunicLongbow,
    attack = arrows(41.0, 1.0, 8.0),
    damage = 0.08,
    healing = 0.08
)]
pub struct RunicLongbow2 {}
