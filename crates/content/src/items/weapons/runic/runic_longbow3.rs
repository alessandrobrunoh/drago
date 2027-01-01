use crate::items::weapons::runic::runic_longbow::RunicLongbow;
use drago_macros::item;

#[item(
    key = "runic_longbow_3",
    tier = 3,
    like = RunicLongbow,
    attack = arrows(49.0, 1.0, 8.0),
    damage = 0.17,
    healing = 0.17
)]
pub struct RunicLongbow3 {}
