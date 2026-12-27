use crate::items::weapons::thorn::Thorn;
use drago_macros::item;

#[item(
    key = "thorn_3",
    tier = 3,
    like = Thorn,
    attack = melee(Physical, 46.0, 0.8),
    damage = 0.17
)]
pub struct Thorn3 {}
