use crate::items::weapons::frost_staff::FrostStaff;
use drago_macros::item;

#[item(
    key = "frost_staff_2",
    tier = 2,
    like = FrostStaff,
    attack = bolts(35.0, 1.1, 7.0, Frost),
    damage = 0.08
)]
pub struct FrostStaff2 {}
