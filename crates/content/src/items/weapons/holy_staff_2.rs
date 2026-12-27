use crate::items::weapons::holy_staff::HolyStaff;
use drago_macros::item;

#[item(
    key = "holy_staff_2",
    tier = 2,
    like = HolyStaff,
    attack = bolts(31.0, 1.1, 7.0, Light),
    healing = 0.1
)]
pub struct HolyStaff2 {}
