use crate::items::weapons::shadow_staff::ShadowStaff;
use drago_macros::item;

#[item(
    key = "shadow_staff_3",
    tier = 3,
    like = ShadowStaff,
    attack = bolts(45.0, 1.1, 7.0, Dark),
    damage = 0.17
)]
pub struct ShadowStaff3 {}
