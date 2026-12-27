use crate::items::weapons::bow::Bow;
use drago_macros::item;

#[item(
    key = "bow_3",
    tier = 3,
    like = Bow,
    attack = arrows(49.0, 1.0, 8.0),
    damage = 0.17
)]
pub struct Bow3 {}
