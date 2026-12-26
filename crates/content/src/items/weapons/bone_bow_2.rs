use crate::items::weapons::bone_bow::BoneBow;
use drago_macros::item;

#[item(
    key = "bone_bow_2",
    tier = 2,
    like = BoneBow,
    attack = arrows(41.0, 1.0, 8.0),
    damage = 0.08
)]
pub struct BoneBow2 {}
