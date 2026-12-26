use crate::items::weapons::mushroom_staff::MushroomStaff;
use drago_macros::item;

#[item(
    key = "mushroom_staff_3",
    tier = 3,
    like = MushroomStaff,
    attack = bolts(45.0, 1.3, 7.0, Leaf),
    healing = 0.22
)]
pub struct MushroomStaff3 {}
