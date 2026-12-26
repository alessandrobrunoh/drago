use crate::items::weapons::stag_axe::StagAxe;
use drago_macros::item;

#[item(
    key = "stag_axe_2",
    tier = 2,
    like = StagAxe,
    attack = melee(Physical, 52.0, 1.1),
    damage = 0.08
)]
pub struct StagAxe2 {}
