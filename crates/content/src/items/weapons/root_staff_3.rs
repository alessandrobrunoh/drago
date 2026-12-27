use crate::items::weapons::root_staff::RootStaff;
use drago_macros::item;

#[item(
    key = "root_staff_3",
    tier = 3,
    like = RootStaff,
    attack = bolts(38.0, 1.1, 7.0, Leaf),
    healing = 0.22
)]
pub struct RootStaff3 {}
