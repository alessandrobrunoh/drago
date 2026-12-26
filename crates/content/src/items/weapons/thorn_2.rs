use crate::items::weapons::thorn::Thorn;
use drago_macros::item;

#[item(
    key = "thorn_2",
    tier = 2,
    like = Thorn,
    attack = melee(Physical, 38.0, 0.8),
    damage = 0.08
)]
pub struct Thorn2 {}
