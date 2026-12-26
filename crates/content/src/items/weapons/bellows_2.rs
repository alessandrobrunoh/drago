use crate::items::weapons::bellows::Bellows;
use drago_macros::item;

#[item(
    key = "bellows_2",
    tier = 2,
    like = Bellows,
    attack = arrows(62.0, 1.5, 8.0),
    damage = 0.08
)]
pub struct Bellows2 {}
