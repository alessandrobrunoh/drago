use crate::items::weapons::holy_staff::HolyStaff;
use drago_macros::item;

#[item(
    key = "holy_staff_3",
    tier = 3,
    like = HolyStaff,
    attack = bolts(38.0, 1.1, 7.0, Light),
    healing = 0.22
)]
pub struct HolyStaff3 {}
