use crate::items::weapons::stag_axe::StagAxe;
use drago_macros::item;

#[item(
    key = "stag_axe_3",
    tier = 3,
    like = StagAxe,
    attack = melee(Physical, 63.0, 1.1),
    damage = 0.17
)]
pub struct StagAxe3 {}
