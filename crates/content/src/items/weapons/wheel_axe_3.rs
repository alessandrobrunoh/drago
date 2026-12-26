use crate::items::weapons::wheel_axe::WheelAxe;
use drago_macros::item;

#[item(
    key = "wheel_axe_3",
    tier = 3,
    like = WheelAxe,
    attack = melee(Physical, 57.0, 1.0),
    damage = 0.17
)]
pub struct WheelAxe3 {}
