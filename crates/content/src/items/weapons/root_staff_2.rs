use crate::items::weapons::root_staff::RootStaff;
use drago_macros::item;

#[item(
    key = "root_staff_2",
    tier = 2,
    like = RootStaff,
    attack = bolts(31.0, 1.1, 7.0, Leaf),
    healing = 0.1
)]
pub struct RootStaff2 {}
