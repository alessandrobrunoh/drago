use crate::items::weapons::nailer::Nailer;
use drago_macros::item;

#[item(
    key = "nailer_3",
    tier = 3,
    like = Nailer,
    attack = arrows(74.0, 1.5, 8.0),
    damage = 0.17
)]
pub struct Nailer3 {}
