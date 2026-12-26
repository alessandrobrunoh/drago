use crate::items::weapons::crescent_blade::CrescentBlade;
use drago_macros::item;

#[item(
    key = "crescent_blade_3",
    tier = 3,
    like = CrescentBlade,
    attack = melee(Physical, 52.0, 0.9),
    damage = 0.17
)]
pub struct CrescentBlade3 {}
