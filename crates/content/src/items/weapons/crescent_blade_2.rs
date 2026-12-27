use crate::items::weapons::crescent_blade::CrescentBlade;
use drago_macros::item;

#[item(
    key = "crescent_blade_2",
    tier = 2,
    like = CrescentBlade,
    attack = melee(Physical, 43.0, 0.9),
    damage = 0.08
)]
pub struct CrescentBlade2 {}
