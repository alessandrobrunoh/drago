use crate::items::weapons::crossbow::Crossbow;
use drago_macros::item;

#[item(
    key = "crossbow_2",
    tier = 2,
    like = Crossbow,
    attack = arrows(62.0, 1.5, 8.0),
    damage = 0.08
)]
pub struct Crossbow2 {}
