use crate::items::weapons::frost_staff::FrostStaff;
use drago_macros::item;

#[item(
    key = "frost_staff_3",
    tier = 3,
    like = FrostStaff,
    attack = bolts(42.0, 1.1, 7.0, Frost),
    damage = 0.17
)]
pub struct FrostStaff3 {}
