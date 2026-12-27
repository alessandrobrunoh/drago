use crate::items::weapons::mushroom_staff::MushroomStaff;
use drago_macros::item;

#[item(
    key = "mushroom_staff_2",
    tier = 2,
    like = MushroomStaff,
    attack = bolts(36.0, 1.3, 7.0, Leaf),
    healing = 0.1
)]
pub struct MushroomStaff2 {}
