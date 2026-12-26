use crate::items::weapons::fire_staff::FireStaff;
use drago_macros::item;

#[item(
    key = "fire_staff_3",
    tier = 3,
    like = FireStaff,
    attack = bolts(46.0, 1.1, 7.0, Fire),
    damage = 0.17
)]
pub struct FireStaff3 {}
