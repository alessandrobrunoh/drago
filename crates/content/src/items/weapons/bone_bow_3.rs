use crate::items::weapons::bone_bow::BoneBow;
use drago_macros::item;

#[item(
    key = "bone_bow_3",
    tier = 3,
    like = BoneBow,
    attack = arrows(49.0, 1.0, 8.0),
    damage = 0.17
)]
pub struct BoneBow3 {}
