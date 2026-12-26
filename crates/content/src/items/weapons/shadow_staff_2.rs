use crate::items::weapons::shadow_staff::ShadowStaff;
use drago_macros::item;

#[item(
    key = "shadow_staff_2",
    tier = 2,
    like = ShadowStaff,
    attack = bolts(36.0, 1.1, 7.0, Dark),
    damage = 0.08
)]
pub struct ShadowStaff2 {}
