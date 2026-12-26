use crate::items::weapons::nailer::Nailer;
use drago_macros::item;

#[item(
    key = "nailer_2",
    tier = 2,
    like = Nailer,
    attack = arrows(62.0, 1.5, 8.0),
    damage = 0.08
)]
pub struct Nailer2 {}
