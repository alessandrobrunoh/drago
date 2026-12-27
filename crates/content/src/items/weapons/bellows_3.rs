use crate::items::weapons::bellows::Bellows;
use drago_macros::item;

#[item(
    key = "bellows_3",
    tier = 3,
    like = Bellows,
    attack = arrows(74.0, 1.5, 8.0),
    damage = 0.17
)]
pub struct Bellows3 {}
