use crate::items::weapons::crossbow::Crossbow;
use drago_macros::item;

#[item(
    key = "crossbow_3",
    tier = 3,
    like = Crossbow,
    attack = arrows(74.0, 1.5, 8.0),
    damage = 0.17
)]
pub struct Crossbow3 {}
