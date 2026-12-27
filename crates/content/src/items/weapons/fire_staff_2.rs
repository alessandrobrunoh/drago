use crate::items::weapons::fire_staff::FireStaff;
use drago_macros::item;

#[item(
    key = "fire_staff_2",
    tier = 2,
    like = FireStaff,
    attack = bolts(38.0, 1.1, 7.0, Fire),
    damage = 0.08
)]
pub struct FireStaff2 {}
