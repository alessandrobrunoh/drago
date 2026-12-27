use crate::items::weapons::wheel_axe::WheelAxe;
use drago_macros::item;

#[item(
    key = "wheel_axe_2",
    tier = 2,
    like = WheelAxe,
    attack = melee(Physical, 48.0, 1.0),
    damage = 0.08
)]
pub struct WheelAxe2 {}
