use crate::items::weapons::bow::Bow;
use drago_macros::item;

#[item(
    key = "bow_2",
    tier = 2,
    like = Bow,
    attack = arrows(41.0, 1.0, 8.0),
    damage = 0.08
)]
pub struct Bow2 {}
